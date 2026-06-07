use thiserror::Error;

#[derive(Error, Debug)]
pub enum InstallerError {
    #[error("Command error: {0}")]
    CommandError(#[from] crate::command::CommandError),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Filesystem {0} is not supported")]
    UnsupportedFilesystem(String),
}
