//! Test discovery functionality

use autoPR::discovery::github_discovery;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing repository discovery...");
    
    // Test with small limits to avoid rate limiting
    let result = github_discovery::discover_repos_with_stats(
        10,   // min stars
        100,  // max stars
        5,    // limit
        "2020-01-01" // date after
    ).await?;
    
    println!("Found {} repositories", result.repositories.len());
    println!("Total count: {}", result.total_count);
    
    for repo in result.repositories {
        println!("- {} (⭐ {}) - {}", repo.full_name, repo.stargazers_count, repo.html_url);
    }
    
    Ok(())
}