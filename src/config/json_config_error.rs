use thiserror::Error;

#[derive(Error, Debug)]
pub enum JsonConfigError {
    #[error("File not found: {0}")]
    FileNotFound(String),
    #[error("Invalid JSON: {0}")]
    InvalidJson(#[from] json5::Error),
    #[error("Validation error: {0}")]
    ValidationError(String),
}
