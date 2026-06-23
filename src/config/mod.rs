//! Configuration module
//! Exposes configuration related functionality

pub mod clone_config;

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub use crate::config::clone_config::CloneConfig;

/// Main configuration structure
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    /// GitHub personal access token
    pub github_token: String,

    /// Repository URL to analyze (empty for automatic discovery)
    pub repository_url: String,

    /// Schedule in cron format (default: daily at 2 AM)
    pub schedule: String,

    /// Rate limiting
    pub max_prs_per_day: u32,
    pub max_prs_per_week: u32,

    /// Verification settings
    pub run_tests: bool,
    pub check_formatting: bool,
    pub run_clippy: bool,

    /// Generation settings
    pub generate_missing_tests: bool,
    pub generate_missing_docs: bool,

    /// Clone configuration
    pub clone_config: CloneConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            github_token: String::new(),
            repository_url: String::new(),
            schedule: "0 2 * * *".to_string(), // Daily at 2 AM
            max_prs_per_day: 2,
            max_prs_per_week: 10,
            run_tests: true,
            check_formatting: true,
            run_clippy: true,
            generate_missing_tests: true,
            generate_missing_docs: true,
            clone_config: CloneConfig::default(),
        }
    }
}

/// Load configuration from a TOML file
pub fn load_config(config_path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    if Path::new(config_path).exists() {
        let contents = fs::read_to_string(config_path)?;
        let config: Config = toml::from_str(&contents)?;
        Ok(config)
    } else {
        // Return default configuration if file doesn't exist
        Ok(Config::default())
    }
}

/// Save configuration to a TOML file
pub fn save_config(config: &Config, config_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let contents = toml::to_string(config)?;
    fs::write(config_path, contents)?;
    Ok(())
}

/// Create a default configuration file
pub fn create_default_config(config_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::default();
    save_config(&config, config_path)?;
    println!("Created default configuration file at: {}", config_path);
    Ok(())
}

/// Update configuration from CLI arguments
pub fn update_config_from_args(config: &mut Config, repository: &Option<String>) {
    // Update configuration based on CLI arguments
    if let Some(repo_url) = repository {
        config.repository_url = repo_url.clone();
    }

    // Update other settings based on CLI arguments as needed
    // This is where we would map CLI args to config values
}
