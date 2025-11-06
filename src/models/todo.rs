use chrono::{DateTime, Local};
use super::log::{LogEntry, LogEntryType};
use super::priority::Priority;
use super::status::Status;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Todo {
  id: usize,
  pub(crate) text: String,
  pub(crate) status: Status,
  pub(crate) priority: Priority,
  pub created_at: DateTime<Local>,
  pub log: Vec<LogEntry>,
}
impl Todo {
  pub fn new(id: usize, text: String, status: Status, priority: Priority) -> Self {
    let timestamp = Local::now();
    let log = vec![
      LogEntry {
        change: LogEntryType::StatusChange {
          previous: None,
          current: status,
        },
        timestamp,
      },
      LogEntry {
        change: LogEntryType::PriorityChange {
          previous: None,
          current: priority,
        },
        timestamp,
      }
    ];

    Self {
      id,
      text,
      status,
      priority,
      created_at: timestamp,
      log,
    }
  }
  pub fn id(&self) -> usize {
    self.id
  }
  fn log_change(&mut self, change: LogEntryType) {
    let timestamp = Local::now();
    self.log.push(LogEntry { change, timestamp });
  }
  pub fn set_status(&mut self, new_status: Status) {
    self.log_change(LogEntryType::StatusChange {
      previous: Option::from(self.status),
      current: new_status,
    });
    self.status = new_status;
  }

  pub fn set_priority(&mut self, new_priority: Priority) {
    self.log_change(LogEntryType::PriorityChange {
      previous: Option::from(self.priority),
      current: new_priority,
    });
    self.priority = new_priority;
  }

  pub fn set_in_progress(&mut self) {
    self.set_status(Status::InProgress);
  }

  pub fn set_tossed(&mut self) {
    self.set_status(Status::Tossed);
  }

  pub fn set_done(&mut self) {
    self.set_status(Status::Done);
  }
  pub fn display(&self) {
    println!(
      "#{} [  Status: {} | Priority: {}  ] {}",
      self.id,
      self.status.as_str(),
      self.priority.as_stars(),
      self.text
    );
  }
  pub fn show_logs(&self) {
    println!();
    self.display();

    for entry in &self.log {
      match &entry.change {
        LogEntryType::StatusChange { previous, current } => {
          match previous {
            Some(prev) => println!(
              "  [{}] Status: {} → {}",
              entry.timestamp.format("%Y-%m-%d %H:%M:%S"),
              prev.as_str(),
              current.as_str()
            ),
            None => println!(
              "  [{}] Status: → {}",
              entry.timestamp.format("%Y-%m-%d %H:%M:%S"),
              current.as_str()
            ),
          }
        }
        LogEntryType::PriorityChange { previous, current } => {
          match previous {
            Some(prev) => println!(
              "  [{}] Priority: {} → {}",
              entry.timestamp.format("%Y-%m-%d %H:%M:%S"),
              prev.as_str(),
              current.as_str()
            ),
            None => println!(
              "  [{}] Priority: → {}",
              entry.timestamp.format("%Y-%m-%d %H:%M:%S"),
              current.as_str()
            ),
          }
        }
      }
    }
  }
}