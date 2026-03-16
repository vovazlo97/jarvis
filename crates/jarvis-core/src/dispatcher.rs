//! Command Dispatcher — namespace routing and priority tie-breaking.
//!
//! # Design (ADR-015)
//! Namespace is encoded in the command ID via dot-prefix:
//!   "system.open_browser" → namespace "system"
//!   "plugin.hello.greet"  → namespace "plugin"
//!   "open_browser"        → namespace "default" (no dot = legacy compat)
//!
//! # Fast Path contract
//! All functions here are O(1) / zero-alloc (return `&str` slices into the id).
//! No I/O, no allocations on the hot path.

/// Extract the namespace prefix from a command ID.
///
/// Returns the substring before the first `.`, or `"default"` if no dot is present.
pub fn namespace_of(id: &str) -> &str {
    match id.find('.') {
        Some(pos) => &id[..pos],
        None => "default",
    }
}

/// Routing hint produced by the dispatcher.
/// Currently informational — used for logging and future namespace-specific routing.
#[derive(Debug, PartialEq, Eq)]
pub enum DispatchRoute {
    /// Built-in system command (`system.*`)
    System,
    /// Plugin-provided command (`plugin.*`)
    Plugin,
    /// Legacy or user command (no namespace prefix)
    Default,
    /// Unknown namespace — treated as Default
    Unknown(String),
}

/// Confidence classification relative to `DISPATCHER_CONFIDENCE_THRESHOLD`.
#[derive(Debug, PartialEq, Eq)]
pub enum ConfidenceLevel {
    /// confidence >= DISPATCHER_CONFIDENCE_THRESHOLD (0.70)
    High,
    /// confidence < DISPATCHER_CONFIDENCE_THRESHOLD
    Low,
    /// No confidence available — command came via fuzzy/regex fallback, not intent.
    Unknown,
}

/// Classify confidence score relative to the dispatch threshold.
pub fn confidence_level(confidence: Option<f64>) -> ConfidenceLevel {
    match confidence {
        Some(c) if c >= crate::config::DISPATCHER_CONFIDENCE_THRESHOLD => ConfidenceLevel::High,
        Some(_) => ConfidenceLevel::Low,
        None => ConfidenceLevel::Unknown,
    }
}

/// Classify a command ID into a dispatch route.
/// `confidence` is the intent classifier score (None if matched via fuzzy/regex fallback).
/// The route is namespace-based and independent of confidence.
pub fn route(id: &str, confidence: Option<f64>) -> DispatchRoute {
    let _ = confidence; // consumed by fast_path.rs for logging — routing is namespace-only
    match namespace_of(id) {
        "system" => DispatchRoute::System,
        "plugin" => DispatchRoute::Plugin,
        "default" => DispatchRoute::Default,
        other => DispatchRoute::Unknown(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- namespace_of ---

    #[test]
    fn namespace_of_system_prefix() {
        assert_eq!(namespace_of("system.open_browser"), "system");
    }

    #[test]
    fn namespace_of_plugin_prefix() {
        assert_eq!(namespace_of("plugin.hello-world.greet"), "plugin");
    }

    #[test]
    fn namespace_of_no_dot_returns_default() {
        assert_eq!(namespace_of("open_browser"), "default");
    }

    #[test]
    fn namespace_of_empty_string_returns_default() {
        assert_eq!(namespace_of(""), "default");
    }

    #[test]
    fn namespace_of_dot_at_start_returns_empty_prefix() {
        // edge case: ".something" → prefix is ""
        assert_eq!(namespace_of(".something"), "");
    }

    #[test]
    fn namespace_of_dot_at_end_returns_full_id_minus_dot() {
        assert_eq!(namespace_of("system."), "system");
    }

    #[test]
    fn namespace_of_multiple_dots_uses_first_segment() {
        assert_eq!(namespace_of("plugin.weather.get"), "plugin");
    }

    // --- route --- (now takes confidence: Option<f64>)

    #[test]
    fn route_system_id() {
        assert_eq!(route("system.open_browser", None), DispatchRoute::System);
    }

    #[test]
    fn route_plugin_id() {
        assert_eq!(route("plugin.weather.get", None), DispatchRoute::Plugin);
    }

    #[test]
    fn route_legacy_id_no_dot() {
        assert_eq!(route("open_browser", None), DispatchRoute::Default);
    }

    #[test]
    fn route_unknown_namespace() {
        assert_eq!(
            route("custom.my_cmd", None),
            DispatchRoute::Unknown("custom".to_string())
        );
    }

    // --- confidence_level ---

    #[test]
    fn confidence_high_above_threshold() {
        assert_eq!(confidence_level(Some(0.85)), ConfidenceLevel::High);
    }

    #[test]
    fn confidence_high_at_threshold() {
        assert_eq!(confidence_level(Some(0.70)), ConfidenceLevel::High);
    }

    #[test]
    fn confidence_low_below_threshold() {
        assert_eq!(confidence_level(Some(0.65)), ConfidenceLevel::Low);
    }

    #[test]
    fn confidence_low_near_zero() {
        assert_eq!(confidence_level(Some(0.01)), ConfidenceLevel::Low);
    }

    #[test]
    fn confidence_unknown_when_none() {
        assert_eq!(confidence_level(None), ConfidenceLevel::Unknown);
    }

    #[test]
    fn confidence_route_does_not_change_dispatch_route() {
        // ConfidenceLevel is orthogonal to namespace routing —
        // same namespace regardless of confidence value.
        assert_eq!(route("system.cmd", Some(0.50)), DispatchRoute::System);
        assert_eq!(route("system.cmd", Some(0.99)), DispatchRoute::System);
    }
}
