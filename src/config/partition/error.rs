use thiserror::Error;

#[derive(Error, Debug)]
pub enum PartitionError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Filesystem {0} is not supported")]
    UnsupportedFilesystem(String),
}
