//! Code analysis module
//! Detects missing tests, documentation, and refactoring opportunities

use std::path::Path;
use walkdir::WalkDir;

/// Analyze a repository for missing tests
pub fn find_missing_tests(path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut missing_tests = Vec::new();
    
    // Define patterns for source files that should have tests
    let source_patterns = vec![".rs"];
    
    // Walk through the directory
    for entry in WalkDir::new(path).into_iter().filter_entry(|e| {
        // Skip target directory and its contents
        !e.path().to_string_lossy().contains("target")
    }) {
        let entry = entry?;
        let file_path = entry.path();
        
        // Check if it's a file and matches our source patterns
        if file_path.is_file() {
            let extension = file_path.extension().and_then(|ext| ext.to_str()).unwrap_or("");
            
            let extension_with_dot = format!(".{}", extension);
            if source_patterns.contains(&extension_with_dot.as_str()) {
                // Skip test files themselves
                let file_name = file_path.file_name().and_then(|name| name.to_str()).unwrap_or("");
                if file_name.ends_with("_test.rs") || file_name == "tests.rs" {
                    continue;
                }
                
                // Check if there's a corresponding test file
                let has_test = check_for_test_file(file_path, path)?;
                
                if !has_test {
                    missing_tests.push(file_path.to_string_lossy().to_string());
                }
            }
        }
    }
    
    Ok(missing_tests)
}

/// Check if a source file has a corresponding test file
fn check_for_test_file(source_path: &Path, repo_path: &str) -> Result<bool, Box<dyn std::error::Error>> {
    // For Rust files, check if there's a corresponding test file
    // This is a simplified check - in a real implementation, we'd want to be more sophisticated
    
    let file_name = source_path.file_name().and_then(|name| name.to_str()).unwrap_or("");
    let parent_dir = source_path.parent().unwrap_or(Path::new(""));
    
    // Look for test files in the same directory or in a tests/ directory
    let test_file_name = format!("{}_test.rs", file_name.trim_end_matches(".rs"));
    
    // Check same directory
    let test_path = parent_dir.join(&test_file_name);
    if test_path.exists() {
        return Ok(true);
    }
    
    // Check tests/ directory
    let tests_dir = Path::new(repo_path).join("tests");
    let test_path = tests_dir.join(&test_file_name);
    if test_path.exists() {
        return Ok(true);
    }
    
    // Also check for mod.rs files with corresponding tests
    if file_name == "mod.rs" {
        if let Some(parent_name) = parent_dir.file_name().and_then(|name| name.to_str()) {
            let test_file_name = format!("{}_test.rs", parent_name);
            let test_path = parent_dir.join(&test_file_name);
            if test_path.exists() {
                return Ok(true);
            }
        }
    }
    
    Ok(false)
}

/// Analyze a repository for missing documentation
pub fn find_missing_docs(_path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    // TODO: Implement documentation detection
    Ok(vec![])
}