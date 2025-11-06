use serde::{Serialize, Deserialize};
#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub enum Status {
  Open,
  InProgress,
  Tossed,
  Done,
}

impl Status {
  pub fn as_str(&self) -> &'static str {
    match self {
      Status::Open => "Open",
      Status::InProgress => "In Progress",
      Status::Tossed => "Tossed",
      Status::Done => "Done",
    }
  }
}