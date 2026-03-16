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

/// Classify a command ID into a dispatch route.
pub fn route(id: &str) -> DispatchRoute {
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

    // --- route ---

    #[test]
    fn route_system_id() {
        assert_eq!(route("system.open_browser"), DispatchRoute::System);
    }

    #[test]
    fn route_plugin_id() {
        assert_eq!(route("plugin.weather.get"), DispatchRoute::Plugin);
    }

    #[test]
    fn route_legacy_id_no_dot() {
        assert_eq!(route("open_browser"), DispatchRoute::Default);
    }

    #[test]
    fn route_unknown_namespace() {
        assert_eq!(
            route("custom.my_cmd"),
            DispatchRoute::Unknown("custom".to_string())
        );
    }
}
