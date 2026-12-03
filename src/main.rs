use std::path::PathBuf;
use clap::{Parser, Subcommand};
use std::error::Error;
use std::io;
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

pub fn submit(problem_id: u32, file: PathBuf) -> Result<(), Box<dyn Error>>  {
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
    
    let problem_url = find_problem_url(problem_id);
    let internal_id = get_internal_question_id(problem_id);
    println!("Language: {:?}", language);
    println!("Problem URL: {:?}", problem_url);
    println!("Problem internal id: {:?}", internal_id);
    println!("File contents:\n{}", file_str);
    Ok(())

}

use reqwest::blocking::Client;
use serde_json::{json, Value};

fn find_problem_url(public_id: u32) -> Result<String, Box<dyn Error>> {
    let slug = find_problem_slug(public_id)?
        .ok_or_else(|| io::Error::new(
            io::ErrorKind::NotFound,
            format!("LeetCode problem {public_id} was not found"),
        ))?;

    Ok(format!("https://leetcode.com/problems/{slug}/"))
}

fn find_problem_slug(public_id: u32) -> Result<Option<String>, Box<dyn Error>> {
    let query = r#"
        query problemsetQuestionList(
            $categorySlug: String,
            $limit: Int,
            $skip: Int,
            $filters: QuestionListFilterInput
        ) {
            questionList(
                categorySlug: $categorySlug,
                limit: $limit,
                skip: $skip,
                filters: $filters
            ) {
                data {
                    questionFrontendId
                    titleSlug
                }
            }
        }
    "#;

    let client = Client::new();
    let limit = 100;
    let mut skip = 0;

    loop {
        let response: Value = client
            .post("https://leetcode.com/graphql")
            .json(&json!({
                "query": query,
                "variables": {
                    "categorySlug": "",
                    "limit": limit,
                    "skip": skip,
                    "filters": {}
                }
            }))
            .send()?
            .error_for_status()?
            .json()?;

        let questions = response
            .pointer("/data/questionList/data")
            .and_then(Value::as_array)
            .ok_or("GraphQL response did not contain the question list")?;

        if questions.is_empty() {
            return Ok(None);
        }

        for question in questions {
            let id = question
                .get("questionFrontendId")
                .and_then(Value::as_str)
                .and_then(|id| id.parse::<u32>().ok());

            if id == Some(public_id) {
                return Ok(question
                    .get("titleSlug")
                    .and_then(Value::as_str)
                    .map(str::to_owned));
            }
        }

        skip += limit;
    }
}

fn get_internal_question_id(public_id: u32) -> Result<String, Box<dyn Error>> {
    let Some(slug) = find_problem_slug(public_id)? else {
    return Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!("LeetCode problem {public_id} was not found"),
    )
    .into());
};    let query = r#"
        query questionData($titleSlug: String!) {
            question(titleSlug: $titleSlug) {
                questionId
            }
        }
    "#;

    let response: Value = Client::new()
        .post("https://leetcode.com/graphql")
        .json(&json!({
            "query": query,
            "variables": { "titleSlug": slug }
        }))
        .send()?
        .error_for_status()?
        .json()?;

    if let Some(errors) = response.get("errors") {
        return Err(io::Error::new(
            io::ErrorKind::Other,
            format!("GraphQL error: {errors}"),
        )
        .into());
    }

    let id = response
        .pointer("/data/question/questionId")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "GraphQL response did not contain a question ID",
            )
        })?;

    Ok(id.to_owned())
}

pub fn help() {
    println!("List of commands:");
    println!(" submit <problem_id> <file> - Submit solution for a problem");
    println!(" help - Shows list of commands");
}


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
