use clap::{Parser, Subcommand};
use erator::{add_to_history, clear_history, erate, load_history};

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

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { text } => {
            let result = erate(&text);
            println!("{}", result);
            if let Err(e) = add_to_history(&text, &result) {
                eprintln!("Warning: couldn't save to history: {}", e);
            }
        }
        Commands::History => {
            let history = load_history();
            if history.is_empty() {
                println!("No history yet.");
            } else {
                for line in history {
                    println!("{}", line);
                }
            }
        }
        Commands::Clear => match clear_history() {
            Ok(_) => println!("History cleared."),
            Err(_) => println!("No history to clear."),
        },
    }
}
