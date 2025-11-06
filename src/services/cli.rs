use std::cmp::Ordering;
use clap::{Parser, Subcommand};
use crate::models::{todo::Todo, status::Status, priority::Priority};
use crate::services::data_service::{load_todos, save_todos};

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "Todo Demo Project with CLI", long_about = None)]
pub struct Cli {
  #[command(subcommand)]
  pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
  Create {
    #[arg(short = 't', long)]
    text: String,
    #[arg(short = 'p', long, default_value_t = 3)]
    priority: u8,
  },
  List,
  Done {
    #[arg(short, long)]
    id: usize,
  },
  Tossed {
    #[arg(short, long)]
    id: usize,
  },
  InProgress {
    #[arg(short, long)]
    id: usize,
  },
  ShowLogs {
    #[arg(short, long)]
    id: usize,
  },
  Priority {
    #[arg(short, long)]
    id: usize,
    #[arg(short = 'p', long)]
    priority: u8,
  },
}

pub fn run_cli() {
  let cli = Cli::parse();
  // Unwrap to prevent panic. The previous way I had, was with "expect" and "unwrap" for the path generation.
  // But the IDE showed me when I looked at the function closely, that it can panic.
  let mut todos = load_todos().unwrap_or_default();

  match &cli.command {
    Commands::Create { text, priority } => {
      let id = todos.len() + 1;
      let todo = Todo::new(
        id,
        text.clone(),
        Status::Open,
        Priority::from_u8(*priority),
      );

      println!("Created new todo:");
      todo.display();

      todos.push(todo);
      if let Err(err) = save_todos(&todos) {
        eprintln!("Could not save todos: {}", err);
      }
    }
    Commands::InProgress { id } => {
    /*
      This is cool, it is exactly like "Verse" operates in Epic Games Fortnite Engine
      (When I told you that I like some parts of Verse, this is one of them)
      if (player := Players.Find(id)):
        player.DoSomething()
     */
      if let Some(todo) = todos.iter_mut().find(|t| t.id() == *id) {
        todo.set_in_progress();
        if let Err(err) = save_todos(&todos) {
          eprintln!("Could not save todos: {}", err);
        }
      } else {
        println!("Todo with id #{} not found", id);
      }
    }
    Commands::List => {
      if todos.is_empty() {
        println!("📭 No todos yet.");
        return;
      }

      // Sort todos: Priority (desc) > Status > created_at (asc)
      todos.sort_by(|a, b| {
        let temp_prio = b.priority.to_u8().cmp(&a.priority.to_u8());
        if temp_prio != Ordering::Equal {
          return temp_prio;
        }

        let temp_status = a.status.as_str().cmp(b.status.as_str());
        if temp_status != Ordering::Equal {
          return temp_status;
        }
        a.created_at.cmp(&b.created_at)
      });

      println!("Todos:\n");

      // Group by priority
      let mut current_priority: Option<u8> = None;

      for todo in &todos {
        let prio_value = todo.priority.to_u8();

        if current_priority != Some(prio_value) {
          println!("{}", todo.priority.as_str());
          current_priority = Some(prio_value);
        }
        todo.display()

      }
    }

    Commands::Done { id } => {
      if let Some(todo) = todos.iter_mut().find(|t| t.id() == *id) {
        todo.set_done();
        println!("Marked todo #{} as done", id);
        if let Err(err) = save_todos(&todos) {
          eprintln!(" Could not save todos: {}", err);
        }
      } else {
        println!("Todo with id #{} not found", id);
      }
    }

    Commands::Tossed { id } => {
      if let Some(todo) = todos.iter_mut().find(|t| t.id() == *id) {
        todo.set_tossed();
        println!("Tossed todo #{}", id);
        if let Err(err) = save_todos(&todos) {
          eprintln!(" Could not save todos: {}", err);
        }
      } else {
        println!("Todo with id #{} not found", id);
      }
    }

    Commands::Priority { id, priority } => {
      if let Some(todo) = todos.iter_mut().find(|t| t.id() == *id) {
        todo.set_priority(Priority::from_u8(*priority));
        println!("Updated priority for todo #{}", id);
        if let Err(err) = save_todos(&todos) {
          eprintln!(" Could not save todos: {}", err);
        }
      } else {
        println!("Todo with id #{} not found", id);
      }
    }
    Commands::ShowLogs { id } => {
      if let Some(todo) = todos.iter().find(|t| t.id() == *id) {
        todo.show_logs();
      } else {
        println!("Todo with id #{} not found", id);
      }
    }
  }
}
