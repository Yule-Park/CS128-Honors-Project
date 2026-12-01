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

<<<<<<< HEAD
fn main() {
    let language = validator::Language::Cpp;
    println!("{:?}", language); 
=======
pub fn submit(problem_id: u32, file: PathBuf) -> std::io::Result<()>{
    println!("Problem ID: {}", problem_id);
    println!("File: {}", file.display());
    let file_str = std::fs::read_to_string(file)?;
    println!("File contents:\n{}", file_str);
    Ok(())
}

pub fn help() {
    println!("List of commands:");
    println!(" submit <problem_id> <file> - Submit solution for a problem");
    println!(" help - Shows list of commands");
}

fn main() -> std::io::Result<()> {
>>>>>>> origin/main
    let cli = Cli::parse();
    match cli.command {
        Commands::Submit { problem_id, file } => {
            submit(problem_id,file)?;
        }
        Commands::Help  => {
            help();
        }
    }
<<<<<<< HEAD
    
=======
    Ok(())
>>>>>>> origin/main
}
