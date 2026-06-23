//! Test program to demonstrate the template-based test generation functionality

use autoPR::generation::advanced_generator::AdvancedGenerator;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing template-based test generation functionality");
    
    // Create an advanced generator
    let generator = AdvancedGenerator::new()?;
    
    // Analyze the example module
    println!("\nAnalyzing functions in example.rs...");
    let functions = generator.analyze_functions("src/generation/example.rs")?;
    for function in &functions {
        println!("  Found function: {} -> {:?}", function.name, function.return_type);
        for param in &function.parameters {
            println!("    Parameter: {} : {}", param.name, param.type_name);
        }
    }
    
    // Analyze structs in the example module
    println!("\nAnalyzing structs in example.rs...");
    let structs = generator.analyze_structs("src/generation/example.rs")?;
    for struct_info in &structs {
        println!("  Found struct: {}", struct_info.name);
        for field in &struct_info.fields {
            println!("    Field: {} : {}", field.name, field.type_name);
        }
    }
    
    // Generate function tests
    println!("\nGenerating function tests...");
    let function_tests = generator.generate_function_tests("src/generation/example.rs")?;
    println!("Generated function tests:");
    println!("{}", function_tests);
    
    // Generate struct tests
    println!("\nGenerating struct tests...");
    let struct_tests = generator.generate_struct_tests("src/generation/example.rs")?;
    println!("Generated struct tests:");
    println!("{}", struct_tests);
    
    Ok(())
}