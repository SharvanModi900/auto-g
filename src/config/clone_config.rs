//! Configuration for repository cloning operations
//! Allows users to specify where repositories should be cloned

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Configuration for repository cloning
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CloneConfig {
    /// The directory where repositories should be cloned
    pub clone_directory: PathBuf,
}

impl CloneConfig {
    /// Create a new clone configuration with default settings
    pub fn new() -> Self {
        // Use a shorter path to avoid Windows path length limitations
        // On Windows, we use a path closer to the root to minimize path length issues
        let clone_directory = if cfg!(windows) {
            // Use a shorter path on Windows to avoid MAX_PATH issues
            PathBuf::from("C:\\temp\\autoPR")
        } else {
            // On other platforms, use the temp directory as before
            std::env::temp_dir().join("autoPR_repos")
        };

        Self { clone_directory }
    }

    /// Create a new clone configuration with a custom directory
    pub fn with_directory(directory: PathBuf) -> Self {
        Self {
            clone_directory: directory,
        }
    }

    /// Get the clone directory
    pub fn get_clone_directory(&self) -> &PathBuf {
        &self.clone_directory
    }

    /// Set the clone directory
    pub fn set_clone_directory(&mut self, directory: PathBuf) {
        self.clone_directory = directory;
    }

    /// Ensure the clone directory exists
    pub fn ensure_directory_exists(&self) -> Result<(), std::io::Error> {
        std::fs::create_dir_all(&self.clone_directory)
    }
}

impl Default for CloneConfig {
    fn default() -> Self {
        Self::new()
    }
}
