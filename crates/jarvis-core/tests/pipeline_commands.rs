//! Integration tests: Command Registry + fetch_command pipeline.
//!
//! Tests the lookup path without any hardware dependencies:
//!   command_registry::load → commands::fetch_command → correct JCommand returned
//!
//! Compatible with --no-default-features (Linux CI).

use jarvis_core::{
    command_registry,
    commands::{self, JCommandsList},
};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use std::{collections::HashMap, path::PathBuf};

// Serialise tests that touch the global COMMANDS_LIST.
static TEST_LOCK: Lazy<Mutex<()>> = Lazy::new(|| Mutex::new(()));

fn teardown() {
    command_registry::load(vec![]);
}

/// Build a minimal JCommand with an English phrase for lookup tests.
fn make_cmd_list(id: &str, phrase: &str) -> JCommandsList {
    let mut phrases = HashMap::new();
    phrases.insert("en".to_string(), vec![phrase.to_string()]);

    let cmd =
        jarvis_core::commands::JCommand::new_script_ref(id.to_string(), phrases, HashMap::new());

    JCommandsList {
        path: PathBuf::from(format!("bench_pack_{}", id)),
        commands: vec![cmd],
    }
}

// ── TASK-051: integration test 1 ─────────────────────────────────────────────

/// Loading commands then looking up by exact phrase must find the right command.
#[test]
fn test_fetch_command_finds_exact_phrase_after_registry_load() {
    let _g = TEST_LOCK.lock();

    let list = make_cmd_list("open_browser", "open browser");
    command_registry::load(vec![list.clone()]);

    let snapshot = command_registry::get_snapshot();
    let result = commands::fetch_command("open browser", &snapshot);

    assert!(result.is_some(), "exact phrase must match");
    let (_, cmd) = result.unwrap();
    assert_eq!(cmd.id, "open_browser");

    teardown();
}

/// Registry with multiple command packs: lookup must find the correct pack.
#[test]
fn test_fetch_command_selects_best_match_among_multiple_commands() {
    let _g = TEST_LOCK.lock();

    let packs = vec![
        make_cmd_list("open_browser", "open browser"),
        make_cmd_list("open_calendar", "open calendar"),
        make_cmd_list("open_steam", "open steam"),
    ];
    command_registry::load(packs);

    let snapshot = command_registry::get_snapshot();
    let result = commands::fetch_command("open calendar", &snapshot);

    assert!(result.is_some());
    let (_, cmd) = result.unwrap();
    assert_eq!(
        cmd.id, "open_calendar",
        "best match should be 'open_calendar'"
    );

    teardown();
}

/// Nonsense text must not match any command (below fuzzy threshold).
#[test]
fn test_fetch_command_returns_none_for_unrecognised_phrase() {
    let _g = TEST_LOCK.lock();

    let packs = vec![make_cmd_list("open_browser", "open browser")];
    command_registry::load(packs);

    let snapshot = command_registry::get_snapshot();
    let result = commands::fetch_command("xkzqmwvbpf", &snapshot);

    assert!(
        result.is_none(),
        "random garbage must not match any command"
    );

    teardown();
}

/// Empty registry means nothing can ever match.
#[test]
fn test_fetch_command_returns_none_when_registry_empty() {
    let _g = TEST_LOCK.lock();

    command_registry::load(vec![]);

    let snapshot = command_registry::get_snapshot();
    let result = commands::fetch_command("open browser", &snapshot);

    assert!(result.is_none(), "empty registry must always return None");

    teardown();
}

/// `get_snapshot` must reflect the latest `load` call, not a stale copy.
#[test]
fn test_registry_snapshot_reflects_latest_load() {
    let _g = TEST_LOCK.lock();

    command_registry::load(vec![make_cmd_list("cmd_a", "run task a")]);
    assert_eq!(command_registry::get_snapshot().len(), 1);

    command_registry::load(vec![
        make_cmd_list("cmd_b", "run task b"),
        make_cmd_list("cmd_c", "run task c"),
    ]);
    assert_eq!(
        command_registry::get_snapshot().len(),
        2,
        "snapshot must reflect the second load"
    );

    teardown();
}

// ── TASK-051: integration test 2 — commands_hash consistency ─────────────────

/// Hash of the same command set must be deterministic across calls.
#[test]
fn test_commands_hash_is_deterministic() {
    let packs = vec![
        make_cmd_list("open_browser", "open browser"),
        make_cmd_list("play_music", "play music"),
    ];

    let h1 = commands::commands_hash(&packs);
    let h2 = commands::commands_hash(&packs);

    assert_eq!(h1, h2, "hash must be deterministic for same input");
}

/// Changing a phrase must produce a different hash (re-training needed).
#[test]
fn test_commands_hash_changes_when_phrase_changes() {
    let packs_v1 = vec![make_cmd_list("open_browser", "open browser")];
    let packs_v2 = vec![make_cmd_list("open_browser", "launch browser")];

    let h1 = commands::commands_hash(&packs_v1);
    let h2 = commands::commands_hash(&packs_v2);

    assert_ne!(h1, h2, "hash must differ when phrases change");
}

/// Adding a new command must produce a different hash.
#[test]
fn test_commands_hash_changes_when_command_added() {
    let packs_v1 = vec![make_cmd_list("open_browser", "open browser")];
    let packs_v2 = vec![
        make_cmd_list("open_browser", "open browser"),
        make_cmd_list("play_music", "play music"),
    ];

    let h1 = commands::commands_hash(&packs_v1);
    let h2 = commands::commands_hash(&packs_v2);

    assert_ne!(h1, h2, "hash must differ when a command is added");
}

/// Empty list has a stable, non-empty hash (just the language prefix).
#[test]
fn test_commands_hash_empty_is_stable() {
    let h1 = commands::commands_hash(&[]);
    let h2 = commands::commands_hash(&[]);
    assert_eq!(h1, h2);
    assert!(!h1.is_empty(), "hash must never be empty");
}
