use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
  name = "books-tracker",
  about = "Track your distributed systems reading list"
)]
struct Cli {
  #[command(subcommand)]
  command: Command,
}

#[derive(Subcommand)]
enum Command {
  /// Seed the tracker with the 5 books
  Seed,
  /// List books and completion status
  List,
  /// Mark a book as finished by ISBN
  Done { isbn: String },
}

#[derive(Serialize, Deserialize, Clone)]
struct Book {
  isbn: String,
  title: String,
  done: bool,
}

fn db_path() -> PathBuf {
  PathBuf::from("books.json")
}

fn load_books() -> Vec<Book> {
  fs::read_to_string(db_path())
    .ok()
    .and_then(|raw| serde_json::from_str(&raw).ok())
    .unwrap_or_default()
}

fn save_books(books: &[Book]) -> std::io::Result<()> {
  let json = serde_json::to_string_pretty(books)?;
  fs::write(db_path(), json)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let cli = Cli::parse();
  let mut books = load_books();

  match cli.command {
    Command::Seed => {
      books = vec![
        Book {
          isbn: "9798341607675".into(),
          title: "Site Reliability Engineering (2nd Ed.)".into(),
          done: false,
        },
        Book {
          isbn: "9781098163532".into(),
          title: "Building Resilient Distributed Systems".into(),
          done: false,
        },
        Book {
          isbn: "9781098156343".into(),
          title: "Designing Distributed Systems (2nd Ed.)".into(),
          done: false,
        },
        Book {
          isbn: "9781098110192".into(),
          title: "Kubernetes: Up and Running (3rd Ed.)".into(),
          done: false,
        },
        Book {
          isbn: "9781492034018".into(),
          title: "Building Microservices (2nd Ed.)".into(),
          done: false,
        },
      ];
      save_books(&books)?;
      println!("Seeded {} books into books.json", books.len());
    }
    Command::List => {
      if books.is_empty() {
        println!("No books yet. Run `cargo run -- seed`.");
        return Ok(());
      }
      for b in &books {
        let mark = if b.done { "x" } else { " " };
        println!("[{mark}] {} ({})", b.title, b.isbn);
      }
    }
    Command::Done { isbn } => {
      let mut found = false;
      for b in &mut books {
        if b.isbn == isbn {
          b.done = true;
          found = true;
        }
      }
      if found {
        save_books(&books)?;
        println!("Marked {isbn} as done.");
      } else {
        eprintln!("ISBN {isbn} not found.");
      }
    }
  }

  Ok(())
}
