use serde::{Deserialize, Serialize};

mod filesystem;
mod error;

pub use filesystem::Filesystem;
pub use error::PartitionError;


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partition {
    pub mount_point: String,
    #[serde(rename = "type")]
    pub partition_type: String,
    pub size: String,
    #[serde(default)]
    pub filesystem: Filesystem,
}

