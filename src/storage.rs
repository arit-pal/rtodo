use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

use crate::task::Task;

pub fn get_storage_path() -> Result<PathBuf> {
    let mut path = dirs::home_dir().context("Could not find home directory")?;
    path.push(".rtodo");

    fs::create_dir_all(&path).context("Failed to create .rtodo directory")?;

    path.push("tasks.json");
    Ok(path)
}

pub fn load_tasks() -> Result<Vec<Task>> {
    let path = get_storage_path()?;

    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(path).context("Failed to read tasks file")?;

    if content.trim().is_empty() {
        return Ok(Vec::new());
    }

    let tasks: Vec<Task> = serde_json::from_str(&content).context("Failed to parse tasks JSON")?;
    Ok(tasks)
}

pub fn save_tasks(tasks: &[Task]) -> Result<()> {
    let path = get_storage_path()?;
    let json = serde_json::to_string_pretty(tasks).context("Failed to serialize tasks")?;

    fs::write(path, json).context("Failed to write tasks to file")?;
    Ok(())
}
