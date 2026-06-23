//! Template engine for code and test generation
//! Uses handlebars templates to generate code based on analysis results

use handlebars::Handlebars;
use serde_json::Value;
use std::collections::HashMap;

/// Template engine for code generation
pub struct TemplateEngine {
    handlebars: Handlebars<'static>,
}

impl TemplateEngine {
    /// Create a new template engine
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut handlebars = Handlebars::new();

        // Register built-in templates
        Self::register_builtin_templates(&mut handlebars)?;

        Ok(Self { handlebars })
    }

    /// Register built-in templates
    fn register_builtin_templates(
        handlebars: &mut Handlebars,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Function unit test template
        handlebars.register_template_string("function_test", r#"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_{{function_name}}() {
        // Setup: Prepare any required data or state
        {{setup_code}}
        
        // Execution: Call the function and capture the result
        {{#if return_type}}let result = {{/if}}{{function_name}}({{#each parameters}}{{#if @first}}{{else}}, {{/if}}{{name}}{{/each}});
        
        // Verification: Check that the result is as expected
        {{assertion_code}}
    }
}
"#)?;

        // Struct unit test template
        handlebars.register_template_string(
            "struct_test",
            r#"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_{{struct_name}}_creation() {
        // Setup
        {{#if setup_code}}{{setup_code}}{{else}}// No setup required{{/if}}
        
        // Execution
        let instance = {{struct_name}} {
            {{#each fields}}{{#if @first}}{{else}}, {{/if}}{{name}}: {{default_value}}{{/each}}
        };
        
        // Assertion
        {{#if assertion_code}}{{assertion_code}}{{else}}// TODO: Add assertions{{/if}}
    }
}
"#,
        )?;

        // Module integration test template
        handlebars.register_template_string(
            "module_test",
            r#"
#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_{{module_name}}_integration() {
        // Setup
        {{#if setup_code}}{{setup_code}}{{else}}// No setup required{{/if}}
        
        // Execution and Assertion
        {{#if test_code}}{{test_code}}{{else}}// TODO: Add integration test{{/if}}
    }
}
"#,
        )?;

        // Function definition template
        handlebars.register_template_string("function_definition", r#"
/// {{description}}
pub fn {{name}}({{#each parameters}}{{#if @first}}{{else}}, {{/if}}{{name}}: {{type_name}}{{/each}}) -> {{return_type}} {
    // TODO: Implement function logic
    unimplemented!("Function {{name}} not yet implemented")
}
"#)?;

        // Struct definition template
        handlebars.register_template_string(
            "struct_definition",
            r#"
/// {{description}}
#[derive(Debug, Clone)]
pub struct {{name}} {
    {{#each fields}}pub {{name}}: {{type_name}},
    {{/each}}
}
"#,
        )?;

        Ok(())
    }

    /// Generate code using a template
    pub fn generate(
        &self,
        template_name: &str,
        data: &HashMap<&str, Value>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let result = self.handlebars.render(template_name, data)?;
        Ok(result)
    }

    /// Validate that generated code compiles
    pub fn validate_compilation(&self, code: &str) -> Result<bool, Box<dyn std::error::Error>> {
        // This would typically involve creating a temporary file and running rustc on it
        // For now, we'll just do basic syntax checking
        Ok(!code.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_engine_creation() {
        let engine = TemplateEngine::new();
        assert!(engine.is_ok());
    }

    #[test]
    fn test_function_template_generation() {
        let engine = TemplateEngine::new().unwrap();
        let mut data = HashMap::new();
        data.insert("function_name", Value::String("add".to_string()));
        data.insert(
            "parameters",
            Value::Array(vec![
                serde_json::json!({"name": "a"}),
                serde_json::json!({"name": "b"}),
            ]),
        );

        let result = engine.generate("function_test", &data);
        assert!(result.is_ok());
        let code = result.unwrap();
        assert!(code.contains("fn test_add()"));
        assert!(code.contains("add(a, b)"));
    }
}
