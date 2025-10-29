//! Repository management module
//! Handles cloning, branching, and committing to repositories

use git2::{Repository, Error};
use std::path::Path;

/// Repository commit information
#[derive(Debug, Clone, PartialEq)]
pub struct CommitInfo {
    pub base_commit: String,
    pub head_commit: String,
    pub commit_hash: String,
}

/// Clone a repository to a local directory
pub fn clone_repo(url: &str, path: &str) -> Result<Repository, Error> {
    Repository::clone(url, path)
}

/// Check if a path is a remote URL
pub fn is_remote_url(path: &str) -> bool {
    path.starts_with("http://") || path.starts_with("https://") || path.starts_with("git@")
}

/// Prepare repository for analysis (clone if remote, return path if local)
pub fn prepare_repo_for_analysis(repo_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    if is_remote_url(repo_path) {
        // For remote repositories, clone to a temporary directory
        let temp_dir = std::env::temp_dir().join("autoPR_temp");
        // Clean up previous temp directory if it exists
        if temp_dir.exists() {
            std::fs::remove_dir_all(&temp_dir)?;
        }
        std::fs::create_dir_all(&temp_dir)?;
        
        println!("Cloning repository from {}", repo_path);
        clone_repo(repo_path, temp_dir.to_str().unwrap())?;
        Ok(temp_dir.to_string_lossy().to_string())
    } else {
        // For local repositories, just return the path
        Ok(repo_path.to_string())
    }
}

/// Get commit information from a repository
pub fn get_repo_commit_info(repo_path: &str) -> Result<CommitInfo, Box<dyn std::error::Error>> {
    let repo = Repository::open(Path::new(repo_path))?;
    
    // Get the HEAD reference
    let head = repo.head()?;
    let head_commit = head.peel_to_commit()?;
    let head_oid = head_commit.id();
    
    // Get the base commit (parent of HEAD)
    let base_commit = if let Some(parent) = head_commit.parents().next() {
        parent.id().to_string()
    } else {
        // If no parent, use the same commit
        head_oid.to_string()
    };
    
    Ok(CommitInfo {
        base_commit,
        head_commit: head_oid.to_string(),
        commit_hash: head_oid.to_string(),
    })
}

/// Create a new branch in the repository
pub fn create_branch(_branch_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement branch creation
    Ok(())
}

/// Commit changes to the repository
pub fn commit_changes(_message: &str) -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Implement committing changes
    Ok(())
}