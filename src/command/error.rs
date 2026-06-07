use thiserror::Error;

#[derive(Error, Debug)]
pub enum CommandError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Command failed: {0}")]
    CommandFailed(String),
}
