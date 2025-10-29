//! GitHub repository discovery
//! Finds public repositories that lack proper tests or documentation

use serde::{Deserialize, Serialize};
use reqwest;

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
pub async fn discover_repos_with_missing_tests(_min_stars: u32, _max_stars: u32, limit: u32) -> Result<Vec<GitHubRepo>, Box<dyn std::error::Error>> {
    let result = discover_repos_with_stats(_min_stars, _max_stars, limit, "2020-01-01").await?;
    Ok(result.repositories)
}

/// Discover repositories on GitHub with statistics
/// This uses GitHub's search API to find repositories matching certain criteria
pub async fn discover_repos_with_stats(min_stars: u32, max_stars: u32, limit: u32, date_after: &str) -> Result<DiscoveryResult, Box<dyn std::error::Error>> {
    println!("Discovering public repositories (limit {})", limit);
    
    // Build the GitHub search query with star filtering
    // Looking for all public Rust repositories within the specified star range
    let query = format!("language:rust stars:{}..{} pushed:>{}", min_stars, max_stars, date_after);
    let url = format!(
        "https://api.github.com/search/repositories?q={}&sort=updated&order=desc&per_page={}", 
        query, 
        limit.min(100) // GitHub API limit
    );
    
    println!("Searching GitHub with query: {}", query);
    
    // Make the HTTP request
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("User-Agent", "AutoPR/1.0")
        .send()
        .await?;
    
    if !response.status().is_success() {
        return Err(format!("GitHub API request failed with status: {}", response.status()).into());
    }
    
    let search_result: GitHubSearchResult = response.json().await?;
    
    println!("Found {} repositories matching criteria", search_result.total_count);
    
    // Filter out very large repositories that would take too long to clone
    // But still include smaller repositories within the specified star range
    let filtered_repos: Vec<GitHubRepo> = search_result.items
        .into_iter()
        .filter(|repo| repo.stargazers_count >= min_stars && repo.stargazers_count <= max_stars && repo.forks_count < 1000)
        .take(limit as usize)
        .collect();
    
    println!("Filtered to {} repositories suitable for analysis", filtered_repos.len());
    
    Ok(DiscoveryResult {
        repositories: filtered_repos,
        total_count: search_result.total_count,
    })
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
    
    println!("Filtering {} repositories for those without tests", repos.len());
    repos
}