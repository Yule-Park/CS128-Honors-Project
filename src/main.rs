use std::path::PathBuf;
use clap::{Parser, Subcommand};
use std::error::Error;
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

pub fn submit(problem_id: u32, file: PathBuf) -> std::io::Result<(), Box<dyn Error>> {
    println!("Problem ID: {}", problem_id);
    println!("File: {}", file.display());

    let language = match validator::language_exists(&file) {
        Ok(language) => language,
        Err(error) => return Err(Box::new(error)),
    };

    let file_str = match std::fs::read_to_string(&file) {
        Ok(contents) => contents,
        Err(error) => return Err(Box::new(error)),
    };

    println!("Language: {:?}", language);
    println!("File contents:\n{}", file_str);

    Ok(())
}
}

pub fn help() {
    println!("List of commands:");
    println!(" submit <problem_id> <file> - Submit solution for a problem");
    println!(" help - Shows list of commands");
}

fn main() -> std::io::Result<()> {
    fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Submit { problem_id, file } => {
            match submit(problem_id, file) {
                Ok(()) => (),
                Err(error) => return Err(error),
            }
        }
        Commands::Help => {
            help();
        }
    }

    Ok(())
}
}