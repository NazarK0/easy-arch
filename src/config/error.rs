use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Validation error: {0}")]
    ValidationError(String),
}
