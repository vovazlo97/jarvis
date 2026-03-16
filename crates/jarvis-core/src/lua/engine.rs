use mlua::{Lua, StdLib, Value};
use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use super::api;
use super::error::LuaError;
use super::sandbox::SandboxLevel;
use super::{CommandContext, CommandResult};

// Thread-local flag set by the timeout hook — avoids fragile string matching.
thread_local! {
    static SCRIPT_TIMED_OUT: Cell<bool> = const { Cell::new(false) };
}

// Thread-local script deadline — used by HTTP API to respect Lua script timeout.
// Set to `Instant::now() + timeout` at script start, cleared after execution.
thread_local! {
    pub(crate) static SCRIPT_DEADLINE: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
}

pub struct LuaEngine {
    lua: Lua,
    sandbox: SandboxLevel,
}

impl LuaEngine {
    pub fn new(sandbox: SandboxLevel) -> Result<Self, LuaError> {
        // select which standard libraries to load based on sandbox access level
        let std_libs = match sandbox {
            SandboxLevel::Minimal => StdLib::TABLE | StdLib::STRING | StdLib::MATH,
            SandboxLevel::Standard => StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8,
            SandboxLevel::Full => {
                StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8 | StdLib::OS
            }
        };

        let lua = Lua::new_with(std_libs, mlua::LuaOptions::default())
            .map_err(|e| LuaError::InitError(e.to_string()))?;

        // remove dangerous globals regardless of sandbox
        {
            let globals = lua.globals();

            // always remove these
            let _ = globals.set("loadfile", Value::Nil);
            let _ = globals.set("dofile", Value::Nil);
            let _ = globals.set("load", Value::Nil);
            let _ = globals.set("loadstring", Value::Nil);

            // remove io unless full sandbox
            if !matches!(sandbox, SandboxLevel::Full) {
                let _ = globals.set("io", Value::Nil);
            }

            // remove os.execute, os.exit, os.setlocale even in full mode
            // for SECURITY REASONS!!!
            if matches!(sandbox, SandboxLevel::Full) {
                if let Ok(os) = globals.get::<mlua::Table>("os") {
                    let _ = os.set("execute", Value::Nil);
                    let _ = os.set("exit", Value::Nil);
                    let _ = os.set("remove", Value::Nil);
                    let _ = os.set("rename", Value::Nil);
                    let _ = os.set("setlocale", Value::Nil);
                }
            }
        }

        Ok(Self { lua, sandbox })
    }

    // Register all jarvis APIs
    fn register_api(&self, context: &CommandContext) -> Result<(), LuaError> {
        let globals = self.lua.globals();

        // main jarvis table
        let jarvis = self
            .lua
            .create_table()
            .map_err(|e| LuaError::InitError(e.to_string()))?;

        // always register core APIs
        api::core::register(&self.lua, &jarvis)?;
        api::audio::register(&self.lua, &jarvis)?;
        api::context::register(&self.lua, &jarvis, context)?;

        // sandbox-controlled APIs
        if self.sandbox.allows_http() {
            api::http::register(&self.lua, &jarvis)?;
        }

        if self.sandbox.allows_state() {
            api::state::register(&self.lua, &jarvis, &context.command_path)?;
        }

        if self.sandbox.allows_fs() {
            api::fs::register(&self.lua, &jarvis, &context.command_path, self.sandbox)?;
        }

        api::sysinfo::register(&self.lua, &jarvis)?;
        api::system::register(&self.lua, &jarvis, self.sandbox)?;

        globals
            .set("jarvis", jarvis)
            .map_err(|e| LuaError::InitError(e.to_string()))?;

        Ok(())
    }

    // Main LUA executor
    pub fn execute(
        &self,
        script_path: &PathBuf,
        context: CommandContext,
        timeout: Duration,
    ) -> Result<CommandResult, LuaError> {
        // register APIs
        self.register_api(&context)?;

        // load script
        let script_content = fs::read_to_string(script_path)
            .map_err(|e| LuaError::LoadError(format!("{}: {}", script_path.display(), e)))?;

        let script_name = script_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();

        // Reset timeout flag and set deadline for HTTP API to respect
        SCRIPT_TIMED_OUT.with(|f| f.set(false));
        SCRIPT_DEADLINE.with(|f| f.set(Some(std::time::Instant::now() + timeout)));

        // set up timeout hook
        let start = std::time::Instant::now();
        self.lua
            .set_hook(
                mlua::HookTriggers {
                    every_nth_instruction: Some(1000),
                    ..Default::default()
                },
                move |_lua, _debug| {
                    if start.elapsed() > timeout {
                        SCRIPT_TIMED_OUT.with(|f| f.set(true));
                        Err(mlua::Error::runtime("Script timeout"))
                    } else {
                        Ok(mlua::VmState::Continue)
                    }
                },
            )
            .map_err(|e| LuaError::InitError(e.to_string()))?;

        // execute script
        let result = self
            .lua
            .load(&script_content)
            .set_name(&script_name)
            .eval::<Value>();

        // remove hook and clear deadline
        self.lua.remove_hook();
        SCRIPT_DEADLINE.with(|f| f.set(None));

        // Check flag first — reliable timeout detection without string matching
        let timed_out = SCRIPT_TIMED_OUT.with(|f| {
            let v = f.get();
            f.set(false);
            v
        });

        // result
        match result {
            Ok(value) => Ok(self.parse_result(value)),
            Err(_) if timed_out => Err(LuaError::Timeout),
            Err(e) => Err(LuaError::RuntimeError(extract_lua_error_message(e))),
        }
    }

    // Parse Lua return value into CommandResult
    fn parse_result(&self, value: Value) -> CommandResult {
        match value {
            // return { chain = false }
            Value::Table(t) => {
                let chain = t.get::<bool>("chain").unwrap_or(false);
                CommandResult { chain }
            }
            // return false (shorthand for no chain)
            Value::Boolean(chain) => CommandResult { chain },
            // return nil or no return = chain
            _ => CommandResult::default(),
        }
    }
}

/// Extract the most informative message from a mlua error, preserving Lua line numbers.
/// mlua embeds location info in RuntimeError messages (e.g. "[string "script.lua"]:5: ...").
/// For CallbackError, we recurse to find the root cause.
fn extract_lua_error_message(e: mlua::Error) -> String {
    match e {
        mlua::Error::RuntimeError(msg) => msg,
        mlua::Error::CallbackError { cause, .. } => extract_lua_error_message((*cause).clone()),
        other => format!("{other}"),
    }
}
