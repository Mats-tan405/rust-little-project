use std::fs::{exists, File};
use std::io::BufRead;
use std::{fs, io};
use std::path::Path;

use chrono::Local;
// A counter based on "ini" type file.
// if application don't have any file config the counter, it will build one for itself to counter number permently.
pub struct Counter {
    path: String, // config file path
    current_date: String,
    count: u32,
    start: u32,
}

impl Counter {
    pub fn new(storage_path: &str) -> io::Result<Self> {
        let mut counter = Counter {
            path: storage_path.to_string(),
            current_date: String::new(),
            count: 0,
            start: 1,
        };
        counter.load_or_init()?;
        Ok(counter)
    }


    // check pdaily.ini file in the current directory file list.
    // if this file does'n exist, create it.
    // if the counter has already been configured in the file, load the configuration.
    // if not, write counter config into the file.
    fn load_or_init(&mut self) -> io::Result<()> {
        if !Path::new(&self.path).exists() {
            let _ = File::create(&self.path)?;

            let current_date = Local::now().format("%Y-%m-%d");
            let config_content = format!(
             "[counter]\ncurrent_date = {}\ncount = 0\nstart = 1\n", current_date
            );
            let _ = fs::write(&self.path, config_content)?;

            self.current_date = current_date.to_string();
            self.count = 0;
            self.start = 1;
        } else {
            let content = fs::read(&self.path)?;
            for line in content.lines() {
                let line = line.unwrap();
                let parts: Vec<&str> = line.split('=').filter(|s| !s.is_empty()).collect();
                if parts.len() == 2 {
                    match parts[0] {
                        "current_date" => {
                            self.current_date = parts[1].to_string();
                        },
                        "count" => {
                            self.count = parts[1].parse().unwrap_or_default();
                        },
                        "start" => {
                            self.start = parts[1].parse().unwrap_or_default();
                        },
                        _ => {}
                    }
                }
            }
        }

        Ok(())
    }

    // 增加计数
    pub fn increase(&mut self) -> u32{
        self.count += 1;
        let _ = self.save();
        self.count
    }

    pub fn save(&mut self) -> io::Result<()> {
        
        let current_date = Local::now().format("%Y-%m-%d");
        let config_content = format!(
            "[counter]\ncurrent_date = {}\ncount = {}\nstart = {}\n", current_date, &self.count, &self.start
        );
        let _ = fs::write(&self.path, config_content);

        Ok(())
    }
}