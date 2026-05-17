use crate::{
    command::{partition_prefix, run_cmd},
    config::{Filesystem, Partition, partition::PartitionError},
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashMap;

pub type Partitions = HashMap<String, Vec<Partition>>;

#[derive(Debug, Clone, Default)]
pub struct PartitionConfig {
    pub devices: Partitions,
}

impl<'de> Deserialize<'de> for PartitionConfig {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let devices = HashMap::deserialize(deserializer)?;
        Ok(PartitionConfig { devices })
    }
}

impl Serialize for PartitionConfig {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.devices.serialize(serializer)
    }
}

impl PartitionConfig {
    pub fn get_boot_device(&self) -> Result<String, super::ConfigError> {
        // Get the first device from the partitions config, if available
        let boot_device = self
            .devices
            .keys()
            .find(|device| {
                // Check if the device has at least one partition with a mount point of "/"
                if let Some(partitions) = self.devices.get(*device) {
                    partitions
                        .iter()
                        .any(|p| p.mount_point == "swap" || p.mount_point == "/")
                } else {
                    false
                }
            })
            .cloned()
            .ok_or(super::ConfigError::ValidationError(
                "No valid boot device found".to_string(),
            ))?;

        Ok(boot_device)
    }

    pub fn setup_partitions(&mut self, boot_mode: &str, test_mode: bool) -> Result<(), PartitionError> {
        self.partition_disk(boot_mode, test_mode)?;
        self.format_partitions(test_mode)?;
        self.mount_targets(test_mode)?;
        self.generate_fstab(test_mode)?;

        Ok(())
    }

    fn partition_disk(
        &mut self,
        boot_mode: &str,
        test_mode: bool,
    ) -> Result<(), PartitionError> {
        let device = self.get_boot_device().map_err(|e| {
            PartitionError::UnsupportedFilesystem(format!("Failed to get boot device: {}", e))
        })?;

        // Set the partition table based on boot mode
        if boot_mode == "uefi" {
            run_cmd(
                &["parted", "-s", &device, "mklabel", "gpt"],
                None,
                test_mode,
            )
            .map_err(|e| {
                PartitionError::UnsupportedFilesystem(format!(
                    "Failed to create GPT partition table: {}",
                    e
                ))
            })?;
        } else {
            run_cmd(
                &["parted", "-s", &device, "mklabel", "msdos"],
                None,
                test_mode,
            )
            .map_err(|e| {
                PartitionError::UnsupportedFilesystem(format!(
                    "Failed to create MSDOS partition table: {}",
                    e
                ))
            })?;
        }

        // Create partitions from config
        for (dev, partitions) in &self.devices {
            if dev == &device {
                let mut start_pos: i32 = 1; // Start position in MiB

                for (idx, partition) in partitions.iter().enumerate() {
                    let partition_num = idx + 1;

                    // Calculate end position
                    let end_str = if partition.size == "100%" {
                        "100%".to_string()
                    } else {
                        // Parse size (e.g., "4G" -> 4096 MiB)
                        let size_val: i32 = partition
                            .size
                            .trim_end_matches('G')
                            .trim_end_matches('M')
                            .parse()
                            .unwrap_or(1);
                        let size_mib = if partition.size.ends_with('G') {
                            size_val * 1024
                        } else {
                            size_val
                        };
                        let end_pos = start_pos + size_mib;
                        format!("{}MiB", end_pos)
                    };

                    let start_str = format!("{}MiB", start_pos);
                    let partition_type = match partition.partition_type.as_str() {
                        "uefi" => "EFI System Partition",
                        "XBOOTLDR" => "XBOOTLDR Partition",
                        _ => "Linux filesystem",
                    };

                    // Create partition with parted
                    run_cmd(
                        &[
                            "parted",
                            "-s",
                            &device,
                            "mkpart",
                            partition_type,
                            &partition.filesystem.to_string(),
                            &start_str,
                            &end_str,
                        ],
                        None,
                        test_mode,
                    )
                    .map_err(|e| {
                        PartitionError::UnsupportedFilesystem(format!(
                            "Failed to create partition: {}",
                            e
                        ))
                    })?;

                    // Set boot flag for UEFI/XBOOTLDR partitions
                    if partition.partition_type == "uefi" || partition.partition_type == "XBOOTLDR"
                    {
                        run_cmd(
                            &[
                                "parted",
                                "-s",
                                &device,
                                "set",
                                &partition_num.to_string(),
                                "boot",
                                "on",
                            ],
                            None,
                            test_mode,
                        )
                        .map_err(|e| {
                            PartitionError::UnsupportedFilesystem(format!(
                                "Failed to set boot flag: {}",
                                e
                            ))
                        })?;
                    }

                    // Update start position for next partition
                    if end_str != "100%" {
                        let end_val: i32 =
                            end_str.trim_end_matches("MiB").parse().unwrap_or(start_pos);
                        start_pos = end_val;
                    }
                }
            }
        }

        Ok(())
    }

    fn format_partitions(&self, test_mode: bool) -> Result<(), PartitionError> {
        for (device, partitions) in &self.devices {
            for (idx, partition) in partitions.iter().enumerate() {
                let partition_num = idx + 1;
                let device_partition =
                    format!("{}{}{}", device, partition_prefix(device), partition_num);
                match &partition.filesystem {
                    Filesystem::Swap => run_cmd(&["mkswap", &device_partition], None, test_mode)
                        .map_err(|e| {
                            PartitionError::UnsupportedFilesystem(format!(
                                "Failed to format swap partition: {}",
                                e
                            ))
                        })?,
                    Filesystem::Fat32 => {
                        run_cmd(&["mkfs.fat", "-F32", &device_partition], None, test_mode).map_err(
                            |e| {
                                PartitionError::UnsupportedFilesystem(format!(
                                    "Failed to format FAT32 partition: {}",
                                    e
                                ))
                            },
                        )?
                    }
                    Filesystem::Ext4 => run_cmd(&["mkfs.ext4", &device_partition], None, test_mode)
                        .map_err(|e| {
                            PartitionError::UnsupportedFilesystem(format!(
                                "Failed to format ext4 partition: {}",
                                e
                            ))
                        })?,
                    Filesystem::Btrfs => {
                        run_cmd(&["mkfs.btrfs", &device_partition], None, test_mode).map_err(
                            |e| {
                                PartitionError::UnsupportedFilesystem(format!(
                                    "Failed to format Btrfs partition: {}",
                                    e
                                ))
                            },
                        )?
                    }
                    Filesystem::Xfs => run_cmd(&["mkfs.xfs", &device_partition], None, test_mode)
                        .map_err(|e| {
                        PartitionError::UnsupportedFilesystem(format!(
                            "Failed to format XFS partition: {}",
                            e
                        ))
                    })?,
                    Filesystem::F2fs => run_cmd(&["mkfs.f2fs", &device_partition], None, test_mode)
                        .map_err(|e| {
                            PartitionError::UnsupportedFilesystem(format!(
                                "Failed to format F2FS partition: {}",
                                e
                            ))
                        })?,
                    Filesystem::Ntfs => run_cmd(&["mkfs.ntfs", &device_partition], None, test_mode)
                        .map_err(|e| {
                            PartitionError::UnsupportedFilesystem(format!(
                                "Failed to format NTFS partition: {}",
                                e
                            ))
                        })?,
                    Filesystem::Exfat => {
                        run_cmd(&["mkfs.exfat", &device_partition], None, test_mode).map_err(
                            |e| {
                                PartitionError::UnsupportedFilesystem(format!(
                                    "Failed to format exFAT partition: {}",
                                    e
                                ))
                            },
                        )?
                    }
                    Filesystem::Custom(fsys) => {
                        run_cmd(&["mkfs.", &fsys, &device_partition], None, test_mode).map_err(
                            |e| {
                                PartitionError::UnsupportedFilesystem(format!(
                                    "Failed to format custom filesystem: {}",
                                    e
                                ))
                            },
                        )?
                    }
                }
            }
        }

        Ok(())
    }

    fn mount_targets(&self, test_mode: bool) -> Result<(), PartitionError> {
        std::fs::create_dir_all("/mnt")?;

        for (device, partitions) in &self.devices {
            for (idx, partition) in partitions.iter().enumerate() {
                let partition_num = idx + 1;
                let device_partition =
                    format!("{}{}{}", device, partition_prefix(device), partition_num);

                if partition.mount_point == "/" {
                    run_cmd(&["mount", &device_partition, "/mnt"], None, test_mode).map_err(
                        |e| {
                            PartitionError::UnsupportedFilesystem(format!(
                                "Failed to mount root partition: {}",
                                e
                            ))
                        },
                    )?;
                } else if partition.mount_point == "swap" {
                    run_cmd(&["swapon", &device_partition], None, test_mode).map_err(|e| {
                        PartitionError::UnsupportedFilesystem(format!(
                            "Failed to enable swap partition: {}",
                            e
                        ))
                    })?;
                } else {
                    let mount_path = format!("/mnt{}", partition.mount_point);
                    std::fs::create_dir_all(&mount_path)?;
                    run_cmd(&["mount", &device_partition, &mount_path], None, test_mode).map_err(
                        |e| {
                            PartitionError::UnsupportedFilesystem(format!(
                                "Failed to mount partition: {}",
                                e
                            ))
                        },
                    )?;
                }
            }
        }

        Ok(())
    }

    fn generate_fstab(&self, test_mode: bool) -> Result<(), PartitionError> {
        run_cmd(
            &["genfstab", "-U", "/mnt"],
            Some("/mnt/etc/fstab"),
            test_mode,
        )
        .map_err(|e| {
            PartitionError::UnsupportedFilesystem(format!("Failed to generate fstab: {}", e))
        })?;
        Ok(())
    }
}
