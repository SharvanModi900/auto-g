//! GitHub Pull Request module
//! Creates and manages GitHub PRs

use octocrab::Octocrab;
use std::env;

/// Create a new pull request
pub async fn create_pr(
    owner: &str,
    repo: &str,
    title: &str,
    body: &str,
    head: &str,
    base: &str,
) -> Result<u64, Box<dyn std::error::Error>> {
    // Get GitHub token from environment
    let token =
        env::var("GITHUB_TOKEN").map_err(|_| "GITHUB_TOKEN environment variable not set")?;

    // Create octocrab instance
    let octocrab = Octocrab::builder().personal_token(token).build()?;

    // Create the pull request
    let pr = octocrab
        .pulls(owner, repo)
        .create(title, head, base)
        .body(body)
        .send()
        .await?;

    println!(
        "Created PR #{}: {}",
        pr.number,
        pr.title.unwrap_or_default()
    );
    Ok(pr.number)
}

/// Get the status of a pull request
pub async fn get_pr_status(
    owner: &str,
    repo: &str,
    pr_number: u64,
) -> Result<String, Box<dyn std::error::Error>> {
    // Get GitHub token from environment
    let token =
        env::var("GITHUB_TOKEN").map_err(|_| "GITHUB_TOKEN environment variable not set")?;

    // Create octocrab instance
    let octocrab = Octocrab::builder().personal_token(token).build()?;

    // Get the pull request
    let pr = octocrab.pulls(owner, repo).get(pr_number).await?;

    Ok(format!("{:?}", pr.state))
}

/// Add a comment to a pull request
pub async fn add_pr_comment(
    owner: &str,
    repo: &str,
    pr_number: u64,
    comment: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Get GitHub token from environment
    let token =
        env::var("GITHUB_TOKEN").map_err(|_| "GITHUB_TOKEN environment variable not set")?;

    // Create octocrab instance
    let octocrab = Octocrab::builder().personal_token(token).build()?;

    // Add comment to the pull request
    octocrab
        .issues(owner, repo)
        .create_comment(pr_number, comment)
        .await?;

    Ok(())
}

/// Merge a pull request
pub async fn merge_pr(
    owner: &str,
    repo: &str,
    pr_number: u64,
    commit_message: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    // Get GitHub token from environment
    let token =
        env::var("GITHUB_TOKEN").map_err(|_| "GITHUB_TOKEN environment variable not set")?;

    // Create octocrab instance
    let octocrab = Octocrab::builder().personal_token(token).build()?;

    // Merge the pull request
    let result = octocrab
        .pulls(owner, repo)
        .merge(pr_number)
        .message(commit_message)
        .send()
        .await?;

    Ok(result.merged)
}
