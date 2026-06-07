use serde::{Deserialize, Serialize};

mod error;
mod filesystem;

pub use error::PartitionError;
pub use filesystem::Filesystem;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Partition {
    pub mount_point: String,
    #[serde(rename = "type")]
    pub partition_type: String,
    pub size: String,
    #[serde(default)]
    pub filesystem: Filesystem,
}
