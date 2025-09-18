use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc,Mutex};
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

use rdev::{display_size, listen, Event, EventType, Key};

// 定义页面状态
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Page {
    Page1,
    Page2,
    Page3,
}

// 全局状态包装
// pub type AppState = Arc<Mutex<Page>>;
pub struct AppState {
    pub current_page: Arc<Mutex<Page>>,
    is_dirty: bool, // 脏标记
}
impl AppState {
    pub fn new(current_page: Page) -> Self {
        AppState { current_page: Arc::new(Mutex::new(current_page)), is_dirty: true }
    }
    
    // 页面渲染
    pub fn render(mut self)->io::Result<()> {
        // 在循环外部定义帧率参数
        const TARGET_FPS: u32 = 60;
        const FRAME_DURATION_MS: u64 = (1000 / TARGET_FPS) as u64; // 16ms (近似值)
        
        // 在循环内部实现动态等待
        let mut last_frame = Instant::now();

        // 页面渲染记录
        let mut pages:VecDeque<Page> = VecDeque::new();

        // 主循环渲染
        loop {
            // 获取当前页面
            let page = self.current_page.lock().unwrap();            
            // 当页面没有变化时不发生渲染
            if let Some(last_page) = pages.back() {
                if *last_page == *page {
                    continue;
                }
            }
            pages.push_back(*page);

            // 页面渲染逻辑
            // 清屏操作
            print!("\x1B[2J\x1B[1;1H");
            io::stdout().flush()?;
            match *page {
                Page::Page1 => render_page1(),
                Page::Page2 => render_page2(),
                Page::Page3 => render_page3(),
            }
            // 控制刷新频率
            // thread::sleep(Duration::from_millis(100));
            thread::sleep(Duration::from_millis(FRAME_DURATION_MS));
        }
    }
}

// 定义修饰键
#[derive(Debug,Hash,Clone,PartialEq, Eq)]
enum Modifier {
    Ctrl,
    Alt,
    Shift,
}

impl From<&Modifier> for Key {
    fn from(modifier: &Modifier) -> Self {
        match modifier {
            Modifier::Ctrl => Key::ControlLeft,
            Modifier::Alt => Key::Alt,
            Modifier::Shift => Key::ShiftLeft,
        }
    }
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
struct ComboKey {
    modifiers: Vec<Modifier>,
    key: Key
}



// 按键状态监听
pub fn keybord_listener(listener_page: Arc<Mutex<Page>>) {
    let combo_map: HashMap<ComboKey,Page> = vec![
        (ComboKey{modifiers: vec![Modifier::Ctrl], key:Key::Num1}, Page::Page1),
        (ComboKey{modifiers: vec![Modifier::Ctrl], key:Key::Num2}, Page::Page2),
        (ComboKey{modifiers: vec![Modifier::Ctrl], key:Key::Num3}, Page::Page3),
    ].into_iter().collect();

    let pressed_keys = Arc::new(Mutex::new(HashSet::new()));

    thread::spawn(move || {
        if let Err(e) = listen(move |event: Event| {
            if let EventType::KeyPress(key) = event.event_type {
                let mut pressed = pressed_keys.lock().unwrap();
                pressed.insert(key);
                
                // 检查所有组合键
                for (combo, page) in &combo_map {
                    let matches = combo.modifiers.iter().all(|m| pressed.contains(&Key::from(m))) 
                    && pressed.contains(&combo.key);
                    
                    if matches {
                        let mut page_guard = listener_page.lock().unwrap();
                        *page_guard = page.clone();
                        break;
                    }
                }
            }else if let EventType::KeyRelease(key) = event.event_type {
                let mut pressed = pressed_keys.lock().unwrap();
                pressed.remove(&key);
            }
        }) {
            eprintln!("监听错误: {:?}", e);
        }
    });
}

// 页面渲染函数
fn render_page1() {
    let (w,h) = display_size().unwrap();
    println!("===== 页面 1 =====");
    println!("当前功能：快速计算器");
    println!("按 F1 切换页面");
    println!("width: {},height: {}", w,h);
}

fn render_page2() {
    println!("===== 页面 2 =====");
    println!("当前功能：数据管理");
    println!("按 F2 切换页面");
    println!("示例内容：数据库连接状态：Active");
}

fn render_page3() {
    println!("===== 页面 3 =====");
    println!("当前功能：系统监控");
    println!("按 F3 切换页面");
    println!("示例内容：CPU 使用率：23%");
}


