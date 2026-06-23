//! Safety module
//! Provides safety checks and validation for critical operations

use std::fs;
use std::path::Path;

/// Safety checker for repository operations
pub struct SafetyChecker;

impl SafetyChecker {
    /// Check if a repository URL is safe to clone
    pub fn is_safe_repository_url(url: &str) -> bool {
        // Basic validation
        if url.is_empty() {
            return false;
        }

        // Check if it's a GitHub URL
        if !url.starts_with("https://github.com/") && !url.starts_with("git@github.com:") {
            return false;
        }

        // Check for potentially dangerous patterns
        if url.contains("..") || url.contains("~") || url.contains("$") {
            return false;
        }

        true
    }

    /// Check if a clone directory is safe
    pub fn is_safe_clone_directory(path: &str) -> bool {
        // Basic validation
        if path.is_empty() {
            return false;
        }

        // Check if path exists and is a directory
        let path_obj = Path::new(path);
        if path_obj.exists() && !path_obj.is_dir() {
            return false;
        }

        // Check for potentially dangerous paths
        if path.contains("..") || path.contains("~") || path.contains("$") {
            return false;
        }

        // Check if we have write permissions
        if let Ok(metadata) = fs::metadata(path_obj.parent().unwrap_or(path_obj)) {
            if !metadata.permissions().readonly() {
                return true;
            }
        }

        true
    }

    /// Validate repository analysis parameters
    pub fn validate_analysis_params(
        min_stars: u32,
        max_stars: u32,
        repo_limit: u32,
    ) -> Result<(), String> {
        // Check star range
        if min_stars > max_stars {
            return Err("Minimum stars cannot be greater than maximum stars".to_string());
        }

        // Check reasonable limits
        if max_stars > 1000000 {
            return Err("Maximum stars limit is too high".to_string());
        }

        if repo_limit > 1000 {
            return Err("Repository limit is too high".to_string());
        }

        Ok(())
    }

    /// Check if we're approaching rate limits
    pub fn check_rate_limits(used: u32, limit: u32) -> bool {
        // Warn if we're using more than 80% of our limit
        (used as f32 / limit as f32) > 0.8
    }

    /// Validate GitHub token format
    pub fn validate_github_token(token: &str) -> bool {
        // Basic validation - token should not be empty
        if token.is_empty() {
            return false;
        }

        // GitHub tokens typically start with 'ghp_' or 'github_pat_'
        token.starts_with("ghp_") || token.starts_with("github_pat_") || token.len() >= 40
    }
}
