

use std::{env, fs::{self, File}, io::{stdin, stdout, Write}, path::PathBuf, thread::current};

use anyhow::{Context, Ok, Result};

use clap::{Parser};

/// Search for a pattern in a file and display the lines that contain it.
#[derive(Parser)]
struct Cli {
    pattern: String,
    path: std::path::PathBuf,
}


pub fn save_line_to_file(line: String) -> Result<()> {

    let mut dir_path = env::current_dir()?;
    dir_path.push("doc");

    if !dir_path.exists() {
        fs::create_dir_all(&dir_path)?;
    }

    let file_path = dir_path.join("out.txt");

    let mut file = fs::File::create(&file_path)?;
    file.write_all(line.as_bytes())?;
    
    Ok(())
}

pub fn input_from_stdin() -> String {
    let mut line = String::new();
    print!("> |");
    let _ = stdout().flush();
    stdin().read_line(&mut line).unwrap();
    line
}

pub fn cat_file_content(path: std::path::PathBuf) -> Result<()> {
    let content = std::fs::read_to_string(&path).with_context(|| format!("could'n read file '{}'", path.display()))?;

    let mut i= 1;
    for line in content.lines() {
       println!("{} {}",i,line);
       i += 1;
    };
    Ok(())
}