//! Check definition and template types
//!
//! This module defines the core types for defining linting checks:
//! - CheckFn: The function type that executes a check
//! - Template: A parameterizable check definition
//! - ParameterDesc: Description of a template parameter

use crate::context::{LintContext, Object};
use crate::diagnostic::Diagnostic;
use serde_json::Value;
use std::any::Any;

/// Function type for a check
///
/// A check function takes a lint context and an object, and returns
/// a vector of diagnostics (potentially empty if no issues found).
///
/// The function receives:
/// - `&dyn LintContext`: Access to all objects in the current context
///   (useful for cross-object checks like "dangling service")
/// - `&Object`: The specific object being checked
///
/// Returns:
/// - `Vec<Diagnostic>`: Any issues found (empty vec = no issues)
pub type CheckFn = Box<dyn Fn(&dyn LintContext, &Object) -> Vec<Diagnostic> + Send + Sync>;

/// Parameter type for template parameters
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamType {
    /// String parameter
    String,
    /// Integer parameter
    Integer,
    /// Boolean parameter
    Boolean,
    /// Array of strings
    StringArray,
    /// Object/map parameter
    Object,
}

impl ParamType {
    /// Parse ParamType from a string
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "string" => Some(ParamType::String),
            "integer" => Some(ParamType::Integer),
            "boolean" => Some(ParamType::Boolean),
            "array" => Some(ParamType::StringArray),
            "object" => Some(ParamType::Object),
            _ => None,
        }
    }

    /// Convert ParamType to string
    pub fn as_str(&self) -> &'static str {
        match self {
            ParamType::String => "string",
            ParamType::Integer => "integer",
            ParamType::Boolean => "boolean",
            ParamType::StringArray => "array",
            ParamType::Object => "object",
        }
    }
}

/// Description of a template parameter
///
/// This describes a parameter that can be provided when instantiating
/// a template into a concrete check.
#[derive(Debug, Clone)]
pub struct ParameterDesc {
    /// Parameter name (e.g., "blockList", "maxReplicas")
    pub name: String,

    /// Parameter type
    pub param_type: ParamType,

    /// Human-readable description
    pub description: String,

    /// Whether this parameter is required
    pub required: bool,

    /// Example values for documentation
    pub examples: Vec<String>,

    /// Default value (if not required)
    pub default: Option<Value>,
}

impl ParameterDesc {
    /// Create a new required parameter
    pub fn required(
        name: impl Into<String>,
        param_type: ParamType,
        description: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            param_type,
            description: description.into(),
            required: true,
            examples: Vec::new(),
            default: None,
        }
    }

    /// Create a new optional parameter with a default
    pub fn optional(
        name: impl Into<String>,
        param_type: ParamType,
        description: impl Into<String>,
        default: Value,
    ) -> Self {
        Self {
            name: name.into(),
            param_type,
            description: description.into(),
            required: false,
            examples: Vec::new(),
            default: Some(default),
        }
    }

    /// Add an example value
    pub fn with_example(mut self, example: impl Into<String>) -> Self {
        self.examples.push(example.into());
        self
    }
}

/// A parameterizable check template
///
/// Templates define a class of checks that can be instantiated with
/// different parameters. For example, the "required-label" template
/// can be instantiated multiple times with different label names.
///
/// The template defines:
/// - Which parameters it accepts
/// - Which object kinds it applies to
/// - How to parse and validate parameters
/// - How to instantiate a CheckFn from parameters
pub struct Template {
    /// Human-readable name (e.g., "Required Label")
    pub human_name: String,

    /// Unique key for this template (e.g., "required-label")
    pub key: String,

    /// Description of what this template checks
    pub description: String,

    /// Object kinds this template can check
    ///
    /// These are matcher names from the object_kinds registry
    /// (e.g., "DeploymentLike", "Pod", "Service")
    pub supported_object_kinds: Vec<String>,

    /// Parameters this template accepts
    pub parameters: Vec<ParameterDesc>,

    /// Parse and validate parameters from JSON
    ///
    /// This function should:
    /// 1. Parse the JSON value into a strongly-typed parameter struct
    /// 2. Validate the parameters
    /// 3. Return the parsed parameters as a Box<dyn Any>
    ///
    /// The returned Any will be passed to `instantiate`.
    pub parse_and_validate: fn(Value) -> anyhow::Result<Box<dyn Any>>,

    /// Instantiate a check function from parsed parameters
    ///
    /// Takes the Box<dyn Any> returned by `parse_and_validate` and
    /// returns a CheckFn that implements the actual checking logic.
    pub instantiate: fn(Box<dyn Any>) -> anyhow::Result<CheckFn>,
}

impl Template {
    /// Create a new template
    pub fn new(
        key: impl Into<String>,
        human_name: impl Into<String>,
        description: impl Into<String>,
    ) -> TemplateBuilder {
        TemplateBuilder {
            key: key.into(),
            human_name: human_name.into(),
            description: description.into(),
            supported_object_kinds: Vec::new(),
            parameters: Vec::new(),
        }
    }
}

/// Builder for constructing Template instances
pub struct TemplateBuilder {
    key: String,
    human_name: String,
    description: String,
    supported_object_kinds: Vec<String>,
    parameters: Vec<ParameterDesc>,
}

impl TemplateBuilder {
    /// Add a supported object kind
    pub fn supports(mut self, kind: impl Into<String>) -> Self {
        self.supported_object_kinds.push(kind.into());
        self
    }

    /// Add a parameter
    pub fn parameter(mut self, param: ParameterDesc) -> Self {
        self.parameters.push(param);
        self
    }

    /// Build the template with parse and instantiate functions
    pub fn build(
        self,
        parse_and_validate: fn(Value) -> anyhow::Result<Box<dyn Any>>,
        instantiate: fn(Box<dyn Any>) -> anyhow::Result<CheckFn>,
    ) -> Template {
        Template {
            human_name: self.human_name,
            key: self.key,
            description: self.description,
            supported_object_kinds: self.supported_object_kinds,
            parameters: self.parameters,
            parse_and_validate,
            instantiate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_param_type_conversion() {
        assert_eq!(ParamType::from_str("string"), Some(ParamType::String));
        assert_eq!(ParamType::from_str("integer"), Some(ParamType::Integer));
        assert_eq!(ParamType::from_str("boolean"), Some(ParamType::Boolean));
        assert_eq!(ParamType::from_str("array"), Some(ParamType::StringArray));
        assert_eq!(ParamType::from_str("object"), Some(ParamType::Object));
        assert_eq!(ParamType::from_str("unknown"), None);

        assert_eq!(ParamType::String.as_str(), "string");
        assert_eq!(ParamType::Integer.as_str(), "integer");
    }

    #[test]
    fn test_parameter_desc() {
        let param = ParameterDesc::required("blockList", ParamType::StringArray, "List of blocked values")
            .with_example(r#"["latest", "master"]"#);

        assert_eq!(param.name, "blockList");
        assert_eq!(param.param_type, ParamType::StringArray);
        assert!(param.required);
        assert_eq!(param.examples.len(), 1);
    }

    #[test]
    fn test_template_builder() {
        fn dummy_parse(_: Value) -> anyhow::Result<Box<dyn Any>> {
            Ok(Box::new(()))
        }

        fn dummy_instantiate(_: Box<dyn Any>) -> anyhow::Result<CheckFn> {
            Ok(Box::new(|_ctx, _obj| Vec::new()))
        }

        let template = Template::new("test-template", "Test Template", "A test template")
            .supports("DeploymentLike")
            .supports("Pod")
            .parameter(ParameterDesc::required(
                "testParam",
                ParamType::String,
                "A test parameter",
            ))
            .build(dummy_parse, dummy_instantiate);

        assert_eq!(template.key, "test-template");
        assert_eq!(template.human_name, "Test Template");
        assert_eq!(template.supported_object_kinds.len(), 2);
        assert_eq!(template.parameters.len(), 1);
    }
}
