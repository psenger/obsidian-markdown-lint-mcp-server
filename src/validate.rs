use jsonschema::error::ValidationErrorKind;
use serde::Serialize;
use serde_json::Value;

use crate::front_matter::FrontMatter;

#[derive(Debug, Serialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<ValidationIssue>,
}

#[derive(Debug, Serialize)]
pub struct ValidationIssue {
    pub path: String,
    pub message: String,
}

pub fn validate_front_matter(content: &str, schema: &Value) -> Result<ValidationResult, String> {
    let data = Value::Object(FrontMatter::split(content).data()?);
    let validator = match jsonschema::draft7::options()
        .should_validate_formats(true)
        .offline()
        .build(schema)
    {
        Ok(validator) => validator,
        Err(error) => {
            return Ok(ValidationResult {
                valid: false,
                errors: vec![ValidationIssue {
                    path: String::new(),
                    message: format!("Invalid schema: {error}"),
                }],
            });
        }
    };

    let errors: Vec<_> = validator
        .iter_errors(&data)
        .map(|error| {
            let path = error.instance_path().to_string();
            let message = match error.kind() {
                ValidationErrorKind::Required { property } => {
                    format!(
                        "must have required property '{}'",
                        property.as_str().unwrap_or_default()
                    )
                }
                ValidationErrorKind::Format { format } => format!("must match format \"{format}\""),
                _ => error.to_string(),
            };
            ValidationIssue {
                path: if path.is_empty() {
                    "(root)".into()
                } else {
                    path
                },
                message,
            }
        })
        .collect();
    Ok(ValidationResult {
        valid: errors.is_empty(),
        errors,
    })
}
