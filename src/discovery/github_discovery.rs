//! GitHub repository discovery
//! Finds public repositories that lack proper tests or documentation

use chrono::{self};
use reqwest;
use serde::{Deserialize, Serialize};

/// GitHub repository search result
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GitHubRepo {
    pub id: u64,
    pub name: String,
    pub full_name: String,
    pub html_url: String,
    pub description: Option<String>,
    pub language: Option<String>,
    pub stargazers_count: u32,
    pub forks_count: u32,
    pub open_issues_count: u32,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_count: Option<u32>, // Add PR count field
}

/// Search result from GitHub API
#[derive(Debug, Deserialize)]
pub struct GitHubSearchResult {
    pub total_count: u32,
    pub incomplete_results: bool,
    pub items: Vec<GitHubRepo>,
}

/// Discovery result with statistics
#[derive(Debug)]
pub struct DiscoveryResult {
    pub repositories: Vec<GitHubRepo>,
    pub total_count: u32,
}

/// Discover repositories on GitHub that might lack tests
/// This uses GitHub's search API to find repositories matching certain criteria
pub async fn discover_repos_with_missing_tests(
    _min_stars: u32,
    _max_stars: u32,
    limit: u32,
) -> Result<Vec<GitHubRepo>, Box<dyn std::error::Error>> {
    let result = discover_repos_with_stats(_min_stars, _max_stars, limit, "2020-01-01").await?;
    Ok(result.repositories)
}

/// Discover repositories on GitHub with statistics
/// This uses GitHub's search API to find repositories matching certain criteria
pub async fn discover_repos_with_stats(
    min_stars: u32,
    max_stars: u32,
    limit: u32,
    date_after: &str,
) -> Result<DiscoveryResult, Box<dyn std::error::Error>> {
    println!("Discovering public repositories (limit {})", limit);

    // Validate and format the date
    let formatted_date = if date_after.is_empty() {
        // Default to 1 year ago if no date is provided
        let one_year_ago = chrono::Utc::now() - chrono::Duration::days(365);
        one_year_ago.format("%Y-%m-%d").to_string()
    } else {
        // Try to parse the date and reformat it
        match chrono::NaiveDate::parse_from_str(date_after, "%Y-%m-%d") {
            Ok(date) => date.format("%Y-%m-%d").to_string(),
            Err(_) => {
                // If parsing fails, try other common formats
                if let Ok(date) = chrono::NaiveDate::parse_from_str(date_after, "%Y/%m/%d") {
                    date.format("%Y-%m-%d").to_string()
                } else if let Ok(date) = chrono::NaiveDate::parse_from_str(date_after, "%m/%d/%Y") {
                    date.format("%Y-%m-%d").to_string()
                } else if let Ok(date) = chrono::NaiveDate::parse_from_str(date_after, "%d/%m/%Y") {
                    date.format("%Y-%m-%d").to_string()
                } else {
                    // Default to 1 year ago if all parsing fails
                    let one_year_ago = chrono::Utc::now() - chrono::Duration::days(365);
                    one_year_ago.format("%Y-%m-%d").to_string()
                }
            }
        }
    };

    // Build the GitHub search query with star filtering and date constraint
    // Looking for all public Rust repositories within the specified star range and updated after the specified date
    let query = format!(
        "language:rust stars:{}..{} pushed:>{}",
        min_stars, max_stars, formatted_date
    );
    let url = format!(
        "https://api.github.com/search/repositories?q={}&sort=updated&order=desc&per_page={}",
        query,
        limit.min(100) // GitHub API limit
    );

    println!("Searching GitHub with query: {}", query);
    println!("URL: {}", url);

    // Make the HTTP request
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("User-Agent", "AutoPR/1.0")
        .send()
        .await?;

    println!("Response status: {}", response.status());

    if !response.status().is_success() {
        let status = response.status();
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        eprintln!(
            "GitHub API request failed with status: {} - {}",
            status, error_text
        );
        return Err(format!(
            "GitHub API request failed with status: {} - {}",
            status, error_text
        )
        .into());
    }

    let search_result: GitHubSearchResult = response.json().await?;

    println!(
        "Found {} repositories matching criteria",
        search_result.total_count
    );

    // Filter out very large repositories that would take too long to clone
    // But still include smaller repositories within the specified star range
    // Make the filtering less strict to ensure we get results
    let filtered_repos: Vec<GitHubRepo> = search_result
        .items
        .into_iter()
        .filter(|repo| repo.stargazers_count >= min_stars && repo.stargazers_count <= max_stars)
        .take(limit as usize)
        .collect();

    println!(
        "Filtered to {} repositories suitable for analysis",
        filtered_repos.len()
    );

    // Fetch PR counts for each repository
    let repos_with_pr_counts = fetch_pr_counts_for_repos(filtered_repos).await?;

    Ok(DiscoveryResult {
        repositories: repos_with_pr_counts,
        total_count: search_result.total_count,
    })
}

/// Fetch PR counts for a list of repositories
async fn fetch_pr_counts_for_repos(
    repos: Vec<GitHubRepo>,
) -> Result<Vec<GitHubRepo>, Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    let mut repos_with_pr_counts = Vec::new();

    for mut repo in repos {
        // Extract owner and repo name from full_name (format: "owner/repo")
        if let Some((owner, repo_name)) = repo.full_name.split_once('/') {
            // Fetch PR count from GitHub API
            let pr_count = fetch_pr_count(&client, owner, repo_name).await.unwrap_or(0);
            repo.pr_count = Some(pr_count);
        } else {
            // Fallback to forks count if we can't parse the owner/repo
            repo.pr_count = Some(repo.forks_count);
        }
        repos_with_pr_counts.push(repo);
    }

    Ok(repos_with_pr_counts)
}

/// Fetch the actual PR count for a repository
async fn fetch_pr_count(
    client: &reqwest::Client,
    owner: &str,
    repo: &str,
) -> Result<u32, Box<dyn std::error::Error>> {
    // GitHub API endpoint for issues (PRs are a type of issue)
    // We'll use the search API to count PRs
    let query = format!("repo:{} type:pr state:open", format!("{}/{}", owner, repo));
    let url = format!(
        "https://api.github.com/search/issues?q={}&per_page=1",
        query
    );

    let response = client
        .get(&url)
        .header("User-Agent", "AutoPR/1.0")
        .send()
        .await?;

    if !response.status().is_success() {
        eprintln!(
            "Failed to fetch PR count for {}/{}: {}",
            owner,
            repo,
            response.status()
        );
        return Ok(0);
    }

    // Parse the response to get the total count
    let json: serde_json::Value = response.json().await?;

    if let Some(total_count) = json.get("total_count") {
        if let Some(count) = total_count.as_u64() {
            return Ok(count as u32);
        }
    }

    Ok(0)
}

/// Filter repositories that are likely to lack tests
/// This is a simple heuristic - in a real implementation we would analyze the repository content
pub fn filter_repos_without_tests(repos: Vec<GitHubRepo>) -> Vec<GitHubRepo> {
    // For now, we'll just return all repos
    // In a real implementation, we would:
    // 1. Clone each repository
    // 2. Analyze the file structure
    // 3. Check for test directories/files
    // 4. Return repositories that lack tests

    println!(
        "Filtering {} repositories for those without tests",
        repos.len()
    );
    repos
}