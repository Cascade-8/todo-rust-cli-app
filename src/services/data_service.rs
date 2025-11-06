use std::fs::{self, File};
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};

use crate::models::todo::Todo;

/// Get the path to the data file (creates ./data if missing)
fn get_data_path() -> PathBuf {
  // Get the directory this source file is in
  let base_dir = Path::new(file!())
    .parent()
    .expect("Couldn't get parent directory")
    .join("../data");

  fs::create_dir_all(&base_dir).unwrap();

  base_dir.join("todos.json")
}

/// Load todos from data file
pub fn load_todos() -> Vec<Todo> {
  let path = get_data_path();

  if !path.exists() {
    return Vec::new();
  }

  let file = File::open(path).unwrap();
  let reader = BufReader::new(file);
  serde_json::from_reader(reader).unwrap_or_else(|_| Vec::new())
}

/// Save todos to data file
pub fn save_todos(todos: &[Todo]) {
  let path = get_data_path();
  let json = serde_json::to_string_pretty(todos).unwrap();
  let mut file = File::create(path).unwrap();
  file.write_all(json.as_bytes()).unwrap();
}
