/// Repository analysis module
/// Handles the analysis of repositories for missing tests and documentation

use crate::CloneConfig;
use crate::repository::repo;
use std::sync::mpsc;
use crate::analysis::analyzer::generate_targeted_test_suggestions_for_repository;

/// Perform repository analysis
pub fn analyze_repository(
    repo_url: &str,
    _clone_config: &CloneConfig,
    log_sender: mpsc::Sender<String>,
) -> Result<Vec<String>, String> {
    // Send log message
    let _ = log_sender.send(format!("Starting analysis of repository: {}", repo_url));

    // Prepare repository for analysis (clone if remote) with progress updates
    println!("Preparing repository for analysis: {}", repo_url);

    // Use the progress-aware function for better feedback
    match repo::prepare_repo_for_analysis_with_progress(repo_url, |progress| {
        // Send detailed progress updates more frequently
        // Report every 50 objects or every 500 KiB to balance detail with performance
        if progress.received_objects() % 50 == 0
            || progress.received_objects() == progress.total_objects()
            || (progress.received_bytes() / 1024) % 500 == 0
            || progress.received_objects() == 1
        {
            let progress_msg = format!(
                "Cloning: {}/{} objects, {} KiB received",
                progress.received_objects(),
                progress.total_objects(),
                progress.received_bytes() / 1024
            );
            let _ = log_sender.send(progress_msg);
        }
        true // Continue cloning
    }) {
        Ok(analysis_path) => {
            let _ = log_sender.send("Repository cloned successfully".to_string());
            println!("Repository prepared for analysis at: {}", analysis_path);
            let analysis_path_str = analysis_path.clone();

            // Verify we can access the directory
            match std::fs::metadata(&analysis_path) {
                Ok(metadata) => {
                    if !metadata.is_dir() {
                        let error_msg = format!("Analysis path is not a directory: {}", analysis_path);
                        let _ = log_sender.send(format!("❌ {}", error_msg));
                        return Err(error_msg);
                    }
                }
                Err(e) => {
                    let error_msg = format!("Cannot access analysis directory '{}': {}", analysis_path, e);
                    let _ = log_sender.send(format!("❌ {}", error_msg));
                    return Err(error_msg);
                }
            }

            // Extract repository name
            let repo_name = if repo_url.contains('/') {
                let parts: Vec<&str> = repo_url.trim_end_matches(".git").split('/').collect();
                parts.last().unwrap_or(&"unknown_repo").to_string()
            } else {
                "unknown_repo".to_string()
            };

            // Run analyzer functionality
            let _ = log_sender.send("🔍 Test Analysis: Finding missing tests...".to_string());
            println!("Finding missing tests...");
            match crate::analysis::analyzer::find_missing_tests(&analysis_path_str) {
                Ok(missing_tests) => {
                    let _ = log_sender.send("✅ Test Analysis: Completed".to_string());
                    let mut results = vec![];
                    results.push("=== Repository Analysis Results ===".to_string());
                    results.push("Repository cloning and preparation: ✅ Completed".to_string());
                    results.push(format!("  Cloned to: {}", analysis_path_str).to_string());
                    results.push(format!("  Repository name: {}", repo_name).to_string());

                    if missing_tests.is_empty() {
                        results.push("✅ No missing tests found".to_string());
                        let _ =
                            log_sender.send("✅ Test Analysis: No missing tests found".to_string());
                    } else {
                        results.push(format!(
                            "⚠️  Found {} files with missing tests:",
                            missing_tests.len()
                        ));
                        let _ = log_sender.send(format!(
                            "⚠️  Test Analysis: Found {} files with missing tests",
                            missing_tests.len()
                        ));
                        for file in missing_tests {
                            results.push(format!("  - {}", file));
                        }
                    }

                    // Also check for documentation
                    results.push("Documentation analysis: 🔍 In progress...".to_string());
                    let _ = log_sender.send(
                        "📚 Documentation Analysis: Finding missing documentation...".to_string(),
                    );
                    println!("Finding missing documentation...");
                    match crate::analysis::analyzer::find_missing_documentation(&analysis_path_str) {
                        Ok(missing_docs) => {
                            let _ =
                                log_sender.send("✅ Documentation Analysis: Completed".to_string());
                            // Update the documentation analysis status
                            results.pop(); // Remove the "in progress" message
                            if !missing_docs.is_empty() {
                                results
                                    .push("📝 Found files with missing documentation:".to_string());
                                let _ = log_sender.send(format!("📝 Documentation Analysis: Found {} files with missing documentation", missing_docs.len()));
                                for file in missing_docs {
                                    results.push(format!("  - {}", file));
                                }
                            } else {
                                results.push("📝 Documentation analysis: ✅ All files appear to have documentation".to_string());
                                let _ = log_sender.send("✅ Documentation Analysis: All files appear to have documentation".to_string());
                            }
                        }
                        Err(e) => {
                            let _ = log_sender.send(format!(
                                "❌ Documentation Analysis: Error checking documentation: {}",
                                e
                            ));
                            // Update the documentation analysis status with error
                            results.pop(); // Remove the "in progress" message
                            results.push(format!("❌ Error checking documentation: {}", e));
                        }
                    }

                    // Add targeted test suggestions
                    results.push("Targeted test suggestions: 🔍 In progress...".to_string());
                    let _ = log_sender.send(
                        "💡 Test Suggestions: Generating targeted test suggestions...".to_string(),
                    );
                    match generate_targeted_test_suggestions_for_repository(&analysis_path_str, &log_sender) {
                        Ok(suggestions) => {
                            results.pop(); // Remove the "in progress" message
                            if !suggestions.is_empty() {
                                results.push("🎯 Targeted test suggestions:".to_string());
                                for suggestion in suggestions {
                                    results.push(format!("  - {}", suggestion));
                                }
                            } else {
                                results.push("🎯 Targeted test suggestions: No specific functions found that need test suggestions".to_string());
                            }
                            let _ = log_sender.send(
                                "✅ Test Suggestions: Generated targeted test suggestions"
                                    .to_string(),
                            );
                        }
                        Err(e) => {
                            results.pop(); // Remove the "in progress" message
                            results.push(format!("❌ Error generating test suggestions: {}", e));
                            let _ = log_sender.send(format!(
                                "❌ Test Suggestions: Error generating test suggestions: {}",
                                e
                            ));
                        }
                    }

                    // Add verification step
                    results.push("Verification: 🔍 In progress...".to_string());
                    let _ = log_sender
                        .send("🔍 Verification: Running verification checks...".to_string());
                    match crate::verification::verifier::verify_code(&analysis_path_str) {
                        Ok(verification_results) => {
                            results.pop(); // Remove the "in progress" message
                            results.push("🔍 Verification results:".to_string());
                            for result in verification_results {
                                results.push(format!("  {}", result));
                            }
                            let _ = log_sender
                                .send("✅ Verification: Completed successfully".to_string());
                        }
                        Err(e) => {
                            results.pop(); // Remove the "in progress" message
                            results.push(format!("❌ Verification failed: {}", e));
                            let _ = log_sender
                                .send(format!("❌ Verification: Failed with error: {}", e));
                        }
                    }

                    results.push("Analysis complete: ✅".to_string());
                    let _ = log_sender.send("🎉 Analysis complete".to_string());
                    Ok(results)
                }
                Err(e) => {
                    let error_msg = format!("Error analyzing repository for tests: {}", e);
                    let _ = log_sender.send(format!("❌ {}", error_msg));
                    Ok(vec![
                        "Repository cloning and preparation: ✅ Completed".to_string(),
                        format!("❌ Error analyzing repository for tests: {}", e),
                        "Analysis complete: ⚠️  With errors".to_string(),
                    ])
                }
            }
        }
        Err(e) => {
            let error_msg = format!("Error preparing repository: {}", e);
            let _ = log_sender.send(format!("❌ {}", error_msg));
            Ok(vec![format!("❌ Error preparing repository: {}", e)])
        }
    }
}