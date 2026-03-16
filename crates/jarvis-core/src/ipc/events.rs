use serde::{Deserialize, Serialize};

// Events sent from jarvis-app to GUI
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum IpcEvent {
    // Wake word detected, starting to listen
    WakeWordDetected,

    // Actively listening for command
    Listening,

    // Speech recognized
    SpeechRecognized {
        text: String,
    },

    // Command was executed
    CommandExecuted {
        id: String,
        success: bool,
    },

    // Returned to idle state
    Idle,

    // Error occurred
    Error {
        message: String,
    },

    // App started
    Started,

    // App is shutting down
    Stopping,

    // Pong response
    Pong,

    // request GUI to reveal/focus window
    RevealWindow,

    /// High-level assistant state transition.
    /// Lifecycle: Idle → Activated → Listening → Processing → Responding → Idle
    /// Responding → Listening only when allow_chaining = true.
    StateChanged {
        state: crate::state::AssistantState,
    },

    /// LLM Slow Path produced a response for an ambiguous command (ADR-016).
    /// Published by the Slow Path subscriber after Ollama/OpenAI returns.
    LlmResponse {
        text: String,
    },
}

// Actions sent from GUI to jarvis-app
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum IpcAction {
    // Request graceful shutdown
    Stop,

    // Reload commands from disk
    ReloadCommands,

    // Ping to check connection
    Ping,

    // Mute/unmute listening
    SetMuted { muted: bool },

    // Execute text command
    TextCommand { text: String },

    // Plugin was installed — app should rescan user_plugins_dir and hot-reload commands
    PluginInstalled { id: String },
}
