use std::path::Path;
use thiserror::Error;

#[derive(Debug, PartialEq, Eq)]
pub enum Language {
    Cpp, 
    Python, 
    Java, 
    Rust
}

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("File doesn't have an extension")]
    MissingExtension,

    #[error("Cannot convert extension to string")]
    InvalidExtension,

    #[error("Unsupported programming language")]
    UnsupportedLanguage,
}

pub fn language_exists(path: &Path) -> Result<Language, ValidationError> {
    let extension = match path.extension() {
        Some(letters) => letters,
        None => return Err(ValidationError::MissingExtension),
    };
    let extension_str = match extension.to_str() {
        Some(letters) => letters,
        None => return Err(ValidationError::InvalidExtension),
    };
    match extension_str {
        "cpp" => Ok(Language::Cpp),
        "py" => Ok(Language::Python),
        "java" => Ok(Language::Java),
        "rs" => Ok(Language::Rust),
        _ => Err(ValidationError::UnsupportedLanguage),
    }
}
