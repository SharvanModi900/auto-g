//! Configuration module for ForgeSight

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Main configuration structure
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Config {
    /// Last opened project path
    pub last_project_path: Option<String>,

    /// List of recently opened project paths
    pub recent_projects: Vec<String>,

    /// Maximum number of commits to analyze (0 = unlimited)
    pub max_commits: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            last_project_path: None,
            recent_projects: Vec::new(),
            max_commits: 1000,
        }
    }
}

impl Config {
    /// Get the config file path
    fn config_path() -> PathBuf {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("forgesight");
        config_dir.join("config.toml")
    }

    /// Load configuration from the default config file
    pub fn load() -> Self {
        let path = Self::config_path();
        Self::load_from(&path.to_string_lossy())
    }

    /// Load configuration from a specific path
    pub fn load_from(config_path: &str) -> Self {
        if Path::new(config_path).exists() {
            if let Ok(contents) = fs::read_to_string(config_path) {
                if let Ok(config) = toml::from_str(&contents) {
                    return config;
                }
            }
        }
        Self::default()
    }

    /// Save configuration to the default config file
    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let contents = toml::to_string(self)?;
        fs::write(&path, contents)?;
        Ok(())
    }

    /// Add a project to recent projects list
    pub fn add_recent_project(&mut self, path: String) {
        self.recent_projects.retain(|p| p != &path);
        self.recent_projects.insert(0, path.clone());
        if self.recent_projects.len() > 10 {
            self.recent_projects.truncate(10);
        }
        self.last_project_path = Some(path);
    }
}
