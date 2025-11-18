use crate::model::Person;
use std::fs;
use anyhow::{Context, Ok, Result};

const FILE_PATH: &str = "data.json";

pub fn load_data() -> Result<Vec<Person>> {
    let json = fs::read_to_string(FILE_PATH).unwrap_or_else(|_| "[]".to_string());
    let data: Vec<Person> = serde_json::from_str(&json)
        .with_context(|| format!("Invalid JSON IN {}", FILE_PATH))?;
    Ok(data)
}

pub fn save_data(data: &Vec<Person>) -> Result<()> {
    let json = serde_json::to_string_pretty(data)?;
    fs::write(FILE_PATH, json)?;
    Ok(())
}
