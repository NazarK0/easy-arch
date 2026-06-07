use crate::cli_args::Args;

mod error;
use anyhow::Error;
pub use error::ConfigError;

mod partition;
pub use {partition::Filesystem, partition::Partition};

mod partition_config;
pub use partition_config::{PartitionConfig, Partitions};

mod json_config;
pub use json_config::JsonConfig;

mod json_config_error;
pub use json_config_error::JsonConfigError;

/// Configuration module for the Arch Linux Easy installer
/// This module reads configuration from CLI arguments and a JSON file, validates it, and
/// provides access to the configuration values for the installer.
#[derive(Debug, Clone)]
pub struct Config {
    boot_mode: String,
    partitions: Partitions,
    username: String,
    gui_server: String,
    hostname: String,
    locale: String,
    root_password: String,
    user_password: String,
    mirror: Option<String>,
    packages: Vec<String>,
}

impl Config {
    /// Load and validate configuration from JSON file and CLI arguments
    /// The JSON configuration file is required and provides the base configuration for the installer.
    /// CLI arguments can override specific configuration values, but the JSON file is the primary source of configuration.
    pub fn new(args: Args) -> Result<Self, Error> {
        // Load JSON configuration from file specified in CLI arguments
        // If the config file is not provided, return an error
        let path = args.config_path.clone().ok_or_else(|| {
            ConfigError::ValidationError(
                "Configuration file is required (--config <PATH>) or (-c <PATH>)".to_string(),
            )
        })?;
        let json_config = JsonConfig::new(&path)?;

        // Merge JSON configuration with CLI arguments, giving precedence to CLI arguments
        let config = Self::merge(json_config, args)?;
        println!("Current configuration: {config:#?}");

        println!("🔍 Validating final configuration...");
        config.validate()?;

        Ok(config)
    }

    /// Merge JSON configuration with CLI arguments, giving precedence to CLI arguments
    fn merge(json_config: JsonConfig, args: Args) -> Result<Config, ConfigError> {
        let boot_mode: String;
        let root_password: String;
        let user_password: String;

        if let Some(cli_boot_mode) = args.boot_mode {
            boot_mode = cli_boot_mode;
        } else {
            boot_mode = json_config.boot_mode.ok_or_else(|| ConfigError::ValidationError("Boot mode is required. Pass it as a command-line argument or in the JSON config".to_string()))?;
        }

        if let Some(cli_root_password) = args.root_password {
            root_password = cli_root_password;
        } else {
            root_password = json_config.root_password.ok_or_else(|| {
                ConfigError::ValidationError("Root password is required".to_string())
            })?;
        }

        if let Some(cli_user_password) = args.user_password {
            user_password = cli_user_password;
        } else {
            user_password = json_config.user_password.ok_or_else(|| {
                ConfigError::ValidationError("User password is required".to_string())
            })?;
        }

        Ok(Config {
            boot_mode,
            root_password,
            user_password,
            partitions: json_config.partitions.clone().devices,
            username: json_config.username,
            gui_server: json_config.gui_server,
            hostname: json_config.hostname,
            locale: json_config.locale,
            mirror: json_config.mirror,
            packages: json_config.packages,
        })
    }

    fn validate(&self) -> Result<(), ConfigError> {
        // Validate username
        if self.username.trim().is_empty() {
            return Err(ConfigError::ValidationError(
                "Username cannot be empty".to_string(),
            ));
        }

        // Validate boot mode
        if self.boot_mode != "uefi" && self.boot_mode != "bios" {
            return Err(ConfigError::ValidationError(
                "Boot mode must be either 'uefi' or 'bios'".to_string(),
            ));
        }

        // Validate root password (minimum 8 characters)
        if self.root_password.len() < 8 {
            return Err(ConfigError::ValidationError(
                "Root password must be at least 8 characters long".to_string(),
            ));
        }

        // Validate user password (minimum 4 characters)
        if self.user_password.len() < 4 {
            return Err(ConfigError::ValidationError(
                "User password must be at least 4 characters long".to_string(),
            ));
        }

        // Validate GUI server
        if self.gui_server != "x11" && self.gui_server != "wayland" && self.gui_server != "console"
        {
            return Err(ConfigError::ValidationError(
                "GUI server must be either 'x11', 'wayland', or 'console'".to_string(),
            ));
        }

        Ok(())
    }

    pub fn setup_partitions(&mut self, test_mode: bool) {
        let mut partition_config = PartitionConfig {
            devices: self.partitions.clone(),
        };

        partition_config
            .setup_partitions(self.get_boot_mode(), test_mode)
            .unwrap();
    }

    pub fn get_boot_mode(&self) -> &str {
        &self.boot_mode
    }

    pub fn get_username(&self) -> &str {
        &self.username
    }

    pub fn get_hostname(&self) -> &str {
        &self.hostname
    }

    pub fn get_locale(&self) -> &str {
        &self.locale
    }

    pub fn get_root_password(&self) -> &str {
        &self.root_password
    }

    pub fn get_user_password(&self) -> &str {
        &self.user_password
    }

    pub fn get_gui_server(&self) -> &str {
        &self.gui_server
    }

    pub fn get_mirror(&self) -> Option<&str> {
        self.mirror.as_deref()
    }

    pub fn get_packages(&self) -> &[String] {
        &self.packages
    }
}

#[cfg(test)]
mod tests {
    use crate::config::json_config::{default_hostname, default_locale};

    use super::*;

    #[test]
    fn test_valid_device() {
        let config = Config {
            boot_mode: "uefi".to_string(),
            partitions: PartitionConfig::default().devices,
            username: "testuser".to_string(),
            gui_server: "x11".to_string(),
            hostname: default_hostname(),
            locale: default_locale(),
            root_password: "12345678".to_string(),
            user_password: "1111".to_string(),
            mirror: None,
            packages: vec![],
        };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_invalid_device() {
        let config = Config {
            boot_mode: "uefi".to_string(),
            partitions: PartitionConfig::default().devices,
            username: "testuser".to_string(),
            gui_server: "x11".to_string(),
            hostname: default_hostname(),
            locale: default_locale(),
            root_password: "1234".to_string(),
            user_password: "1111".to_string(),
            mirror: None,
            packages: vec![],
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_empty_username() {
        let config = Config {
            boot_mode: "bios".to_string(),
            partitions: PartitionConfig::default().devices,
            username: String::new(),
            gui_server: "x11".to_string(),
            hostname: default_hostname(),
            locale: default_locale(),
            root_password: "12345678".to_string(),
            user_password: "1111".to_string(),
            mirror: None,
            packages: vec![],
        };
        assert!(config.validate().is_err());
    }
}
