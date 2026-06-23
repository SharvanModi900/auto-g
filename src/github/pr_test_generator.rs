//! GitHub PR Test Generator
//! Generates tests for PRs that lack tests using template-based generation

use crate::generation::advanced_generator::AdvancedGenerator;
use crate::github::pr_classifier::{classify_pr, get_repository_prs};
use crate::repository::repo::prepare_repo_for_analysis;
use git2::Repository;
use octocrab::params::State;
use std::path::Path;

/// Represents a PR that needs tests generated
#[derive(Debug)]
pub struct PrTestGenerationRequest {
    pub owner: String,
    pub repo: String,
    pub pr_number: u64,
}

/// Result of test generation for a PR
#[derive(Debug)]
pub struct PrTestGenerationResult {
    pub pr_number: u64,
    pub generated_tests: String,
    pub files_analyzed: Vec<String>,
    pub success: bool,
    pub message: String,
}

/// Generate tests for a specific PR
pub async fn generate_tests_for_pr(
    request: PrTestGenerationRequest,
) -> Result<PrTestGenerationResult, Box<dyn std::error::Error>> {
    println!(
        "Generating tests for PR {}/{} #{}",
        request.owner, request.repo, request.pr_number
    );

    // Create advanced generator
    let generator = AdvancedGenerator::new()?;

    // Clone the repository to a temporary directory
    let repo_url = format!("https://github.com/{}/{}.git", request.owner, request.repo);
    let local_repo_path = prepare_repo_for_analysis(&repo_url)?;

    // Get PR information
    let prs = get_repository_prs(&request.owner, &request.repo, 100).await?;
    let target_pr = prs.iter().find(|pr| pr.number == request.pr_number);

    if target_pr.is_none() {
        return Ok(PrTestGenerationResult {
            pr_number: request.pr_number,
            generated_tests: String::new(),
            files_analyzed: vec![],
            success: false,
            message: format!("PR #{} not found", request.pr_number),
        });
    }

    let pr = target_pr.unwrap();
    println!("Found PR: {}", pr.title);

    // Classify the PR to understand its type
    let (pr_type, confidence) = classify_pr(pr);
    println!(
        "PR classified as {:?} with confidence {:.2}%",
        pr_type,
        confidence * 100.0
    );

    // Identify which files in the PR need tests using the new targeted approach
    let files_needing_tests = identify_files_needing_tests_targeted(&local_repo_path, pr).await?;

    if files_needing_tests.is_empty() {
        return Ok(PrTestGenerationResult {
            pr_number: request.pr_number,
            generated_tests: String::new(),
            files_analyzed: vec![],
            success: true,
            message: "No files found that need tests".to_string(),
        });
    }

    // Generate tests for each file using the new targeted approach
    let mut all_generated_tests = String::new();
    let mut analyzed_files = Vec::new();

    for file_path in &files_needing_tests {
        println!("Generating tests for file: {}", file_path);

        // Check if this is a Rust file
        if file_path.ends_with(".rs") {
            let full_path = format!("{}/{}", local_repo_path, file_path);

            // Read the file content
            if let Ok(content) = std::fs::read_to_string(&full_path) {
                // Use the targeted approach to generate tests
                match crate::generation::generator::generate_tests_for_file(&content) {
                    Ok(file_tests) => {
                        if !file_tests.trim().is_empty() {
                            all_generated_tests
                                .push_str(&format!("// Tests for {}\n{}\n", file_path, file_tests));
                            analyzed_files.push(file_path.clone());
                        }
                    }
                    Err(e) => {
                        println!("Warning: Failed to generate tests for {}: {}", file_path, e);
                    }
                }
            }
        }
    }

    let success = !all_generated_tests.is_empty();
    let message = if success {
        format!(
            "Successfully generated tests for {} files",
            analyzed_files.len()
        )
    } else {
        "No tests were generated".to_string()
    };

    Ok(PrTestGenerationResult {
        pr_number: request.pr_number,
        generated_tests: all_generated_tests,
        files_analyzed: analyzed_files,
        success,
        message,
    })
}

/// Identify which files in a PR need tests using a targeted approach
async fn identify_files_needing_tests_targeted(
    repo_path: &str,
    _pr: &crate::github::pr_classifier::PullRequest,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let _repo = Repository::open(Path::new(repo_path))?;

    // Use a more targeted approach:
    // 1. Look at files modified in the PR
    // 2. Check if they already have tests
    // 3. Return files that don't have tests

    let mut files_needing_tests = Vec::new();

    // In a real implementation, we would:
    // 1. Use the GitHub API to get the actual files changed in the PR
    // 2. For each file, check if there are corresponding test files
    // 3. Return files that lack tests

    // For this example, we'll just return a sample of Rust files
    // that don't already have tests in the repository

    // Simple approach: look for .rs files that don't have "_test" in their name
    // and assume they need tests
    for entry in std::fs::read_dir(repo_path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            if let Some(file_name) = path.file_name() {
                if let Some(file_str) = file_name.to_str() {
                    if file_str.ends_with(".rs") && !file_str.contains("_test") {
                        files_needing_tests.push(file_str.to_string());
                    }
                }
            }
        }
    }

    Ok(files_needing_tests)
}

/// Check if a file already has tests
fn has_existing_tests(file_path: &str) -> bool {
    // In a real implementation, this would:
    // 1. Look for test modules in the file (#[cfg(test)] sections)
    // 2. Look for corresponding test files
    // 3. Return true if tests are found, false otherwise

    // For now, we'll just check if the file name contains "test"
    file_path.contains("test") || file_path.contains("Test")
}

/// Submit generated tests as a comment on the PR
pub async fn submit_tests_as_pr_comment(
    owner: &str,
    repo: &str,
    pr_number: u64,
    tests: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // This would use octocrab to post a comment on the PR
    // For now, we'll just print the tests
    println!(
        "Would submit the following tests as a comment on PR #{}/{} #{}:",
        owner, repo, pr_number
    );
    println!("{}", tests);

    // In a real implementation:
    // let octocrab = Octocrab::builder().build()?;
    // octocrab.issues(owner, repo).create_comment(pr_number, tests).await?;

    Ok(())
}

/// Better approach: Generate tests for specific functions in a PR without cloning entire repository
/// This function analyzes a PR using GitHub API and generates targeted tests
pub async fn generate_tests_for_pr_targeted(
    request: PrTestGenerationRequest,
    github_token: Option<&str>,
) -> Result<PrTestGenerationResult, Box<dyn std::error::Error>> {
    println!(
        "Generating targeted tests for PR {}/{} #{}",
        request.owner, request.repo, request.pr_number
    );

    // Use GitHub API to get PR files directly without cloning
    let files = get_pr_files_via_api(
        &request.owner,
        &request.repo,
        request.pr_number,
        github_token,
    )
    .await?;

    let mut all_generated_tests = String::new();
    let mut analyzed_files = Vec::new();

    // For each file in the PR, generate targeted tests
    for file_info in &files {
        if file_info.filename.ends_with(".rs") && !file_info.filename.contains("_test") {
            println!("Analyzing file: {}", file_info.filename);

            // Get file content from GitHub
            if let Some(content) = get_file_content_via_api(
                &request.owner,
                &request.repo,
                &file_info.filename,
                github_token,
            )
            .await?
            {
                // Generate tests for this file
                match crate::generation::generator::generate_tests_for_file(&content) {
                    Ok(file_tests) => {
                        if !file_tests.trim().is_empty() {
                            all_generated_tests.push_str(&format!(
                                "// Tests for {}\n{}\n",
                                file_info.filename, file_tests
                            ));
                            analyzed_files.push(file_info.filename.clone());
                        }
                    }
                    Err(e) => {
                        println!(
                            "Warning: Failed to generate tests for {}: {}",
                            file_info.filename, e
                        );
                    }
                }
            }
        }
    }

    let success = !all_generated_tests.is_empty();
    let message = if success {
        format!(
            "Successfully generated tests for {} files using targeted approach",
            analyzed_files.len()
        )
    } else {
        "No tests were generated using targeted approach".to_string()
    };

    Ok(PrTestGenerationResult {
        pr_number: request.pr_number,
        generated_tests: all_generated_tests,
        files_analyzed: analyzed_files,
        success,
        message,
    })
}

/// Information about a file in a PR
#[derive(Debug)]
struct PrFileInfo {
    filename: String,
    status: String, // added, modified, removed
}

/// Get files changed in a PR using GitHub API
async fn get_pr_files_via_api(
    owner: &str,
    repo: &str,
    pr_number: u64,
    token: Option<&str>,
) -> Result<Vec<PrFileInfo>, Box<dyn std::error::Error>> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/pulls/{}/files",
        owner, repo, pr_number
    );

    let client = reqwest::Client::new();
    let mut request = client.get(&url).header("User-Agent", "AutoPR/1.0");

    if let Some(token) = token {
        request = request.header("Authorization", format!("token {}", token));
    }

    let response = request.send().await?;

    if !response.status().is_success() {
        return Err(format!("Failed to fetch PR files: {}", response.status()).into());
    }

    // Parse response
    let json: serde_json::Value = response.json().await?;

    let mut files = Vec::new();

    if let Some(files_array) = json.as_array() {
        for file_value in files_array {
            if let (Some(filename), Some(status)) = (
                file_value["filename"].as_str(),
                file_value["status"].as_str(),
            ) {
                files.push(PrFileInfo {
                    filename: filename.to_string(),
                    status: status.to_string(),
                });
            }
        }
    }

    Ok(files)
}

/// Get file content from GitHub using API
async fn get_file_content_via_api(
    owner: &str,
    repo: &str,
    file_path: &str,
    token: Option<&str>,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/contents/{}",
        owner, repo, file_path
    );

    let client = reqwest::Client::new();
    let mut request = client.get(&url).header("User-Agent", "AutoPR/1.0");

    if let Some(token) = token {
        request = request.header("Authorization", format!("token {}", token));
    }

    let response = request.send().await?;

    if !response.status().is_success() {
        return Ok(None);
    }

    // Parse response
    let json: serde_json::Value = response.json().await?;

    if let Some(content) = json["content"].as_str() {
        // Decode base64 content
        let decoded_content = base64::decode(content)?;
        let content_str = String::from_utf8(decoded_content)?;
        Ok(Some(content_str))
    } else {
        Ok(None)
    }
}
