//! String matching utilities with regex support
//!
//! This module provides utilities for matching strings against patterns,
//! with support for both inclusion and exclusion lists.

use regex::Regex;

/// A matcher that checks strings against allow/block lists using regex
///
/// The matcher operates as follows:
/// 1. If allow list is non-empty and string doesn't match any allow pattern, BLOCK
/// 2. If string matches any block pattern, BLOCK
/// 3. Otherwise, ALLOW
#[derive(Debug, Clone)]
pub struct StringMatcher {
    /// Patterns that strings must match (if non-empty)
    allow_patterns: Vec<Regex>,
    /// Patterns that strings must NOT match
    block_patterns: Vec<Regex>,
}

impl StringMatcher {
    /// Create a new string matcher
    ///
    /// # Arguments
    /// * `allow_list` - List of regex patterns that strings must match (empty = allow all)
    /// * `block_list` - List of regex patterns that strings must NOT match
    ///
    /// # Example
    ///
    /// ```
    /// use fast_kube_linter::matcher::StringMatcher;
    ///
    /// // Block images with :latest tag
    /// let matcher = StringMatcher::new(
    ///     vec![],
    ///     vec![r":latest$".to_string()],
    /// ).unwrap();
    ///
    /// assert!(!matcher.matches("nginx:latest"));
    /// assert!(matcher.matches("nginx:1.19"));
    /// ```
    pub fn new(
        allow_list: Vec<String>,
        block_list: Vec<String>,
    ) -> anyhow::Result<Self> {
        let allow_patterns = allow_list
            .into_iter()
            .map(|s| Regex::new(&s))
            .collect::<Result<Vec<_>, _>>()?;

        let block_patterns = block_list
            .into_iter()
            .map(|s| Regex::new(&s))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            allow_patterns,
            block_patterns,
        })
    }

    /// Check if a string matches (is allowed)
    ///
    /// Returns true if the string is allowed, false if it's blocked.
    pub fn matches(&self, s: &str) -> bool {
        // If allow list is non-empty, string must match at least one allow pattern
        if !self.allow_patterns.is_empty() {
            if !self.allow_patterns.iter().any(|re| re.is_match(s)) {
                return false;
            }
        }

        // String must not match any block pattern
        if self.block_patterns.iter().any(|re| re.is_match(s)) {
            return false;
        }

        true
    }

    /// Check if a string is blocked
    ///
    /// This is the inverse of `matches()`.
    pub fn is_blocked(&self, s: &str) -> bool {
        !self.matches(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_list_only() {
        let matcher = StringMatcher::new(
            vec![],
            vec![r":latest$".to_string(), r"^scratch".to_string()],
        )
        .unwrap();

        // Blocked by patterns
        assert!(!matcher.matches("nginx:latest"));
        assert!(!matcher.matches("scratch"));
        assert!(!matcher.matches("scratch-image:1.0"));

        // Not blocked
        assert!(matcher.matches("nginx:1.19"));
        assert!(matcher.matches("busybox:stable"));
    }

    #[test]
    fn test_allow_list_only() {
        let matcher = StringMatcher::new(
            vec![r"^allowed/".to_string()],
            vec![],
        )
        .unwrap();

        // Allowed by pattern
        assert!(matcher.matches("allowed/nginx:latest"));
        assert!(matcher.matches("allowed/anything"));

        // Not in allow list
        assert!(!matcher.matches("nginx:1.19"));
        assert!(!matcher.matches("other/image"));
    }

    #[test]
    fn test_allow_and_block_lists() {
        let matcher = StringMatcher::new(
            vec![r"^myregistry/".to_string()],
            vec![r":latest$".to_string()],
        )
        .unwrap();

        // Allowed and not blocked
        assert!(matcher.matches("myregistry/nginx:1.19"));

        // Allowed but blocked
        assert!(!matcher.matches("myregistry/nginx:latest"));

        // Not in allow list
        assert!(!matcher.matches("nginx:1.19"));
        assert!(!matcher.matches("nginx:latest"));
    }

    #[test]
    fn test_empty_lists_allows_everything() {
        let matcher = StringMatcher::new(vec![], vec![]).unwrap();

        assert!(matcher.matches("anything"));
        assert!(matcher.matches("nginx:latest"));
        assert!(matcher.matches(""));
    }

    #[test]
    fn test_is_blocked() {
        let matcher = StringMatcher::new(
            vec![],
            vec![r":latest$".to_string()],
        )
        .unwrap();

        assert!(matcher.is_blocked("nginx:latest"));
        assert!(!matcher.is_blocked("nginx:1.19"));
    }

    #[test]
    fn test_complex_regex() {
        let matcher = StringMatcher::new(
            vec![],
            vec![
                r":latest$".to_string(),
                r"^[^:]+$".to_string(), // No tag specified
            ],
        )
        .unwrap();

        // Blocked: latest tag
        assert!(!matcher.matches("nginx:latest"));

        // Blocked: no tag specified
        assert!(!matcher.matches("nginx"));
        assert!(!matcher.matches("busybox"));

        // Allowed: explicit version
        assert!(matcher.matches("nginx:1.19"));
        assert!(matcher.matches("busybox:1.33.0"));
    }

    #[test]
    fn test_invalid_regex() {
        let result = StringMatcher::new(
            vec![r"[invalid(".to_string()],
            vec![],
        );

        assert!(result.is_err());
    }
}
