use directories::ProjectDirs;
use jiff::civil::Date;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Tasks {
    pub tasks: Vec<Task>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub name: String,
    pub is_done: bool,
    pub due_date: Option<Date>,
}

impl Task {
    pub fn new(name: String, is_done: bool, due_date: Option<Date>) -> Self {
        Self {
            name,
            is_done,
            due_date,
        }
    }
}

pub trait HasVerbose {
    fn is_verbose(&self) -> bool;
}

pub fn verbose_print<T: HasVerbose>(args: &T, text: &str) {
    if args.is_verbose() {
        println!("{text}");
    }
}

pub fn app_data_file(filename: &str) -> Option<PathBuf> {
    let proj_dirs = ProjectDirs::from("net", "lonk", "Todo")?;
    let dir = proj_dirs.data_dir();

    fs::create_dir_all(dir).ok()?;
    let path = dir.join(filename);
    if !path.exists() {
        save_data(&path, &Tasks { tasks: Vec::new() }).ok()?;
    }
    Some(path)
}

pub fn save_data<T: Serialize>(path: &PathBuf, data: &T) -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(data)?;
    fs::write(path, json)?;
    Ok(())
}

pub fn load_data<T: DeserializeOwned>(path: &PathBuf) -> Result<T, Box<dyn Error>> {
    let json = fs::read_to_string(path)?;
    let data = serde_json::from_str(&json)?;
    Ok(data)
}
