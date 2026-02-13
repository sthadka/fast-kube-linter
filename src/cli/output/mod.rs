//! Output formatters for lint results
//!
//! This module provides different output formatters for displaying lint results.

pub mod plain;

use crate::run::LintResult;
use std::io::Write;

/// Color mode for output formatting
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    /// Always use colors
    Always,
    /// Never use colors
    Never,
    /// Auto-detect based on terminal support
    Auto,
}

impl ColorMode {
    /// Check if colors should be enabled
    pub fn should_use_color(self) -> bool {
        match self {
            ColorMode::Always => true,
            ColorMode::Never => false,
            ColorMode::Auto => {
                // Check if we're in a terminal
                atty::is(atty::Stream::Stdout)
            }
        }
    }
}

/// Trait for output formatters
pub trait OutputFormatter {
    /// Format lint results to the given writer
    ///
    /// # Arguments
    ///
    /// * `result` - The lint result to format
    /// * `writer` - The writer to output to
    /// * `color_mode` - Whether to use colors in the output
    ///
    /// # Returns
    ///
    /// `Ok(())` on success, or an IO error
    fn format(
        &self,
        result: &LintResult,
        writer: &mut dyn Write,
        color_mode: ColorMode,
    ) -> std::io::Result<()>;
}

/// Get the default output formatter (plain text)
pub fn default_formatter() -> Box<dyn OutputFormatter> {
    Box::new(plain::PlainFormatter::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_mode_always() {
        assert!(ColorMode::Always.should_use_color());
    }

    #[test]
    fn test_color_mode_never() {
        assert!(!ColorMode::Never.should_use_color());
    }
}
