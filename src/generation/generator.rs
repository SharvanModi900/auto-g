/// Code and test generation module
/// Generates test code using templates
use crate::generation::templates::TemplateEngine;
use serde_json::Value;
use std::collections::HashMap;

/// Generate test code for a specific module
pub fn generate_tests(module_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    // Create template engine
    let engine = TemplateEngine::new()?;

    // For now, we'll generate a simple function test as an example
    // In a real implementation, this would analyze the actual module
    let mut data = HashMap::new();
    data.insert(
        "function_name",
        Value::String("example_function".to_string()),
    );
    data.insert(
        "parameters",
        Value::Array(vec![
            serde_json::json!({"name": "param1"}),
            serde_json::json!({"name": "param2"}),
        ]),
    );
    data.insert("return_type", Value::String("i32".to_string()));

    // Generate test code using template
    let test_code = engine.generate("function_test", &data)?;

    Ok(test_code)
}

/// Generate documentation for a specific module
pub fn generate_docs(module_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    // TODO: Implement documentation generation
    unimplemented!("Documentation generation not yet implemented")
}

/// Generate project documentation
pub fn generate_project_docs(project_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = std::process::Command::new("cargo")
        .args(&["doc", "--no-deps"])
        .current_dir(std::path::Path::new(project_path))
        .output()?;

    if output.status.success() {
        Ok("✅ Documentation generated successfully".to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!("❌ Documentation generation failed: {}", stderr).into())
    }
}

/// Analyze code for documentation coverage
pub fn analyze_docs_coverage(project_path: &str) -> Result<f64, Box<dyn std::error::Error>> {
    use walkdir::WalkDir;
    
    let mut total_items = 0;
    let mut documented_items = 0;
    
    for entry in WalkDir::new(project_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path().extension().map_or(false, |ext| ext == "rs")
                && !e.path().to_string_lossy().contains("target")
                && !e.path().to_string_lossy().contains(".git")
        })
    {
        let path = entry.path();
        if let Ok(content) = std::fs::read_to_string(path) {
            // Count total items (functions, structs, enums, etc.)
            total_items += content.matches("pub fn").count();
            total_items += content.matches("pub struct").count();
            total_items += content.matches("pub enum").count();
            total_items += content.matches("pub trait").count();
            
            // Count documented items
            documented_items += content.matches("///").count() / 2; // Approximate
        }
    }
    
    if total_items > 0 {
        Ok((documented_items as f64 / total_items as f64) * 100.0)
    } else {
        Ok(100.0) // No items to document
    }
}

/// Better approach: Generate targeted tests for specific functions
/// This function generates tests for a specific function in a file
pub fn generate_targeted_tests(
    file_content: &str,
    function_name: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    // Create template engine
    let engine = TemplateEngine::new()?;

    // Parse the function from the file content
    let function_info = parse_function_info(file_content, function_name)?;

    // Clone the necessary data to avoid borrowing issues
    let function_name_clone = function_info.name.clone();
    let return_type_clone = function_info.return_type.clone();

    // Generate test using template
    let mut data = HashMap::new();
    data.insert("function_name", Value::String(function_name_clone));

    let params: Vec<Value> = function_info
        .parameters
        .iter()
        .map(|p| {
            serde_json::json!({
                "name": p.name,
                "type_name": p.type_name
            })
        })
        .collect();
    data.insert("parameters", Value::Array(params));

    if let Some(return_type) = return_type_clone {
        data.insert("return_type", Value::String(return_type));
    }

    // Add intelligent setup and assertion code based on function analysis
    let setup_code = generate_intelligent_setup_code(&function_info);
    let assertion_code = generate_intelligent_assertion_code(&function_info);

    data.insert("setup_code", Value::String(setup_code));
    data.insert("assertion_code", Value::String(assertion_code));

    // Generate test code using template
    let test_code = engine.generate("function_test", &data)?;

    Ok(test_code)
}

/// Generate intelligent setup code based on function parameters
fn generate_intelligent_setup_code(function_info: &FunctionInfo) -> String {
    let mut setup_code = String::new();

    for param in &function_info.parameters {
        let param_setup = match param.type_name.as_str() {
            "String" | "&str" => format!(
                "        let {} = \"test_{}\".to_string();",
                param.name, param.name
            ),
            "i32" | "u32" | "usize" | "isize" => format!("        let {} = 42;", param.name),
            "i64" | "u64" => format!("        let {} = 42i64;", param.name),
            "f32" | "f64" => format!("        let {} = 3.14;", param.name),
            "bool" => format!("        let {} = true;", param.name),
            "char" => format!("        let {} = 'a';", param.name),
            _ => {
                if param.type_name.contains("Vec") {
                    format!(
                        "        let {} = vec![]; // TODO: Add test data",
                        param.name
                    )
                } else if param.type_name.contains("HashMap") {
                    format!(
                        "        let mut {} = std::collections::HashMap::new();",
                        param.name
                    )
                } else if param.type_name.contains("HashSet") {
                    format!(
                        "        let mut {} = std::collections::HashSet::new();",
                        param.name
                    )
                } else if param.type_name.contains("Result") {
                    format!(
                        "        let {} = Ok(()); // TODO: Customize based on your error type",
                        param.name
                    )
                } else if param.type_name.contains("Option") {
                    format!(
                        "        let {} = Some(()); // TODO: Customize based on your type",
                        param.name
                    )
                } else {
                    format!(
                        "        let {} = todo!(\"Create a {} instance\");",
                        param.name, param.type_name
                    )
                }
            }
        };
        setup_code.push_str(&param_setup);
        setup_code.push('\n');
    }

    if setup_code.is_empty() {
        setup_code.push_str("        // No setup required");
    }

    setup_code
}

/// Generate intelligent assertion code based on return type
fn generate_intelligent_assertion_code(function_info: &FunctionInfo) -> String {
    let mut assertion_code = String::new();

    if let Some(ref return_type) = function_info.return_type {
        assertion_code.push_str("        // Verification: Check that the result is as expected\n");

        if return_type.contains("Result") {
            assertion_code.push_str("        assert!(result.is_ok());\n");
            assertion_code.push_str("        // let unwrapped = result.unwrap();\n");
            assertion_code.push_str("        // Add specific assertions for the success value\n");
        } else if return_type.contains("Option") {
            assertion_code.push_str("        assert!(result.is_some());\n");
            assertion_code.push_str("        // let unwrapped = result.unwrap();\n");
            assertion_code.push_str("        // Add specific assertions for the contained value\n");
        } else {
            match return_type.as_str() {
                "String" | "&str" => {
                    assertion_code.push_str("        assert!(!result.is_empty());\n");
                }
                "bool" => {
                    assertion_code.push_str("        assert_eq!(result, true); // or false based on expected behavior\n");
                }
                "i32" | "u32" | "usize" | "isize" => {
                    assertion_code.push_str(
                        "        assert_eq!(result, 42); // Replace with expected value\n",
                    );
                }
                "i64" | "u64" => {
                    assertion_code.push_str(
                        "        assert_eq!(result, 42i64); // Replace with expected value\n",
                    );
                }
                "f32" | "f64" => {
                    assertion_code.push_str(
                        "        assert_eq!(result, 3.14); // Replace with expected value\n",
                    );
                }
                _ => {
                    if return_type.contains("Vec") {
                        assertion_code.push_str("        assert!(!result.is_empty());\n");
                    } else {
                        assertion_code
                            .push_str("        // Add assertions based on expected behavior\n");
                    }
                }
            }
        }
    } else {
        assertion_code
            .push_str("        // For functions without return values, verify side effects\n");
        assertion_code.push_str(
            "        // This might involve checking modified state or external effects\n",
        );
    }

    assertion_code
}

/// Information about a function
pub struct FunctionInfo {
    pub name: String,
    pub parameters: Vec<ParameterInfo>,
    pub return_type: Option<String>,
}

/// Information about a parameter
pub struct ParameterInfo {
    pub name: String,
    pub type_name: String,
}

/// Parse function information from file content
pub fn parse_function_info(
    file_content: &str,
    function_name: &str,
) -> Result<FunctionInfo, Box<dyn std::error::Error>> {
    // Simple regex to find function definition
    let pattern = format!(
        r"pub fn {}\s*\(([^)]*)\)(?:\s*->\s*([^{{\n]+))?",
        regex::escape(function_name)
    );
    let re = regex::Regex::new(&pattern)?;

    if let Some(cap) = re.captures(file_content) {
        let params_str = cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let return_type = cap.get(2).map(|m| m.as_str().trim().to_string());

        let parameters = parse_parameters(params_str);

        Ok(FunctionInfo {
            name: function_name.to_string(),
            parameters,
            return_type,
        })
    } else {
        Err("Function not found in file content".into())
    }
}

/// Parse function parameters from parameter string
fn parse_parameters(params_str: &str) -> Vec<ParameterInfo> {
    let mut parameters = Vec::new();

    if !params_str.trim().is_empty() {
        for param in params_str.split(',') {
            let parts: Vec<&str> = param.trim().split(':').collect();
            if parts.len() == 2 {
                let name = parts[0].trim().to_string();
                let type_name = parts[1].trim().to_string();
                parameters.push(ParameterInfo { name, type_name });
            }
        }
    }

    parameters
}

/// Determine if we should generate a test for a function
pub fn should_generate_test_for_function(name: &str) -> bool {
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

    !skip_list.contains(&name)
}

/// Generate tests for multiple functions in a file
pub fn generate_tests_for_file(file_content: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut all_tests = String::new();

    // Find all public function definitions
    let re = regex::Regex::new(r"pub fn (\w+)\s*\(([^)]*)\)(?:\s*->\s*([^{\n]+))?")?;

    for cap in re.captures_iter(file_content) {
        let func_name = &cap[1];

        // Skip common utility functions that might not need tests
        if should_generate_test_for_function(func_name) {
            match generate_targeted_tests(file_content, func_name) {
                Ok(test_code) => {
                    all_tests.push_str(&test_code);
                    all_tests.push('\n');
                }
                Err(e) => {
                    eprintln!(
                        "Warning: Failed to generate test for function {}: {}",
                        func_name, e
                    );
                }
            }
        }
    }

    Ok(all_tests)
}
