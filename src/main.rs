mod cli;

use cli::parse_args;
use std::process;
use autoPR::load_config;
use autoPR::analysis::analyzer;
use autoPR::repository::repo;
use autoPR::discovery;

#[tokio::main]
async fn main() {
    let args = parse_args();
    
    println!("AutoPR - Autonomous Code Improvement & Test Generation System");
    
    // Load configuration
    match load_config(&args.config) {
        Ok(config) => {
            println!("Configuration loaded successfully");
            
            if args.now {
                println!("Running AutoPR immediately...");
                
                // Check if we should discover repositories automatically
                if args.repository.is_none() && config.repository_url.is_empty() {
                    println!("Discovering public repositories automatically...");
                    
                    // Discover all public repositories (no star/fork requirements)
                    match discovery::github_discovery::discover_repos_with_missing_tests(0, 1000, 5).await {
                        Ok(repos) => {
                            println!("Discovered {} repositories", repos.len());
                            for repo in repos.iter().take(3) { // Show first 3
                                println!("  - {} ({} stars) - {}", repo.full_name, repo.stargazers_count, repo.html_url);
                            }
                            
                            if !repos.is_empty() {
                                // Analyze the first repository as an example
                                let first_repo = &repos[0];
                                println!("Analyzing repository: {}", first_repo.html_url);
                                
                                // Prepare repository for analysis (clone if remote)
                                match repo::prepare_repo_for_analysis(&first_repo.html_url) {
                                    Ok(analysis_path) => {
                                        println!("Repository prepared for analysis at: {}", analysis_path);
                                        // Demonstrate analyzer functionality
                                        match analyzer::find_missing_tests(&analysis_path) {
                                            Ok(missing_tests) => {
                                                if missing_tests.is_empty() {
                                                    println!("No missing tests found");
                                                } else {
                                                    println!("Found {} files with missing tests:", missing_tests.len());
                                                    for file in missing_tests {
                                                        println!("  - {}", file);
                                                    }
                                                }
                                            },
                                            Err(e) => {
                                                eprintln!("Error analyzing repository: {}", e);
                                            }
                                        }
                                    },
                                    Err(e) => {
                                        eprintln!("Error preparing repository: {}", e);
                                    }
                                }
                            }
                        },
                        Err(e) => {
                            eprintln!("Error discovering repositories: {}", e);
                        }
                    }
                } else {
                    // Use specified repository
                    let repo_url = args.repository.unwrap_or_else(|| config.repository_url.clone());
                    println!("Repository URL: {}", repo_url);
                    println!("Analyzing repository: {}", repo_url);
                    
                    // Prepare repository for analysis (clone if remote)
                    match repo::prepare_repo_for_analysis(&repo_url) {
                        Ok(analysis_path) => {
                            println!("Repository prepared for analysis at: {}", analysis_path);
                            // Demonstrate analyzer functionality
                            match analyzer::find_missing_tests(&analysis_path) {
                                Ok(missing_tests) => {
                                    if missing_tests.is_empty() {
                                        println!("No missing tests found");
                                    } else {
                                        println!("Found {} files with missing tests:", missing_tests.len());
                                        for file in missing_tests {
                                            println!("  - {}", file);
                                        }
                                    }
                                },
                                Err(e) => {
                                    eprintln!("Error analyzing repository: {}", e);
                                }
                            }
                        },
                        Err(e) => {
                            eprintln!("Error preparing repository: {}", e);
                        }
                    }
                }
            } else {
                println!("Scheduling AutoPR...");
                // TODO: Implement scheduled run
            }
        },
        Err(e) => {
            eprintln!("Failed to load configuration: {}", e);
            process::exit(1);
        }
    }
    
    // TODO: Implement main application flow
}
