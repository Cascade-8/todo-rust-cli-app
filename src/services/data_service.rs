use std::fs::{self, File};
use std::io;
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};

use crate::models::todo::Todo;

/// Get the path to the data file (creates ./data if missing)
fn get_data_path() -> io::Result<PathBuf> {
  let base_dir = Path::new(file!())
    .parent()
    .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Couldn't get parent directory"))?
    .join("../data");

  // i had "unwrap" perviously, but it would allow panic. From my understanding, this "?" will just return the error
  fs::create_dir_all(&base_dir)?;

  // here we return the "success" variant.
  Ok(base_dir.join("todos.json"))
}

/// Load todos from data file
pub fn load_todos() -> io::Result<Vec<Todo>> {
  let path = get_data_path()?;

  // Here we take the Result element and handle potential errors.
  let file = match File::open(&path) {
    Ok(file) => file,
    // We know this Error exists specifically, so we can say, treat this as if it is not existing, therefore an empty Array
    Err(err) if err.kind() == io::ErrorKind::NotFound => {
      return Ok(Vec::new());
    }
    Err(err) => return Err(err),
  };
  let reader = BufReader::new(file);
  let todos: Vec<Todo> = serde_json::from_reader(reader).unwrap_or_else(|_| Vec::new());
  Ok(todos)
}

/// Save todos to data file
pub fn save_todos(todos: &[Todo]) -> io::Result<()> {
  let path = get_data_path()?;

  let json = serde_json::to_string_pretty(todos)
    .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

  let mut file = File::create(path)?;
  file.write_all(json.as_bytes())?;
  Ok(())
}
