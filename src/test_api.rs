//! Simple test to check if GitHub API is returning data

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
}

/// Search result from GitHub API
#[derive(Debug, Deserialize)]
pub struct GitHubSearchResult {
    pub total_count: u32,
    pub incomplete_results: bool,
    pub items: Vec<GitHubRepo>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing GitHub API connection...");
    
    // Build the GitHub search query
    let query = "language:rust stars:100..1000 pushed:>2020-01-01";
    let url = format!(
        "https://api.github.com/search/repositories?q={}&sort=updated&order=desc&per_page=5", 
        query
    );
    
    println!("Searching GitHub with query: {}", query);
    println!("GitHub API URL: {}", url);
    
    // Make the HTTP request
    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .header("User-Agent", "AutoPR/1.0")
        .send()
        .await?;
    
    println!("GitHub API response status: {}", response.status());
    
    if !response.status().is_success() {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        eprintln!("GitHub API request failed with status: {} - {}", status, error_text);
        return Err(format!("GitHub API request failed with status: {} - {}", status, error_text).into());
    }
    
    let search_result: GitHubSearchResult = response.json().await?;
    
    println!("Found {} repositories matching criteria", search_result.total_count);
    println!("Number of items in response: {}", search_result.items.len());
    
    // Print first few repositories
    for (i, repo) in search_result.items.iter().take(3).enumerate() {
        println!("Repo {}: {} - {} stars, {} forks", i+1, repo.full_name, repo.stargazers_count, repo.forks_count);
    }
    
    Ok(())
}