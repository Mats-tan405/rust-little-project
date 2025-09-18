use std::collections::HashMap;

pub struct IniConfig {
    sections: HashMap<String, Section>,
    global: HashMap<String, String>,
}

impl IniConfig {
    pub fn new() -> Self {
        Self {
            sections: HashMap::new(),
            global: HashMap::new(),
        }
    }

    pub fn parse(path: &str) -> Result<Self,IniError> {
        let content = std::fs::read_to_string(path)?;
        let mut config = Self::new();


        Ok(config)
    }
}

pub struct Section {
    name: String,
    properties: HashMap<String, String>,
    comments: Vec<String>,
}

// 定义错误类型
#[derive(Debug, thiserror::Error)]
pub enum IniError {
    #[error("Section not found: {0}")]
    SectionNotFound(String),
    
    #[error("Key not found: {0}")]
    KeyNotFound(String),
    
    #[error("Parse error: {0}")]
    ParseError(String),
    
    #[error("Type conversion error: {0}")]
    ConversionError(String),
}

impl From<std::io::Error> for IniError {
    fn from(err: std::io::Error) -> Self {
        IniError::ParseError(err.to_string())
    }
}
