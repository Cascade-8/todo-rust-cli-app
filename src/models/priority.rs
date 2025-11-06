use serde::{Serialize, Deserialize};
#[derive(Debug, Copy, Clone, Serialize, Deserialize)] // Added Copy later, and found out you need both, clone and copy. But with copy u don't need to do xyz.clone() anymore
pub enum Priority {
  Trivial = 1,
  Low,
  Medium,
  High,
  Urgent,
}
impl Priority {
  pub fn from_u8(value: u8) -> Self {
    match value {
      1 => Priority::Trivial,
      2 => Priority::Low,
      3 => Priority::Medium,
      4 => Priority::High,
      5 => Priority::Urgent,
      _ => Priority::Medium, // Default (middle)
    }
  }
  pub fn to_u8(self) -> u8 {
    self as u8
  }
  pub fn as_str(&self) -> &'static str {
    match self {
      Priority::Trivial => "Trivial",
      Priority::Low => "Low",
      Priority::Medium => "Medium",
      Priority::High => "High",
      Priority::Urgent => "Urgent",
    }
  }
  pub fn as_stars(&self) -> &'static str {
    match self {
      Priority::Trivial => "⭐",
      Priority::Low => "⭐⭐",
      Priority::Medium => "⭐⭐⭐",
      Priority::High => "⭐⭐⭐⭐",
      Priority::Urgent => "⭐⭐⭐⭐⭐",
    }
  }
}