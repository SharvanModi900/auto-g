//! Configuration management module
//! Manages application configuration using serde and toml

use serde::{Deserialize, Serialize};
use std::fs;

/// Application configuration structure
#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    pub github_token: String,
    pub repository_url: String,
    pub schedule: String,
    pub max_prs_per_day: u32,
    pub max_prs_per_week: u32,
}

/// Load configuration from file
pub fn load_config(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string(path)?;
    let config: Config = toml::from_str(&contents)?;
    Ok(config)
}

/// Save configuration to file
pub fn save_config(config: &Config, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let contents = toml::to_string(config)?;
    fs::write(path, contents)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_config_load_save() {
        let dir = tempdir().unwrap();
        let config_path = dir.path().join("test_config.toml");
        
        // Create a test configuration
        let config = Config {
            github_token: "test_token".to_string(),
            repository_url: "https://github.com/test/repo".to_string(),
            schedule: "0 2 * * *".to_string(),
            max_prs_per_day: 2,
            max_prs_per_week: 10,
        };
        
        // Save the configuration
        assert!(save_config(&config, config_path.to_str().unwrap()).is_ok());
        
        // Load the configuration
        let loaded_config = load_config(config_path.to_str().unwrap()).unwrap();
        
        // Verify the values
        assert_eq!(config.github_token, loaded_config.github_token);
        assert_eq!(config.repository_url, loaded_config.repository_url);
        assert_eq!(config.schedule, loaded_config.schedule);
        assert_eq!(config.max_prs_per_day, loaded_config.max_prs_per_day);
        assert_eq!(config.max_prs_per_week, loaded_config.max_prs_per_week);
    }
}