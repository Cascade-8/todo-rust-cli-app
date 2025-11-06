
use chrono::{DateTime, Local};
use super::priority::Priority;
use super::status::Status;
use serde::{Serialize, Deserialize};
#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub enum LogEntryType {
  StatusChange { previous: Option<Status>, current: Status },
  PriorityChange { previous: Option<Priority>, current: Priority },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
  pub change: LogEntryType,
  pub timestamp: DateTime<Local>,
}