use std::path::PathBuf;
use clap::{Parser, Subcommand};
mod validator;

#[derive(Parser)]
#[command(version, about, disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}
#[derive(Subcommand)]
enum Commands {
    Submit {
        problem_id: u32,
        file: PathBuf,
    },
    Help,
}

fn main() {
    let language = validator::Language::Cpp;
    println!("{:?}", language); 
    let cli = Cli::parse();
    match cli.command {
        Commands::Submit { problem_id, file } => {
            println!("Problem ID: {}", problem_id);
            println!("File: {}", file.display());
        }
        Commands::Help  => {
            println!("List of commands:");
            println!(" submit <problem_id> <file> - Submit solution for a problem");
            println!(" help - Shows list of commands");
        }
    }
    
}
