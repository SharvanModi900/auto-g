//! Template-based code generator
//! Generates code and tests using handlebars templates

use crate::generation::templates::TemplateEngine;
use std::collections::HashMap;
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Code generation configuration
#[derive(Debug)]
pub struct CodeGenerationConfig {
    pub template_dir: String,
    pub output_dir: String,
    pub project_type: String,
}

/// Template-based code generator
pub struct CodeGenerator {
    template_engine: TemplateEngine,
    config: CodeGenerationConfig,
}

impl CodeGenerator {
    /// Create a new code generator
    pub fn new(config: CodeGenerationConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let template_engine = TemplateEngine::new()?;
        Ok(Self { template_engine, config })
    }
    
    /// Generate a module with tests
    pub fn generate_module_with_tests(
        &self,
        module_name: &str,
        functions: &[FunctionTemplateData],
        structs: &[StructTemplateData],
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut output = String::new();
        
        // Generate the module code
        output.push_str(&format!("//! Module: {}\n\n", module_name));
        
        // Generate structs
        for struct_data in structs {
            output.push_str(&self.generate_struct(struct_data)?);
            output.push('\n');
        }
        
        // Generate functions
        for func_data in functions {
            output.push_str(&self.generate_function(func_data)?);
            output.push('\n');
        }
        
        // Generate tests
        output.push_str("\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n");
        
        // Generate function tests
        for func_data in functions {
            output.push_str(&self.generate_function_test(func_data)?);
            output.push('\n');
        }
        
        // Generate struct tests
        for struct_data in structs {
            output.push_str(&self.generate_struct_test(struct_data)?);
            output.push('\n');
        }
        
        output.push_str("}\n");
        
        Ok(output)
    }
    
    /// Generate a struct definition
    fn generate_struct(&self, data: &StructTemplateData) -> Result<String, Box<dyn std::error::Error>> {
        let mut template_data = HashMap::new();
        template_data.insert("name", Value::String(data.name.clone()));
        template_data.insert("description", Value::String(data.description.clone()));
        
        let fields: Vec<Value> = data.fields.iter().map(|f| {
            serde_json::json!({
                "name": f.name,
                "type_name": f.type_name
            })
        }).collect();
        template_data.insert("fields", Value::Array(fields));
        
        self.template_engine.generate("struct_definition", &template_data)
    }
    
    /// Generate a function definition
    fn generate_function(&self, data: &FunctionTemplateData) -> Result<String, Box<dyn std::error::Error>> {
        let mut template_data = HashMap::new();
        template_data.insert("name", Value::String(data.name.clone()));
        template_data.insert("return_type", Value::String(data.return_type.clone()));
        template_data.insert("description", Value::String(data.description.clone()));
        
        let parameters: Vec<Value> = data.parameters.iter().map(|p| {
            serde_json::json!({
                "name": p.name,
                "type_name": p.type_name
            })
        }).collect();
        template_data.insert("parameters", Value::Array(parameters));
        
        self.template_engine.generate("function_definition", &template_data)
    }
    
    /// Generate a function test
    fn generate_function_test(&self, data: &FunctionTemplateData) -> Result<String, Box<dyn std::error::Error>> {
        let mut template_data = HashMap::new();
        template_data.insert("function_name", Value::String(data.name.clone()));
        
        let parameters: Vec<Value> = data.parameters.iter().map(|p| {
            serde_json::json!({
                "name": p.name,
                "type_name": p.type_name,
                "default_value": self.get_default_value(&p.type_name)
            })
        }).collect();
        template_data.insert("parameters", Value::Array(parameters));
        
        self.template_engine.generate("function_test", &template_data)
    }
    
    /// Generate a struct test
    fn generate_struct_test(&self, data: &StructTemplateData) -> Result<String, Box<dyn std::error::Error>> {
        let mut template_data = HashMap::new();
        template_data.insert("struct_name", Value::String(data.name.clone()));
        
        let fields: Vec<Value> = data.fields.iter().map(|f| {
            serde_json::json!({
                "name": f.name,
                "type_name": f.type_name,
                "default_value": self.get_default_value(&f.type_name)
            })
        }).collect();
        template_data.insert("fields", Value::Array(fields));
        
        self.template_engine.generate("struct_test", &template_data)
    }
    
    /// Get default value for a type
    fn get_default_value(&self, type_name: &str) -> String {
        match type_name {
            "String" | "&str" => "\"default\".to_string()".to_string(),
            "i32" | "i64" | "u32" | "u64" => "0".to_string(),
            "f32" | "f64" => "0.0".to_string(),
            "bool" => "false".to_string(),
            "Vec<_>" => "vec![]".to_string(),
            _ => format!("{}::default()", type_name),
        }
    }
    
    /// Save generated code to a file
    pub fn save_generated_code(&self, code: &str, file_name: &str) -> Result<(), Box<dyn std::error::Error>> {
        let output_path = Path::new(&self.config.output_dir).join(file_name);
        fs::write(&output_path, code)?;
        println!("Generated code saved to: {}", output_path.display());
        Ok(())
    }
}

/// Data structure for function templates
#[derive(Debug)]
pub struct FunctionTemplateData {
    pub name: String,
    pub parameters: Vec<ParameterTemplateData>,
    pub return_type: String,
    pub description: String,
}

/// Data structure for parameter templates
#[derive(Debug)]
pub struct ParameterTemplateData {
    pub name: String,
    pub type_name: String,
}

/// Data structure for struct templates
#[derive(Debug)]
pub struct StructTemplateData {
    pub name: String,
    pub fields: Vec<FieldTemplateData>,
    pub description: String,
}

/// Data structure for field templates
#[derive(Debug)]
pub struct FieldTemplateData {
    pub name: String,
    pub type_name: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_code_generator_creation() {
        let config = CodeGenerationConfig {
            template_dir: "templates".to_string(),
            output_dir: "generated".to_string(),
            project_type: "rust".to_string(),
        };
        
        let generator = CodeGenerator::new(config);
        assert!(generator.is_ok());
    }
    
    #[test]
    fn test_default_value_generation() {
        let config = CodeGenerationConfig {
            template_dir: "templates".to_string(),
            output_dir: "generated".to_string(),
            project_type: "rust".to_string(),
        };
        
        let generator = CodeGenerator::new(config).unwrap();
        
        assert_eq!(generator.get_default_value("String"), "\"default\".to_string()");
        assert_eq!(generator.get_default_value("i32"), "0");
        assert_eq!(generator.get_default_value("bool"), "false");
        assert_eq!(generator.get_default_value("Vec<_>"), "vec![]");
    }
}