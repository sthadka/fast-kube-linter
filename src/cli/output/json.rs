//! JSON output formatter

use crate::cli::output::{ColorMode, OutputFormatter};
use crate::run::LintResult;
use serde::Serialize;
use std::io::Write;

/// Simplified structure for JSON output
#[derive(Debug, Serialize)]
struct JsonOutput {
    /// List of reports by file
    reports: Vec<FileReport>,
    /// Summary statistics
    summary: Summary,
}

#[derive(Debug, Serialize)]
struct FileReport {
    /// File path
    file: String,
    /// Diagnostics for this file
    diagnostics: Vec<DiagnosticJson>,
}

#[derive(Debug, Serialize)]
struct DiagnosticJson {
    /// Object being checked
    object: String,
    /// Check name
    check: String,
    /// Diagnostic message
    message: String,
    /// Remediation advice
    remediation: String,
}

#[derive(Debug, Serialize)]
struct Summary {
    /// Total checks run
    checks_run: usize,
    /// Total objects checked
    objects_checked: usize,
    /// Total diagnostics
    diagnostics_count: usize,
}

pub struct JsonFormatter;

impl OutputFormatter for JsonFormatter {
    fn format(
        &self,
        result: &LintResult,
        writer: &mut dyn Write,
        _color_mode: ColorMode,
    ) -> std::io::Result<()> {
        // Group diagnostics by file
        let by_file = result.diagnostics_by_object();
        
        let mut reports = Vec::new();
        for (file_path, diags) in by_file {
            let diagnostics: Vec<DiagnosticJson> = diags
                .iter()
                .map(|d| DiagnosticJson {
                    object: format!(
                        "{}/{}",
                        d.object.k8s_object.metadata.namespace.as_deref().unwrap_or("default"),
                        d.object.k8s_object.metadata.name
                    ),
                    check: d.check.clone(),
                    message: d.diagnostic.message.clone(),
                    remediation: d.remediation.clone(),
                })
                .collect();

            reports.push(FileReport {
                file: file_path.to_string(),
                diagnostics,
            });
        }

        let output = JsonOutput {
            reports,
            summary: Summary {
                checks_run: result.checks_run,
                objects_checked: result.objects_checked,
                diagnostics_count: result.diagnostic_count(),
            },
        };

        let json = serde_json::to_string_pretty(&output)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        writeln!(writer, "{}", json)?;

        Ok(())
    }
}
