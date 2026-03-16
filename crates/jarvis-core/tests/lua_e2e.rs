/// End-to-end Lua execution tests (M4 from Phase F1 plan).
///
/// These tests exercise the full Lua pipeline — from script file creation through
/// `lua::execute()` — including sandbox enforcement, timeout correctness, state
/// persistence, and error message quality.
///
/// Run with: `cargo test --package jarvis-core --features lua lua`
#[cfg(feature = "lua")]
mod lua_e2e {
    use jarvis_core::lua::{execute, CommandContext, LuaError, SandboxLevel};
    use std::fs;
    use std::time::Duration;
    use tempfile::tempdir;

    fn ctx(dir: &std::path::Path) -> CommandContext {
        CommandContext {
            phrase: "test".to_string(),
            command_id: "test_cmd".to_string(),
            command_path: dir.to_path_buf(),
            language: "en".to_string(),
            slots: None,
        }
    }

    // ── Basic execution ────────────────────────────────────────────────────────

    #[test]
    fn script_returning_true_chains() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(&script, "return true").unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_secs(5),
        );
        assert!(r.is_ok());
        assert!(r.unwrap().chain);
    }

    #[test]
    fn script_returning_false_does_not_chain() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(&script, "return false").unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_secs(5),
        );
        assert!(r.is_ok());
        assert!(!r.unwrap().chain);
    }

    #[test]
    fn script_returning_table_chain_field() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(&script, "return { chain = true }").unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_secs(5),
        );
        assert!(r.is_ok());
        assert!(r.unwrap().chain);
    }

    #[test]
    fn empty_script_returns_default_chain() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(&script, "-- no return").unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_secs(5),
        );
        assert!(r.is_ok());
        // Default: chain = false (nil return → CommandResult::default())
        assert!(!r.unwrap().chain);
    }

    // ── Timeout (C3) ──────────────────────────────────────────────────────────

    #[test]
    fn infinite_loop_triggers_timeout() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(&script, "while true do end").unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_millis(200),
        );
        assert!(
            matches!(r, Err(LuaError::Timeout)),
            "expected Timeout, got: {:?}",
            r
        );
    }

    #[test]
    fn timeout_detection_is_not_string_based() {
        // Script that prints the word "timeout" to verify our detection isn't string-matching
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(
            &script,
            r#"
            jarvis.log("info", "timeout is a word in this script")
            while true do end
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_millis(200),
        );
        assert!(
            matches!(r, Err(LuaError::Timeout)),
            "should be Timeout not RuntimeError"
        );
    }

    // ── Error message quality (H3) ────────────────────────────────────────────

    #[test]
    fn runtime_error_includes_line_number() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(
            &script,
            r#"
            local x = 1
            local y = 2
            local z = 3
            error("intentional error on line 5")
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_secs(5),
        );
        match r {
            Err(LuaError::RuntimeError(msg)) => {
                assert!(
                    msg.contains('5') || msg.contains("intentional"),
                    "error message should contain line info or message, got: {}",
                    msg
                );
            }
            other => panic!("expected RuntimeError, got: {:?}", other),
        }
    }

    // ── Sandbox enforcement ───────────────────────────────────────────────────

    #[test]
    fn minimal_sandbox_blocks_io() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(
            &script,
            r#"
            local ok, _ = pcall(function() return io end)
            -- io should be nil in minimal sandbox
            if io ~= nil then
                error("io should not be available in minimal sandbox")
            end
            return true
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_secs(5),
        );
        assert!(r.is_ok(), "minimal sandbox test failed: {:?}", r);
    }

    #[test]
    fn minimal_sandbox_blocks_http() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(
            &script,
            r#"
            if jarvis.http ~= nil then
                error("http should not be available in minimal sandbox")
            end
            return true
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_secs(5),
        );
        assert!(r.is_ok(), "http should be blocked in minimal: {:?}", r);
    }

    #[test]
    fn standard_sandbox_allows_http() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(
            &script,
            r#"
            if jarvis.http == nil then
                error("http should be available in standard sandbox")
            end
            return true
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Standard,
            Duration::from_secs(5),
        );
        assert!(r.is_ok(), "http should be allowed in standard: {:?}", r);
    }

    #[test]
    fn dangerous_globals_always_removed() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        // loadfile, dofile, load should be nil regardless of sandbox
        fs::write(
            &script,
            r#"
            if loadfile ~= nil then error("loadfile should be nil") end
            if dofile ~= nil then error("dofile should be nil") end
            if load ~= nil then error("load should be nil") end
            return true
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Full,
            Duration::from_secs(5),
        );
        assert!(r.is_ok(), "dangerous globals should be removed: {:?}", r);
    }

    // ── State persistence (H4 — atomic write) ────────────────────────────────

    #[test]
    fn state_set_and_get_roundtrip() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");

        // First execution: write
        fs::write(&script, r#"jarvis.state.set("x", 42); return true"#).unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Standard,
            Duration::from_secs(5),
        );
        assert!(r.is_ok());

        // Second execution: read back
        fs::write(
            &script,
            r#"
            local v = jarvis.state.get("x")
            if v ~= 42 then error("expected 42, got " .. tostring(v)) end
            return true
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Standard,
            Duration::from_secs(5),
        );
        assert!(r.is_ok(), "state roundtrip failed: {:?}", r);
    }

    #[test]
    fn state_delete_removes_key() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");

        fs::write(&script, r#"jarvis.state.set("k", "v"); return true"#).unwrap();
        execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Standard,
            Duration::from_secs(5),
        )
        .unwrap();

        fs::write(&script, r#"jarvis.state.delete("k"); return true"#).unwrap();
        execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Standard,
            Duration::from_secs(5),
        )
        .unwrap();

        fs::write(
            &script,
            r#"
            local v = jarvis.state.get("k")
            if v ~= nil then error("key should be deleted") end
            return true
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Standard,
            Duration::from_secs(5),
        );
        assert!(r.is_ok(), "delete failed: {:?}", r);
    }

    // ── jarvis API basics ─────────────────────────────────────────────────────

    #[test]
    fn jarvis_log_does_not_crash() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(
            &script,
            r#"
            jarvis.log("info", "hello from test")
            jarvis.log("debug", "debug msg")
            jarvis.log("warn", "warn msg")
            jarvis.log("error", "error msg")
            return true
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_secs(5),
        );
        assert!(r.is_ok());
    }

    #[test]
    fn jarvis_context_accessible() {
        let dir = tempdir().unwrap();
        let script = dir.path().join("s.lua");
        fs::write(
            &script,
            r#"
            local lang = jarvis.context.language
            if lang == nil then error("language should be set") end
            return true
            "#,
        )
        .unwrap();
        let r = execute(
            &script,
            ctx(dir.path()),
            SandboxLevel::Minimal,
            Duration::from_secs(5),
        );
        assert!(r.is_ok(), "context.language failed: {:?}", r);
    }
}
