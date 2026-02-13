//! SARIF output formatter
//!
//! Outputs diagnostics in SARIF (Static Analysis Results Interchange Format)
//! for GitHub Code Scanning compatibility.

use crate::cli::output::{ColorMode, OutputFormatter};
use crate::run::LintResult;
use serde::Serialize;
use std::io::Write;

/// SARIF root object (simplified)
#[derive(Debug, Serialize)]
struct SarifReport {
    version: String,
    #[serde(rename = "$schema")]
    schema: String,
    runs: Vec<Run>,
}

#[derive(Debug, Serialize)]
struct Run {
    tool: Tool,
    results: Vec<SarifResult>,
}

#[derive(Debug, Serialize)]
struct Tool {
    driver: Driver,
}

#[derive(Debug, Serialize)]
struct Driver {
    name: String,
    version: String,
    #[serde(rename = "informationUri")]
    information_uri: String,
    rules: Vec<Rule>,
}

#[derive(Debug, Serialize)]
struct Rule {
    id: String,
    #[serde(rename = "shortDescription")]
    short_description: Message,
    #[serde(rename = "fullDescription")]
    full_description: Message,
    help: Message,
}

#[derive(Debug, Serialize)]
struct Message {
    text: String,
}

#[derive(Debug, Serialize)]
struct SarifResult {
    #[serde(rename = "ruleId")]
    rule_id: String,
    level: String,
    message: Message,
    locations: Vec<Location>,
}

#[derive(Debug, Serialize)]
struct Location {
    #[serde(rename = "physicalLocation")]
    physical_location: PhysicalLocation,
}

#[derive(Debug, Serialize)]
struct PhysicalLocation {
    #[serde(rename = "artifactLocation")]
    artifact_location: ArtifactLocation,
}

#[derive(Debug, Serialize)]
struct ArtifactLocation {
    uri: String,
}

pub struct SarifFormatter;

impl OutputFormatter for SarifFormatter {
    fn format(
        &self,
        result: &LintResult,
        writer: &mut dyn Write,
        _color_mode: ColorMode,
    ) -> std::io::Result<()> {
        // Collect unique rules (checks)
        let mut rules_map = std::collections::HashMap::new();
        for diag in &result.diagnostics {
            if !rules_map.contains_key(&diag.check) {
                rules_map.insert(
                    diag.check.clone(),
                    Rule {
                        id: diag.check.clone(),
                        short_description: Message {
                            text: diag.check.clone(),
                        },
                        full_description: Message {
                            text: diag.diagnostic.message.clone(),
                        },
                        help: Message {
                            text: diag.remediation.clone(),
                        },
                    },
                );
            }
        }

        let rules: Vec<Rule> = rules_map.into_values().collect();

        // Convert diagnostics to SARIF results
        let sarif_results: Vec<SarifResult> = result
            .diagnostics
            .iter()
            .map(|d| SarifResult {
                rule_id: d.check.clone(),
                level: "warning".to_string(),
                message: Message {
                    text: d.diagnostic.message.clone(),
                },
                locations: vec![Location {
                    physical_location: PhysicalLocation {
                        artifact_location: ArtifactLocation {
                            uri: d.object.metadata.file_path.clone(),
                        },
                    },
                }],
            })
            .collect();

        let report = SarifReport {
            version: "2.1.0".to_string(),
            schema: "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/master/Schemata/sarif-schema-2.1.0.json".to_string(),
            runs: vec![Run {
                tool: Tool {
                    driver: Driver {
                        name: "fast-kube-linter".to_string(),
                        version: env!("CARGO_PKG_VERSION").to_string(),
                        information_uri: "https://github.com/stacklok/kube-linter".to_string(),
                        rules,
                    },
                },
                results: sarif_results,
            }],
        };

        let json = serde_json::to_string_pretty(&report)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        writeln!(writer, "{}", json)?;

        Ok(())
    }
}
