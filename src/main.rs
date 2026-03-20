use clap::{Parser, Subcommand};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "erator")]
#[command(about = "Adds 'erator' to strings", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add 'erator' to a string
    Add { text: String },
    /// View history of erations
    History,
    /// Clear history
    Clear,
}

fn history_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("erator_history.txt")
}

fn add_to_history(original: &str, result: &str) -> std::io::Result<()> {
    let path = history_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{} -> {}", original, result)?;
    Ok(())
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { text } => {
            let result = format!("{}erator", text);
            println!("{}", result);
            if let Err(e) = add_to_history(&text, &result) {
                eprintln!("Warning: couldn't save to history: {}", e);
            }
        }
        Commands::History => {
            let path = history_path();
            match fs::read_to_string(&path) {
                Ok(contents) if !contents.is_empty() => print!("{}", contents),
                Ok(_) => println!("No history yet."),
                Err(_) => println!("No history yet."),
            }
        }
        Commands::Clear => {
            let path = history_path();
            match fs::remove_file(&path) {
                Ok(_) => println!("History cleared."),
                Err(_) => println!("No history to clear."),
            }
        }
    }
}
