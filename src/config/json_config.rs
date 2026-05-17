use std::{fs, path::Path};

use crate::config::{JsonConfigError, PartitionConfig};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonConfig {
    pub boot_mode: Option<String>,
    #[serde(default)]
    pub partitions: PartitionConfig,
    pub username: String,
    #[serde(rename = "guiServer")]
    pub gui_server: String,
    #[serde(default = "default_hostname")]
    pub hostname: String,
    #[serde(default = "default_locale")]
    pub locale: String,
    #[serde(default)]
    pub root_password: Option<String>,
    #[serde(default)]
    pub user_password: Option<String>,
    #[serde(default)]
    pub mirror: Option<String>,
    #[serde(default)]
    pub packages: Vec<String>,
}

pub fn default_hostname() -> String {
    "archlinux".to_string()
}

pub fn default_locale() -> String {
    "en_US.UTF-8".to_string()
}

impl JsonConfig {
    pub fn new(path: &str) -> Result<Self, JsonConfigError> {
        let content = fs::read_to_string(path)
            .map_err(|_| JsonConfigError::FileNotFound(path.to_string()))?;

        let json_config: JsonConfig = json5::from_str(&content)?;

        println!("🔍 Validating JSON configuration...");
        json_config.validate()?;

        Ok(json_config)
    }
    /// Validate configuration against external schema file
    /// All validation rules are defined in src/config/schema.json5
    pub fn validate(&self) -> Result<(), JsonConfigError> {
        // Load the schema from external file
        let schema = Self::load_schema()?;

        // Convert the config to a JSON value for validation
        let config_value = serde_json::to_value(self).map_err(|e| {
            JsonConfigError::ValidationError(format!("Failed to serialize config: {}", e))
        })?;

        // Create a validator for the schema
        let validator = jsonschema::validator_for(&schema)
            .map_err(|e| JsonConfigError::ValidationError(format!("Invalid schema: {}", e)))?;

        // Validate the config against the schema
        validator
            .validate(&config_value)
            .map_err(|e| JsonConfigError::ValidationError(format!("Validation error: {}", e)))?;

        Ok(())
    }

    /// Load schema from schema.json5 file
    fn load_schema() -> Result<Value, JsonConfigError> {
        let schema_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("config")
            .join("schema.json5");

        let schema_content = fs::read_to_string(&schema_path).map_err(|_| {
            JsonConfigError::ValidationError(format!(
                "Failed to load schema from {}",
                schema_path.display()
            ))
        })?;

        let schema_value: Value = json5::from_str(&schema_content).map_err(|e| {
            JsonConfigError::ValidationError(format!("Failed to parse schema JSON5: {}", e))
        })?;

        Ok(schema_value)
    }
}
