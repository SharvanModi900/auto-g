//! Test for the template-based code generator

use autoPR::generation::code_generator::{CodeGenerator, CodeGenerationConfig, FunctionTemplateData, ParameterTemplateData, StructTemplateData, FieldTemplateData};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing template-based code generation functionality");
    
    // Create a code generator
    let config = CodeGenerationConfig {
        template_dir: "templates".to_string(),
        output_dir: "generated".to_string(),
        project_type: "rust".to_string(),
    };
    
    let generator = CodeGenerator::new(config)?;
    
    // Define some sample data
    let functions = vec![
        FunctionTemplateData {
            name: "add".to_string(),
            parameters: vec![
                ParameterTemplateData {
                    name: "a".to_string(),
                    type_name: "i32".to_string(),
                },
                ParameterTemplateData {
                    name: "b".to_string(),
                    type_name: "i32".to_string(),
                },
            ],
            return_type: "i32".to_string(),
            description: "Adds two integers together".to_string(),
        },
        FunctionTemplateData {
            name: "greet".to_string(),
            parameters: vec![
                ParameterTemplateData {
                    name: "name".to_string(),
                    type_name: "String".to_string(),
                },
            ],
            return_type: "String".to_string(),
            description: "Greets a person by name".to_string(),
        },
    ];
    
    let structs = vec![
        StructTemplateData {
            name: "Person".to_string(),
            fields: vec![
                FieldTemplateData {
                    name: "name".to_string(),
                    type_name: "String".to_string(),
                },
                FieldTemplateData {
                    name: "age".to_string(),
                    type_name: "u32".to_string(),
                },
            ],
            description: "Represents a person with a name and age".to_string(),
        },
    ];
    
    // Generate code
    let generated_code = generator.generate_module_with_tests("math_utils", &functions, &structs)?;
    println!("Generated code:");
    println!("{}", generated_code);
    
    // Try to save the generated code
    // Note: This will fail if the 'generated' directory doesn't exist
    // In a real application, we would create the directory first
    match generator.save_generated_code(&generated_code, "math_utils.rs") {
        Ok(_) => println!("Code saved successfully"),
        Err(e) => println!("Failed to save code: {}", e),
    }
    
    Ok(())
}