use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Hash)]
pub enum Filesystem {
    Ext4,
    Btrfs,
    Xfs,
    Swap,
    Fat32,
    F2fs,
    Ntfs,
    Exfat,
    Custom(String),
}

impl<'de> Deserialize<'de> for Filesystem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(match s.to_lowercase().as_str() {
            "ext4" => Filesystem::Ext4,
            "btrfs" => Filesystem::Btrfs,
            "xfs" => Filesystem::Xfs,
            "swap" => Filesystem::Swap,
            "fat32" => Filesystem::Fat32,
            "f2fs" => Filesystem::F2fs,
            "ntfs" => Filesystem::Ntfs,
            "exfat" => Filesystem::Exfat,
            custom => Filesystem::Custom(custom.to_string()),
        })
    }
}

impl Default for Filesystem {
    fn default() -> Self {
        Filesystem::Ext4
    }
}

impl std::fmt::Display for Filesystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let fs_str = match self {
            Filesystem::Ext4 => "ext4",
            Filesystem::Btrfs => "btrfs",
            Filesystem::Xfs => "xfs",
            Filesystem::Swap => "swap",
            Filesystem::Fat32 => "fat32",
            Filesystem::F2fs => "f2fs",
            Filesystem::Ntfs => "ntfs",
            Filesystem::Exfat => "exfat",
            Filesystem::Custom(s) => s.as_str(),
        };
        write!(f, "{}", fs_str)
    }
}
