//! Repository management module
//! Handles cloning, branching, and committing to repositories

use git2::{Error, Oid, Progress, RemoteCallbacks, Repository};
use std::path::Path;
use crate::CloneConfig;
use crate::github::forker;

/// Repository commit information
#[derive(Debug, Clone, PartialEq)]
pub struct CommitInfo {
    pub base_commit: String,
    pub head_commit: String,
    pub commit_hash: String,
    pub commit_message: String,
    pub author_name: String,
    pub author_email: String,
    pub commit_time: String,
}

/// Clone a repository to a local directory with progress callback
pub fn clone_repo_with_progress<F>(
    url: &str,
    path: &str,
    progress_callback: F,
) -> Result<Repository, Error>
where
    F: FnMut(Progress) -> bool,
{
    let mut callbacks = RemoteCallbacks::new();
    callbacks.transfer_progress(progress_callback);

    let mut fetch_options = git2::FetchOptions::new();
    fetch_options.remote_callbacks(callbacks);

    let mut builder = git2::build::RepoBuilder::new();
    builder.fetch_options(fetch_options);

    builder.clone(url, Path::new(path))
}

/// Clone a repository to a local directory with CPU usage throttling
pub fn clone_repo_with_throttling(url: &str, path: &str) -> Result<Repository, Error> {
    let mut callbacks = RemoteCallbacks::new();
    callbacks.transfer_progress(|progress| {
        // Add a small delay to reduce CPU usage during cloning
        // This helps prevent the fan from spinning up excessively
        if progress.received_objects() % 50 == 0 {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        true // Continue cloning
    });

    let mut fetch_options = git2::FetchOptions::new();
    fetch_options.remote_callbacks(callbacks);

    let mut builder = git2::build::RepoBuilder::new();
    builder.fetch_options(fetch_options);

    builder.clone(url, Path::new(path))
}

/// Clone a repository to a local directory
pub fn clone_repo(url: &str, path: &str) -> Result<Repository, Error> {
    // Use the throttled version to reduce CPU usage
    clone_repo_with_throttling(url, path)
}

/// Check if a path is a remote URL
pub fn is_remote_url(path: &str) -> bool {
    path.starts_with("http://") || path.starts_with("https://") || path.starts_with("git@")
}

/// Prepare repository for analysis (clone if remote, return path if local)
pub fn prepare_repo_for_analysis(repo_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    if is_remote_url(repo_path) {
        // For remote repositories, clone to a configured directory
        let config = CloneConfig::new();
        config.ensure_directory_exists()?;

        let repo_name = extract_repo_name(repo_path);
        let clone_path = config.get_clone_directory().join(repo_name);

        // Clean up previous clone directory if it exists
        if clone_path.exists() {
            std::fs::remove_dir_all(&clone_path)?;
        }

        println!("Cloning repository from {} to {:?}", repo_path, clone_path);
        clone_repo(repo_path, clone_path.to_str().unwrap())?;
        Ok(clone_path.to_string_lossy().to_string())
    } else {
        // For local repositories, just return the path
        Ok(repo_path.to_string())
    }
}

/// Prepare repository for analysis with custom clone configuration
pub fn prepare_repo_for_analysis_with_config(
    repo_path: &str,
    config: &CloneConfig,
) -> Result<String, Box<dyn std::error::Error>> {
    if is_remote_url(repo_path) {
        // For remote repositories, clone to a configured directory
        config.ensure_directory_exists()?;

        let repo_name = extract_repo_name(repo_path);
        let clone_path = config.get_clone_directory().join(repo_name);

        // Clean up previous clone directory if it exists
        if clone_path.exists() {
            std::fs::remove_dir_all(&clone_path)?;
        }

        println!("Cloning repository from {} to {:?}", repo_path, clone_path);
        clone_repo(repo_path, clone_path.to_str().unwrap())?;
        Ok(clone_path.to_string_lossy().to_string())
    } else {
        // For local repositories, just return the path
        Ok(repo_path.to_string())
    }
}

/// Prepare repository for analysis with progress updates (clone if remote, return path if local)
pub fn prepare_repo_for_analysis_with_progress<F>(
    repo_path: &str,
    mut progress_callback: F,
) -> Result<String, Box<dyn std::error::Error>>
where
    F: FnMut(Progress) -> bool,
{
    if is_remote_url(repo_path) {
        // For remote repositories, we need to fork and then clone
        let config = CloneConfig::new();
        config.ensure_directory_exists()?;

        // Extract owner and repo name from the URL
        let (owner, repo_name) = extract_owner_repo(repo_path)?;
        
        // Fork the repository first
        println!("Forking repository {}/{}...", owner, repo_name);
        let forked_repo_url = match std::env::var("GITHUB_TOKEN") {
            Ok(token) if !token.is_empty() => {
                println!("GitHub token found, attempting to fork repository");
                // Try to fork the repository
                match tokio::runtime::Handle::try_current() {
                    Ok(handle) => {
                        // We're in an async context, try to fork
                        let fork_result: Result<String, Box<dyn std::error::Error>> = handle.block_on(async {
                            // First check if it's already forked
                            match forker::is_repository_forked(&owner, &repo_name).await {
                                Ok(Some(forked_repo)) => {
                                    println!("Repository already forked as {}/{}", forked_repo.owner, forked_repo.name);
                                    let fork_url = forker::get_fork_url(&forked_repo.owner, &forked_repo.name);
                                    println!("Using existing fork URL: {}", fork_url);
                                    Ok(fork_url)
                                }
                                Ok(None) => {
                                    println!("Repository not forked yet, creating fork");
                                    // Fork the repository
                                    match forker::fork_repository(&owner, &repo_name).await {
                                        Ok(forked_repo) => {
                                            println!("Repository forked successfully as {}/{}", forked_repo.owner, forked_repo.name);
                                            let fork_url = forker::get_fork_url(&forked_repo.owner, &forked_repo.name);
                                            println!("Using new fork URL: {}", fork_url);
                                            Ok(fork_url)
                                        }
                                        Err(e) => {
                                            eprintln!("Failed to fork repository: {}", e);
                                            // Fall back to cloning the original repository
                                            println!("Falling back to cloning original repository: {}", repo_path);
                                            Ok(repo_path.to_string())
                                        }
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Error checking if repository is forked: {}", e);
                                    // Fall back to cloning the original repository
                                    println!("Falling back to cloning original repository due to fork check error: {}", repo_path);
                                    Ok(repo_path.to_string())
                                }
                            }
                        });
                        
                        fork_result.unwrap_or_else(|e| {
                            eprintln!("Error during forking process: {}", e);
                            repo_path.to_string()
                        })
                    }
                    Err(_) => {
                        // Not in an async context, fall back to cloning the original repository
                        println!("Not in async context, cloning original repository");
                        repo_path.to_string()
                    }
                }
            }
            _ => {
                // No token available, fall back to cloning the original repository
                println!("No GitHub token available, cloning original repository");
                repo_path.to_string()
            }
        };

        let repo_name = extract_repo_name(&forked_repo_url);
        // Truncate repo name if it's too long to avoid path issues
        let truncated_repo_name = if repo_name.len() > 50 {
            repo_name[..50].to_string()
        } else {
            repo_name
        };

        let clone_path = config.get_clone_directory().join(truncated_repo_name);

        // Clean up previous clone directory if it exists, with better error handling
        if clone_path.exists() {
            println!("Cleaning up previous clone directory: {:?}", clone_path);
            // Try to remove the directory, but don't fail if we can't
            match std::fs::remove_dir_all(&clone_path) {
                Ok(_) => println!("Previous clone directory cleaned up successfully"),
                Err(e) => {
                    eprintln!("Warning: Could not clean up previous clone directory: {}", e);
                    // Try to continue anyway, the clone operation might still work
                }
            }
        }

        println!("Cloning repository from {} to {:?}", forked_repo_url, clone_path);
        match clone_repo_with_progress(&forked_repo_url, clone_path.to_str().unwrap(), |progress| {
            // Send more frequent progress updates - every 10 objects or every 100 KiB received
            // This ensures both object count and byte count updates are reported
            if progress.received_objects() % 10 == 0
                || progress.received_objects() == progress.total_objects()
                || (progress.received_bytes() / 1024) % 100 == 0
            {
                println!(
                    "Cloning progress: {}/{} objects, {} KiB received",
                    progress.received_objects(),
                    progress.total_objects(),
                    progress.received_bytes() / 1024
                );
            }
            progress_callback(progress)
        }) {
            Ok(_) => {
                println!("Repository cloned successfully to: {:?}", clone_path);
                
                // After cloning, verify that the remote URL is correct
                // This is especially important for forked repositories
                match verify_and_fix_remote_url(clone_path.to_str().unwrap(), &forked_repo_url) {
                    Ok(_) => {
                        println!("Remote URL verified and corrected if needed");
                    }
                    Err(e) => {
                        eprintln!("Warning: Could not verify remote URL: {}", e);
                    }
                }
                
                Ok(clone_path.to_string_lossy().to_string())
            }
            Err(e) => {
                eprintln!("Failed to clone repository: {}", e);
                Err(format!("Failed to clone repository: {}", e).into())
            }
        }
    } else {
        // For local repositories, just return the path
        println!("Using local repository path: {}", repo_path);
        Ok(repo_path.to_string())
    }
}

/// Verify and fix the remote URL of a cloned repository
/// This ensures that forked repositories have the correct remote URL
fn verify_and_fix_remote_url(repo_path: &str, expected_url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let repo = Repository::open(Path::new(repo_path))?;
    
    // Get the remote (assuming origin)
    let mut remote = repo.find_remote("origin")?;
    
    // Check if the current remote URL matches the expected URL
    if let Some(current_url) = remote.url() {
        println!("Remote URL verification:");
        println!("  Current URL: {}", current_url);
        println!("  Expected URL: {}", expected_url);
        
        if current_url != expected_url {
            println!("Remote URL mismatch. Current: {}, Expected: {}", current_url, expected_url);
            
            // Try to fix the remote URL
            // Drop the remote and recreate it with the correct URL
            drop(remote); // Explicitly drop the remote before trying to modify it
            
            // Remove the existing remote
            repo.remote_delete("origin")?;
            
            // Add the correct remote
            repo.remote("origin", expected_url)?;
            
            println!("Remote URL corrected to: {}", expected_url);
        } else {
            println!("Remote URL is correct: {}", current_url);
        }
    } else {
        eprintln!("No URL found for remote origin");
        // Try to set the remote URL
        drop(remote);
        repo.remote_set_url("origin", expected_url)?;
        println!("Remote URL set to: {}", expected_url);
    }
    
    // Also verify that this is actually a fork by checking the remote URL
    if let Some(current_url) = repo.find_remote("origin")?.url() {
        println!("Final remote URL: {}", current_url);
        
        // Check if the URL contains the current user's name (indicating it's a fork)
        if let Ok(token) = std::env::var("GITHUB_TOKEN") {
            // Try to get current user info
            match tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    crate::github::pr_creator::get_user_info().await
                })
            }) {
                Ok(user_info) => {
                    let username = user_info.login;
                    println!("Current GitHub user: {}", username);
                    
                    if current_url.contains(&username) {
                        println!("✅ Repository appears to be a fork owned by current user");
                    } else {
                        println!("⚠️  Repository does not appear to be a fork owned by current user");
                        println!("   This may cause push permission issues");
                    }
                }
                Err(e) => {
                    eprintln!("Failed to get current user info: {}", e);
                }
            }
        }
    }
    
    Ok(())
}

/// Extract repository name from URL and sanitize it for filesystem use
fn extract_repo_name(url: &str) -> String {
    // Handle different URL formats:
    // https://github.com/user/repo.git
    // git@github.com:user/repo.git
    // https://github.com/user/repo

    let name = if url.contains('/') {
        let parts: Vec<&str> = url.trim_end_matches(".git").split('/').collect();
        parts.last().unwrap_or(&"unknown_repo").to_string()
    } else {
        "unknown_repo".to_string()
    };

    // Also handle git@ format
    let name = if name.contains(':') {
        let parts: Vec<&str> = name.split(':').collect();
        parts.last().unwrap_or(&"unknown_repo").to_string()
    } else {
        name
    };

    // Sanitize the name for filesystem use by removing or replacing invalid characters
    let sanitized: String = name
        .chars()
        .map(|c| match c {
            // Replace characters that are invalid in Windows filenames
            '<' | '>' | ':' | '"' | '\\' | '/' | '|' | '?' | '*' => '_',
            // Keep all other characters
            c => c,
        })
        .collect();

    // Truncate to a reasonable length to avoid path issues
    if sanitized.len() > 50 {
        sanitized[..50].to_string()
    } else {
        sanitized
    }
}

/// Extract owner and repository name from a GitHub URL
fn extract_owner_repo(url: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    // Handle different URL formats:
    // https://github.com/owner/repo
    // https://github.com/owner/repo.git
    // git@github.com:owner/repo.git

    if url.contains("github.com") {
        let clean_url = url.trim();
        
        // Handle SSH format: git@github.com:owner/repo.git
        if clean_url.starts_with("git@") {
            if let Some(colon_pos) = clean_url.find(':') {
                let path_part = &clean_url[colon_pos + 1..];
                let parts: Vec<&str> = path_part.trim_end_matches(".git").split('/').collect();
                if parts.len() >= 2 {
                    let owner = parts[0].to_string();
                    let repo = parts[1].to_string();
                    return Ok((owner, repo));
                }
            }
        }
        
        // Handle HTTP/HTTPS formats
        let url_without_protocol = if clean_url.starts_with("https://") {
            &clean_url[8..]
        } else if clean_url.starts_with("http://") {
            &clean_url[7..]
        } else {
            clean_url
        };
        
        // Remove github.com/ prefix if present
        let path_part = if url_without_protocol.starts_with("github.com/") {
            &url_without_protocol[11..]
        } else if url_without_protocol.starts_with("github.com:") {
            &url_without_protocol[11..]
        } else {
            url_without_protocol
        };
        
        // Split by '/' and remove .git suffix
        let parts: Vec<&str> = path_part.trim_end_matches(".git").split('/').collect();
        if parts.len() >= 2 {
            let owner = parts[0].to_string();
            let repo = parts[1].to_string();
            Ok((owner, repo))
        } else {
            Err("Invalid GitHub URL format".into())
        }
    } else {
        Err("Not a GitHub URL".into())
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

    // Extract additional commit information
    let commit_message = head_commit.message().unwrap_or("").to_string();
    let author = head_commit.author();
    let author_name = author.name().unwrap_or("").to_string();
    let author_email = author.email().unwrap_or("").to_string();
    let commit_time = head_commit.time().seconds().to_string();

    Ok(CommitInfo {
        base_commit,
        head_commit: head_oid.to_string(),
        commit_hash: head_oid.to_string(),
        commit_message,
        author_name,
        author_email,
        commit_time,
    })
}

/// Get detailed information for a specific commit
pub fn get_commit_details(
    repo_path: &str,
    commit_hash: &str,
) -> Result<CommitInfo, Box<dyn std::error::Error>> {
    let repo = Repository::open(Path::new(repo_path))?;

    // Parse the commit hash
    let oid = Oid::from_str(commit_hash)?;

    // Find the commit
    let commit = repo.find_commit(oid)?;

    // Get parent commit if exists
    let base_commit = if let Some(parent) = commit.parents().next() {
        parent.id().to_string()
    } else {
        // If no parent, use the same commit
        oid.to_string()
    };

    // Extract commit information
    let commit_message = commit.message().unwrap_or("").to_string();
    let author = commit.author();
    let author_name = author.name().unwrap_or("").to_string();
    let author_email = author.email().unwrap_or("").to_string();
    let commit_time = commit.time().seconds().to_string();

    Ok(CommitInfo {
        base_commit,
        head_commit: oid.to_string(),
        commit_hash: oid.to_string(),
        commit_message,
        author_name,
        author_email,
        commit_time,
    })
}

/// Create a new branch in the repository
pub fn create_branch(repo_path: &str, branch_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let repo = Repository::open(Path::new(repo_path))?;
    
    // Get the current HEAD commit
    let head = repo.head()?;
    let commit = head.peel_to_commit()?;
    
    // Create the branch
    repo.branch(branch_name, &commit, false)?;
    
    // Checkout the new branch
    let branch = repo.find_branch(branch_name, git2::BranchType::Local)?;
    let branch_ref = branch.into_reference();
    repo.set_head(branch_ref.name().unwrap())?;
    
    Ok(())
}

/// Commit changes to the repository
pub fn commit_changes(repo_path: &str, message: &str) -> Result<(), Box<dyn std::error::Error>> {
    let repo = Repository::open(Path::new(repo_path))?;
    
    // Get the current index
    let mut index = repo.index()?;
    
    // Add all changes to the index
    index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)?;
    index.write()?;
    
    // Create the tree
    let tree_id = index.write_tree()?;
    let tree = repo.find_tree(tree_id)?;
    
    // Get the parent commit
    let head = repo.head()?;
    let parent = head.peel_to_commit()?;
    
    // Create the signature
    let signature = repo.signature()?;
    
    // Create the commit
    repo.commit(
        Some("HEAD"),
        &signature,
        &signature,
        message,
        &tree,
        &[&parent],
    )?;
    
    Ok(())
}

/// Push a branch to the remote repository
pub fn push_branch(repo_path: &str, branch_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let repo = Repository::open(Path::new(repo_path))?;
    
    // Get the current branch reference
    let branch = repo.find_branch(branch_name, git2::BranchType::Local)?;
    let commit = branch.get().peel_to_commit()?;
    
    // Get the remote (assuming origin)
    let mut remote = repo.find_remote("origin")?;
    
    // Log remote information
    if let Some(url) = remote.url() {
        println!("Pushing to remote URL: {}", url);
    } else {
        println!("No URL found for remote origin");
    }
    
    // Set up push options with proper authentication
    let mut push_options = git2::PushOptions::new();
    let mut callbacks = git2::RemoteCallbacks::new();
    
    // Set up credentials callback that tries multiple authentication methods
    callbacks.credentials(|_url, username_from_url, _allowed_types| {
        // Try to get username from URL or environment
        let username = username_from_url.unwrap_or("git");
        
        // First, try to use the GitHub token from environment for HTTPS authentication
        if let Ok(token) = std::env::var("GITHUB_TOKEN") {
            if !_url.starts_with("ssh://") {
                // For HTTPS URLs, use username/token authentication
                println!("Using HTTPS authentication with token for user: {}", username);
                return Ok(git2::Cred::userpass_plaintext(username, &token)?);
            }
        }
        
        // For SSH, try default SSH key
        if let Ok(home) = std::env::var("HOME") {
            let ssh_key_path = format!("{}/.ssh/id_rsa", home);
            if std::path::Path::new(&ssh_key_path).exists() {
                println!("Using SSH key: {}", ssh_key_path);
                return git2::Cred::ssh_key(username, None, std::path::Path::new(&ssh_key_path), None);
            }
        }
        
        // Fallback to default SSH agent
        println!("Using SSH agent for user: {}", username);
        git2::Cred::ssh_key_from_agent(username)
    });
    
    // Add progress callback
    callbacks.push_transfer_progress(|current, total, bytes| {
        println!("Push progress: {}/{} objects, {} bytes", current, total, bytes);
    });
    
    push_options.remote_callbacks(callbacks);
    
    // Create refspec for pushing the branch
    let refspec = format!("refs/heads/{}:refs/heads/{}", branch_name, branch_name);
    
    // Push the branch
    println!("Pushing branch '{}' to remote...", branch_name);
    remote.push(&[&refspec], Some(&mut push_options))
        .map_err(|e| {
            eprintln!("Failed to push branch '{}': {}", branch_name, e);
            
            // Provide more specific error messages based on the error type
            let error_message = if e.code() == git2::ErrorCode::Auth {
                format!("Authentication failed when pushing branch '{}'. This usually happens when your GitHub token doesn't have the required permissions or is invalid. Please check your GitHub token in Settings.", branch_name)
            } else if e.class() == git2::ErrorClass::Http && e.code() == git2::ErrorCode::GenericError {
                format!("HTTP error when pushing branch '{}'. Status code: {}. This usually happens when you don't have push permissions to the repository. Make sure you're working with a fork of the repository where you have write access.", branch_name, e.message())
            } else {
                format!("Failed to push branch '{}': {}. Check that you have push permissions to the repository and that your credentials are valid.", branch_name, e)
            };
            
            Box::new(std::io::Error::new(
                std::io::ErrorKind::Other,
                error_message
            ))
        })?;
    
    println!("Branch '{}' pushed successfully", branch_name);
    Ok(())
}

/// Get the remote repository information (owner and repo name) from a local repository
pub fn get_remote_repo_info(repo_path: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    let repo = Repository::open(Path::new(repo_path))?;
    
    // Get the remote (assuming origin)
    let remote = repo.find_remote("origin")?;
    let url = remote.url().ok_or("No URL found for remote")?;
    
    println!("Remote URL for repository: {}", url);
    
    // Parse the URL to extract owner and repo name
    // Handle different URL formats:
    // https://github.com/owner/repo.git
    // git@github.com:owner/repo.git
    // https://github.com/owner/repo
    
    if url.contains("github.com") {
        let clean_url = url.trim();
        
        // Handle SSH format: git@github.com:owner/repo.git
        if clean_url.starts_with("git@") {
            if let Some(colon_pos) = clean_url.find(':') {
                let path_part = &clean_url[colon_pos + 1..];
                let parts: Vec<&str> = path_part.trim_end_matches(".git").split('/').collect();
                if parts.len() >= 2 {
                    let owner = parts[0].to_string();
                    let repo = parts[1].to_string();
                    println!("Parsed owner: {}, repo: {}", owner, repo);
                    return Ok((owner, repo));
                }
            }
        }
        
        // Handle HTTP/HTTPS formats
        let url_without_protocol = if clean_url.starts_with("https://") {
            &clean_url[8..]
        } else if clean_url.starts_with("http://") {
            &clean_url[7..]
        } else {
            clean_url
        };
        
        // Remove github.com/ prefix if present
        let path_part = if url_without_protocol.starts_with("github.com/") {
            &url_without_protocol[11..]
        } else if url_without_protocol.starts_with("github.com:") {
            &url_without_protocol[11..]
        } else {
            url_without_protocol
        };
        
        // Split by '/' and remove .git suffix
        let parts: Vec<&str> = path_part.trim_end_matches(".git").split('/').collect();
        if parts.len() >= 2 {
            let owner = parts[0].to_string();
            let repo = parts[1].to_string();
            println!("Parsed owner: {}, repo: {}", owner, repo);
            Ok((owner, repo))
        } else {
            Err("Invalid GitHub URL format".into())
        }
    } else {
        Err("Not a GitHub URL".into())
    }
}

/// Check if a local repository is a fork by examining its remote URL
pub fn is_repository_fork(repo_path: &str) -> Result<bool, Box<dyn std::error::Error>> {
    let repo = Repository::open(Path::new(repo_path))?;
    
    // Get the remote (assuming origin)
    let remote = repo.find_remote("origin")?;
    
    if let Some(url) = remote.url() {
        println!("Checking if repository is a fork. Remote URL: {}", url);
        
        // Try to get current user info
        if let Ok(token) = std::env::var("GITHUB_TOKEN") {
            match tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    crate::github::pr_creator::get_user_info().await
                })
            }) {
                Ok(user_info) => {
                    let username = user_info.login;
                    println!("Current GitHub user: {}", username);
                    
                    // Check if the URL contains the current user's name
                    let is_fork = url.contains(&username);
                    println!("Is repository a fork owned by current user: {}", is_fork);
                    return Ok(is_fork);
                }
                Err(e) => {
                    eprintln!("Failed to get current user info: {}", e);
                }
            }
        }
        
        // If we can't determine the current user, assume it's not a fork
        println!("Cannot determine if repository is a fork (no user info available)");
        Ok(false)
    } else {
        eprintln!("No URL found for remote origin");
        Ok(false)
    }
}
