//! Repository analyzer module
//! Analyzes repositories for missing tests, documentation, and other issues

use std::sync::mpsc;
use walkdir::WalkDir;
use serde_json::Value;
use crate::verification::verifier::{self, verify_code};

/// Analyze a repository for missing tests and documentation
pub fn analyze_repository(
    repo_path: &str,
    sender: Option<mpsc::Sender<String>>,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut results = Vec::new();
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    // Send initial status update
    if let Some(ref s) = sender {
        let _ = s.send("Starting repository analysis...".to_string());
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    // Run code quality analysis automatically
    if let Some(ref s) = sender {
        let _ = s.send("Running code quality analysis...".to_string());
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    // Run detailed code quality analysis
    match verifier::analyze_code_quality(repo_path) {
        Ok(issues) => {
            if !issues.is_empty() {
                results.push("=== Code Quality Issues ===".to_string());
                for issue in &issues {
                    let severity = match issue.severity {
                        verifier::Severity::Low => "Low",
                        verifier::Severity::Medium => "Medium",
                        verifier::Severity::High => "High",
                        verifier::Severity::Critical => "Critical",
                    };
                    
                    let issue_type = match issue.issue_type {
                        verifier::IssueType::Formatting => "Formatting",
                        verifier::IssueType::Lint => "Lint",
                        verifier::IssueType::Complexity => "Complexity",
                        verifier::IssueType::Documentation => "Documentation",
                        verifier::IssueType::TODO => "TODO",
                        verifier::IssueType::FIXME => "FIXME",
                        verifier::IssueType::Performance => "Performance",
                        verifier::IssueType::Structure => "Structure",
                        verifier::IssueType::Declaration => "Declaration",
                    };
                    
                    if let Some(line) = issue.line_number {
                        results.push(format!(
                            "[{}] {} issue in {} at line {}: {}",
                            severity, issue_type, issue.file_path, line, issue.message
                        ));
                    } else {
                        results.push(format!(
                            "[{}] {} issue in {}: {}",
                            severity, issue_type, issue.file_path, issue.message
                        ));
                    }
                    
                    if let Some(ref suggestion) = issue.suggestion {
                        results.push(format!("  Suggestion: {}", suggestion));
                    }
                }
            } else {
                results.push("✅ No code quality issues found.".to_string());
            }
        }
        Err(e) => {
            results.push(format!("❌ Code quality analysis failed: {}", e));
        }
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    // Check for missing tests
    if let Some(ref s) = sender {
        let _ = s.send("Checking for missing tests...".to_string());
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    match find_missing_tests(repo_path) {
        Ok(test_results) => {
            results.extend(test_results);
        }
        Err(e) => {
            results.push(format!("Error checking missing tests: {}", e));
        }
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    // Check for missing documentation
    if let Some(ref s) = sender {
        let _ = s.send("Checking for missing documentation...".to_string());
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    match find_missing_documentation(repo_path) {
        Ok(doc_results) => {
            results.extend(doc_results);
        }
        Err(e) => {
            results.push(format!("Error checking missing documentation: {}", e));
        }
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    // Generate test suggestions
    if let Some(ref s) = sender {
        let _ = s.send("Generating test suggestions...".to_string());
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    match find_missing_tests(repo_path) {
        Ok(suggestions) => {
            results.extend(suggestions);
        }
        Err(e) => {
            results.push(format!("Error generating test suggestions: {}", e));
        }
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    // Run verification
    if let Some(ref s) = sender {
        let _ = s.send("Running verification checks...".to_string());
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    match verify_code(repo_path) {
        Ok(verification_results) => {
            results.extend(verification_results);
        }
        Err(e) => {
            results.push(format!("Error running verification: {}", e));
        }
    }
    
    // Add a small delay to reduce CPU usage
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    Ok(results)
}

/// Find files that are missing documentation in a repository
pub fn find_missing_documentation(repo_path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut missing_docs = Vec::new();

    println!("🔍 Scanning for files missing documentation...");

    // Walk through all files in the repository
    for entry in WalkDir::new(repo_path).into_iter().filter_map(|e| e.ok()) {
        // Add a small delay to reduce CPU usage during analysis
        std::thread::sleep(std::time::Duration::from_millis(1));

        let path = entry.path();

        // Skip non-Rust files and hidden directories
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }

        if path.components().any(|c| c.as_os_str() == ".git") {
            continue;
        }

        // Check if the file has documentation
        if !has_documentation(path)? {
            if let Some(path_str) = path.to_str() {
                missing_docs.push(path_str.to_string());
            }
        }
    }

    println!(
        "   Found {} files missing documentation",
        missing_docs.len()
    );
    Ok(missing_docs)
}

/// Check if a file has documentation
fn has_documentation(file_path: &std::path::Path) -> Result<bool, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(file_path)?;

    // Simple check: look for doc comments (/// or //!)
    // This is a basic implementation and could be improved
    let has_doc_comments = content.contains("///") || content.contains("//!");

    Ok(has_doc_comments)
}

/// Find files that are missing tests in a repository
pub fn find_missing_tests(repo_path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut missing_tests = Vec::new();

    println!("🔍 Scanning for files missing tests...");

    // Walk through all files in the repository
    for entry in WalkDir::new(repo_path).into_iter().filter_map(|e| e.ok()) {
        // Add a small delay to reduce CPU usage during analysis
        std::thread::sleep(std::time::Duration::from_millis(1));

        let path = entry.path();

        // Skip non-Rust files and hidden directories
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }

        if path.components().any(|c| c.as_os_str() == ".git") {
            continue;
        }

        // Skip test files themselves
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.contains("_test"))
            == Some(true)
        {
            continue;
        }

        // Check if the file has tests
        if !has_tests(path)? {
            if let Some(path_str) = path.to_str() {
                missing_tests.push(path_str.to_string());
            }
        }
    }

    println!("   Found {} files missing tests", missing_tests.len());
    Ok(missing_tests)
}

/// Check if a file has tests
fn has_tests(file_path: &std::path::Path) -> Result<bool, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(file_path)?;

    // Simple check: look for common test patterns
    // This is a basic implementation and could be improved
    let has_tests = content.contains("#[test]")
        || content.contains("fn test_")
        || content.contains("mod test")
        || content.contains("mod tests");

    Ok(has_tests)
}

/// Analyze a codebase and return a list of findings
pub fn analyze_codebase(repo_path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut findings = Vec::new();

    println!("🔍 Starting comprehensive codebase analysis...");

    // Find files missing documentation
    match find_missing_documentation(repo_path) {
        Ok(missing_docs) => {
            if !missing_docs.is_empty() {
                findings.push(format!(
                    "Found {} files missing documentation",
                    missing_docs.len()
                ));
                for file in missing_docs.iter().take(3) {
                    findings.push(format!("  - {}", file));
                }
                if missing_docs.len() > 3 {
                    findings.push(format!("  ... and {} more files", missing_docs.len() - 3));
                }
            } else {
                findings.push("✅ All files have documentation".to_string());
            }
        }
        Err(e) => {
            findings.push(format!("Error finding missing documentation: {}", e));
        }
    }

    // Find files missing tests
    match find_missing_tests(repo_path) {
        Ok(missing_tests) => {
            if !missing_tests.is_empty() {
                findings.push(format!("Found {} files missing tests", missing_tests.len()));
                for file in missing_tests.iter().take(3) {
                    findings.push(format!("  - {}", file));
                }
                if missing_tests.len() > 3 {
                    findings.push(format!("  ... and {} more files", missing_tests.len() - 3));
                }
            } else {
                findings.push("✅ All files have tests".to_string());
            }
        }
        Err(e) => {
            findings.push(format!("Error finding missing tests: {}", e));
        }
    }

    // If no issues found, add a positive message
    if findings.is_empty() {
        findings.push("No major issues found in codebase analysis".to_string());
    }

    println!("✅ Codebase analysis complete");
    Ok(findings)
}

/// Better approach: Analyze specific files without cloning entire repository
/// This function analyzes a single file directly from GitHub using the GitHub API
pub async fn analyze_file_from_github(
    owner: &str,
    repo: &str,
    file_path: &str,
    token: Option<&str>,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    // Construct GitHub API URL to get file content
    let url = format!(
        "https://api.github.com/repos/{}/{}/contents/{}",
        owner, repo, file_path
    );

    // Create HTTP client
    let client = reqwest::Client::new();

    // Build request with proper headers
    let mut request = client.get(&url).header("User-Agent", "AutoPR/1.0");

    // Add authentication if token is provided
    if let Some(token) = token {
        request = request.header("Authorization", format!("token {}", token));
    }

    // Make request
    let response = request.send().await?;

    if !response.status().is_success() {
        return Err(format!("Failed to fetch file from GitHub: {}", response.status()).into());
    }

    // Parse response
    let json: Value = response.json().await?;

    // Extract content (it's base64 encoded)
    if let Some(content) = json["content"].as_str() {
        // Decode base64 content
        let decoded_content = base64::decode(content)?;
        let content_str = String::from_utf8(decoded_content)?;

        // Analyze the content
        let mut findings = Vec::new();

        // Check for documentation
        if !has_inline_documentation(&content_str) {
            findings.push("Missing inline documentation".to_string());
        }

        // Find functions that need tests
        let functions_without_tests = find_functions_without_tests(&content_str);
        if !functions_without_tests.is_empty() {
            findings.push(format!(
                "Found {} functions without tests:",
                functions_without_tests.len()
            ));
            for func in functions_without_tests.iter().take(5) {
                findings.push(format!("  - {}", func));
            }
        }

        Ok(findings)
    } else {
        Err("Failed to extract file content from GitHub API response".into())
    }
}

/// Check for inline documentation in code
fn has_inline_documentation(content: &str) -> bool {
    content.contains("///") || content.contains("//!")
}

/// Find functions that likely don't have tests
fn find_functions_without_tests(content: &str) -> Vec<String> {
    let mut functions = Vec::new();

    // Simple regex to find public function definitions
    let re = regex::Regex::new(r"pub fn (\w+)\s*\(").unwrap();

    for cap in re.captures_iter(content) {
        let func_name = cap[1].to_string();

        // Skip common utility functions that might not need tests
        if !should_skip_function(&func_name) {
            functions.push(func_name);
        }
    }

    functions
}

/// Determine if a function should be skipped from test analysis
fn should_skip_function(name: &str) -> bool {
    // Skip common utility functions that are typically not tested individually
    let skip_list = [
        "new",
        "default",
        "clone",
        "debug",
        "display",
        "from",
        "into",
        "as_ref",
        "as_mut",
        "deref",
        "deref_mut",
        "borrow",
        "borrow_mut",
    ];

    skip_list.contains(&name)
}

/// Generate targeted test suggestions for specific functions
pub fn generate_targeted_test_suggestions(
    content: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut suggestions = Vec::new();

    // Find function definitions - improved regex to match both public and private functions
    // This will match functions like:
    // pub fn function_name(...)
    // fn function_name(...)
    let re = regex::Regex::new(r"(?:pub\s+)?fn\s+(\w+)\s*\(\s*([^)]*)\s*\)(?:\s*->\s*([^{\n]+))?")
        .unwrap();

    for cap in re.captures_iter(content) {
        let func_name = &cap[1];
        let params = &cap[2];
        let return_type = cap.get(3).map(|m| m.as_str().trim());

        // Skip common utility functions that are typically not tested individually
        if should_skip_function(func_name) {
            continue;
        }

        // Skip main function as it's typically not unit tested
        if func_name == "main" {
            continue;
        }

        // Generate a more descriptive test suggestion
        let params_description = if params.is_empty() {
            "no parameters".to_string()
        } else {
            // Count the number of parameters for a more user-friendly description
            let param_count = params.split(',').count();
            format!(
                "{} parameter{}",
                param_count,
                if param_count > 1 { "s" } else { "" }
            )
        };

        let return_description = if let Some(rt) = return_type {
            format!(" returning {}", rt.trim())
        } else {
            "".to_string()
        };

        // Create a more meaningful suggestion that explains the function's purpose
        let suggestion = format!(
            "Consider writing a test for `{}` with {}{}",
            func_name, params_description, return_description
        );

        suggestions.push(suggestion);
    }

    Ok(suggestions)
}

/// Generate targeted test suggestions for all Rust files in a repository
pub fn generate_targeted_test_suggestions_for_repository(
    repo_path: &str,
    log_sender: &mpsc::Sender<String>,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut all_suggestions = Vec::new();

    // Walk through all files in the repository
    for entry in walkdir::WalkDir::new(repo_path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();

        // Skip non-Rust files and hidden directories
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }

        if path.components().any(|c| c.as_os_str() == ".git") {
            continue;
        }

        // Skip test files themselves
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.contains("_test"))
            == Some(true)
        {
            continue;
        }

        // Read file content
        if let Ok(content) = std::fs::read_to_string(path) {
            // Generate suggestions for this file
            match generate_targeted_test_suggestions(&content) {
                Ok(file_suggestions) => {
                    if !file_suggestions.is_empty() {
                        if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                            let _ = log_sender.send(format!("Generated suggestions for {}", file_name));
                            all_suggestions.extend(file_suggestions);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error generating suggestions for {:?}: {}", path, e);
                }
            }
        }
    }

    Ok(all_suggestions)
}
