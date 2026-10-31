//! Project Picker — Welcome screen and project selection
//! (Integrated directly into ForgeSightApp::show_project_picker in app.rs)
//! This module provides helper utilities for project validation.

use std::path::Path;

/// Check if a path looks like a valid Rust project
pub fn is_rust_project(path: &Path) -> bool {
    let cargo_toml = path.join("Cargo.toml");
    cargo_toml.exists()
}

/// Check if a path is a git repository
pub fn is_git_repo(path: &Path) -> bool {
    let git_dir = path.join(".git");
    git_dir.exists()
}

/// Get a display name for a project path
pub fn project_display_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string())
}
