//! Advanced code generator that analyzes Rust code and generates tests using templates

use crate::generation::templates::TemplateEngine;
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;

/// Represents a function in Rust code
#[derive(Debug)]
pub struct FunctionInfo {
    pub name: String,
    pub parameters: Vec<ParameterInfo>,
    pub return_type: Option<String>,
}

/// Represents a parameter of a function
#[derive(Debug)]
pub struct ParameterInfo {
    pub name: String,
    pub type_name: String,
}

/// Represents a struct in Rust code
#[derive(Debug)]
pub struct StructInfo {
    pub name: String,
    pub fields: Vec<FieldInfo>,
}

/// Represents a field of a struct
#[derive(Debug)]
pub struct FieldInfo {
    pub name: String,
    pub type_name: String,
}

/// Advanced generator that analyzes code and generates tests
pub struct AdvancedGenerator {
    template_engine: TemplateEngine,
}

impl AdvancedGenerator {
    /// Create a new advanced generator
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let template_engine = TemplateEngine::new()?;
        Ok(Self { template_engine })
    }

    /// Analyze a Rust file and extract function information
    pub fn analyze_functions(
        &self,
        file_path: &str,
    ) -> Result<Vec<FunctionInfo>, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(file_path)?;
        let mut functions = Vec::new();

        // Simple regex to find function definitions
        // Note: This is a simplified approach. A real implementation would use syn crate for proper parsing
        let fn_regex = Regex::new(r"pub fn (\w+)\(([^)]*)\)(?:\s*->\s*([^{\n]+))?")?;

        for cap in fn_regex.captures_iter(&content) {
            let name = cap[1].to_string();
            let params_str = &cap[2];
            let return_type = if let Some(rt) = cap.get(3) {
                Some(rt.as_str().trim().to_string())
            } else {
                None
            };

            let parameters = self.parse_parameters(params_str);

            functions.push(FunctionInfo {
                name,
                parameters,
                return_type,
            });
        }

        Ok(functions)
    }

    /// Parse function parameters from parameter string
    fn parse_parameters(&self, params_str: &str) -> Vec<ParameterInfo> {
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

    /// Analyze a Rust file and extract struct information
    pub fn analyze_structs(
        &self,
        file_path: &str,
    ) -> Result<Vec<StructInfo>, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(file_path)?;
        let mut structs = Vec::new();

        // Simple regex to find struct definitions
        let struct_regex = Regex::new(r"#\[derive\([^)]*\)\]\s*pub struct (\w+)\s*\{([^}]*)\}")?;

        for cap in struct_regex.captures_iter(&content) {
            let name = cap[1].to_string();
            let fields_str = &cap[2];

            let fields = self.parse_fields(fields_str);

            structs.push(StructInfo { name, fields });
        }

        Ok(structs)
    }

    /// Parse struct fields from fields string
    fn parse_fields(&self, fields_str: &str) -> Vec<FieldInfo> {
        let mut fields = Vec::new();

        for line in fields_str.lines() {
            let line = line.trim();
            if !line.is_empty() && !line.starts_with("//") {
                // Remove "pub" from the beginning if present
                let line = if line.starts_with("pub ") {
                    &line[4..]
                } else {
                    line
                };

                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() == 2 {
                    let name = parts[0].trim().to_string();
                    let type_name = parts[1].trim().trim_end_matches(',').to_string();
                    fields.push(FieldInfo { name, type_name });
                }
            }
        }

        fields
    }

    /// Generate tests for functions in a file
    pub fn generate_function_tests(
        &self,
        file_path: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let functions = self.analyze_functions(file_path)?;
        let mut all_tests = String::new();

        for function in functions {
            let mut data = HashMap::new();
            data.insert("function_name", Value::String(function.name.clone()));

            let params: Vec<Value> = function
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

            if let Some(return_type) = &function.return_type {
                data.insert("return_type", Value::String(return_type.clone()));
            }

            let test_code = self.template_engine.generate("function_test", &data)?;
            all_tests.push_str(&test_code);
            all_tests.push('\n');
        }

        Ok(all_tests)
    }

    /// Generate tests for structs in a file
    pub fn generate_struct_tests(
        &self,
        file_path: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let structs = self.analyze_structs(file_path)?;
        let mut all_tests = String::new();

        for struct_info in structs {
            let mut data = HashMap::new();
            data.insert("struct_name", Value::String(struct_info.name.clone()));

            let fields: Vec<Value> = struct_info
                .fields
                .iter()
                .map(|f| {
                    serde_json::json!({
                        "name": f.name,
                        "type_name": f.type_name,
                        "default_value": Self::get_default_value(&f.type_name)
                    })
                })
                .collect();
            data.insert("fields", Value::Array(fields));

            let test_code = self.template_engine.generate("struct_test", &data)?;
            all_tests.push_str(&test_code);
            all_tests.push('\n');
        }

        Ok(all_tests)
    }

    /// Get a default value for a type
    fn get_default_value(type_name: &str) -> String {
        match type_name {
            "i32" | "i64" | "u32" | "u64" => "0".to_string(),
            "f32" | "f64" => "0.0".to_string(),
            "bool" => "false".to_string(),
            "String" => "\"\".to_string()".to_string(),
            _ => format!("{}::default()", type_name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_advanced_generator_creation() {
        let generator = AdvancedGenerator::new();
        assert!(generator.is_ok());
    }

    #[test]
    fn test_function_analysis() {
        let generator = AdvancedGenerator::new().unwrap();
        let functions = generator
            .analyze_functions("src/generation/example.rs")
            .unwrap();

        // Should find at least the add and multiply functions
        assert!(!functions.is_empty());

        let add_function = functions.iter().find(|f| f.name == "add").unwrap();
        assert_eq!(add_function.parameters.len(), 2);
        assert_eq!(add_function.return_type.as_ref().unwrap(), "i32");
    }

    #[test]
    fn test_struct_analysis() {
        let generator = AdvancedGenerator::new().unwrap();
        let structs = generator
            .analyze_structs("src/generation/example.rs")
            .unwrap();

        // Should find the Point struct
        assert!(!structs.is_empty());

        let point_struct = structs.iter().find(|s| s.name == "Point").unwrap();
        assert_eq!(point_struct.fields.len(), 2);
        assert_eq!(point_struct.fields[0].name, "x");
        assert_eq!(point_struct.fields[0].type_name, "f64");
    }

    #[test]
    fn test_function_test_generation() {
        let generator = AdvancedGenerator::new().unwrap();
        let tests = generator
            .generate_function_tests("src/generation/example.rs")
            .unwrap();

        // Should generate some test code
        assert!(!tests.is_empty());
        assert!(tests.contains("fn test_add()"));
        assert!(tests.contains("fn test_multiply()"));
    }
}
