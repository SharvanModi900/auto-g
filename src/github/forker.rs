//! GitHub Repository Forker
//! Handles forking repositories before cloning them for analysis

use octocrab::Octocrab;
use std::env;

/// Represents a forked repository
#[derive(Debug)]
pub struct ForkedRepository {
    pub owner: String,
    pub name: String,
    pub full_url: String,
    pub is_fork: bool,
}

/// Fork a repository on GitHub
pub async fn fork_repository(
    owner: &str,
    repo: &str,
) -> Result<ForkedRepository, Box<dyn std::error::Error>> {
    println!("Forking repository {}/{}...", owner, repo);

    // Get GitHub token from environment
    let token = env::var("GITHUB_TOKEN")
        .map_err(|_| "GITHUB_TOKEN environment variable not set")?;

    // Create octocrab instance
    let octocrab = Octocrab::builder().personal_token(token).build()?;

    // Fork the repository
    let fork = octocrab
        .repos(owner, repo)
        .create_fork()
        .send()
        .await?;

    println!(
        "Repository forked successfully: {}/{}",
        fork.owner.as_ref().map(|o| &o.login).unwrap_or(&owner.to_string()),
        fork.name
    );
    
    // Log additional information about the fork
    if let Some(ref owner_info) = fork.owner {
        println!("Fork owner login: {}", owner_info.login);
        println!("Fork owner ID: {:?}", owner_info.id);
    }
    
    if let Some(ref html_url) = fork.html_url {
        println!("Fork HTML URL: {}", html_url);
    }
    
    println!("Is fork: {:?}", fork.fork);
    
    if let Some(ref parent) = fork.parent {
        if let Some(ref parent_owner) = parent.owner {
            println!("Parent repository: {}/{}", parent_owner.login, parent.name);
        }
    }

    Ok(ForkedRepository {
        owner: fork.owner.as_ref().map(|o| o.login.clone()).unwrap_or_else(|| owner.to_string()),
        name: fork.name.clone(),
        full_url: fork.html_url.as_ref().map(|u| u.to_string()).unwrap_or_default(),
        is_fork: fork.fork.unwrap_or(false),
    })
}

/// Check if a repository is already forked by the current user
pub async fn is_repository_forked(
    owner: &str,
    repo: &str,
) -> Result<Option<ForkedRepository>, Box<dyn std::error::Error>> {
    // Get GitHub token from environment
    let token = env::var("GITHUB_TOKEN")
        .map_err(|_| "GITHUB_TOKEN environment variable not set")?;

    // Create octocrab instance
    let octocrab = Octocrab::builder().personal_token(token).build()?;

    // Get current user
    let current_user = octocrab.current().user().await?;
    let username = current_user.login;

    // Check if the fork already exists
    match octocrab.repos(&username, repo).get().await {
        Ok(repository) => {
            // Repository exists, check if it's a fork of the target repository
            if repository.fork.unwrap_or(false) 
                && repository.parent.as_ref().map(|p| {
                    p.owner.as_ref().map(|o| &o.login == owner).unwrap_or(false)
                }).unwrap_or(false) {
                Ok(Some(ForkedRepository {
                    owner: repository.owner.as_ref().map(|o| o.login.clone()).unwrap_or_else(|| username.clone()),
                    name: repository.name.clone(),
                    full_url: repository.html_url.as_ref().map(|u| u.to_string()).unwrap_or_default(),
                    is_fork: repository.fork.unwrap_or(false),
                }))
            } else {
                Ok(None)
            }
        }
        Err(_) => {
            // Repository doesn't exist or we don't have access
            Ok(None)
        }
    }
}

/// Get the URL of a forked repository
pub fn get_fork_url(owner: &str, repo: &str) -> String {
    format!("https://github.com/{}/{}", owner, repo)
}