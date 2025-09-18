use rapid_calculation::*;
use std::io;


fn main() -> io::Result<()> {
    // 初始化当前页面
    let mut app = AppState::new(Page::Page1);
    
    // 启动键盘监听线程
    keybord_listener(app.current_page.clone());

    app.render()
}
