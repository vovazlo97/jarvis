use jarvis_core::slots;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;

// include core
use jarvis_core::{
    audio, audio_processing, command_registry, commands, config, db, i18n, intent,
    ipc::{self, IpcAction, IpcEvent},
    listener, models, recorder, scripts, stt, voices, APP_CONFIG_DIR, APP_DIR, APP_LOG_DIR, DB,
};

// include log
#[macro_use]
extern crate simple_log;
mod log;

// include app
mod app;
mod fast_path;
mod llm;

// include tray
// @TODO. macOS currently not supported for tray functionality.
#[cfg(not(target_os = "macos"))]
mod tray;

static SHOULD_STOP: AtomicBool = AtomicBool::new(false);

fn main() -> Result<(), String> {
    // initialize directories
    config::init_dirs()?;

    // initialize logging
    log::init_logging()?;

    // log some base info
    info!("Starting Jarvis v{} ...", config::APP_VERSION.unwrap());
    info!(
        "Config directory is: {}",
        APP_CONFIG_DIR.get().unwrap().display()
    );
    info!("Log directory is: {}", APP_LOG_DIR.get().unwrap().display());

    // initialize settings
    let settings = db::init();

    // set global DB (for core modules that read settings at init time)
    DB.set(settings.arc().clone())
        .expect("DB already initialized");

    // init voices
    let voice_id = settings.lock().voice.clone();
    let language = settings.lock().language.clone();
    if let Err(e) = voices::init(&voice_id, &language) {
        warn!("Failed to init voices: {}", e);
    }

    // init i18n
    i18n::init(&settings.lock().language);

    // init recorder
    if recorder::init().is_err() {
        app::close(1);
    }

    // init models registry (scans available AI models)
    if let Err(e) = models::init() {
        warn!("Models registry init failed: {}", e);
    }

    // check vosk models directory exists before attempting STT init
    {
        let vosk_dir = APP_DIR.join("resources/vosk");
        if !vosk_dir.exists() {
            error!("Vosk models directory not found: {}", vosk_dir.display());
            error!(
                "Please place a Vosk model folder inside: {}",
                vosk_dir.display()
            );
            app::close(1);
        } else {
            info!("Vosk models directory found: {}", vosk_dir.display());
        }
    }

    // init stt engine
    if let Err(e) = stt::init() {
        error!(
            "STT init failed: {}. Check that a Vosk model is present in resources/vosk/",
            e
        );
        app::close(1); // cannot continue without stt
    }

    // init commands
    info!("Initializing commands.");
    let mut cmds = match commands::parse_commands() {
        Ok((c, load_errors)) => {
            for msg in load_errors {
                error!("Command load error: {}", msg);
                ipc::send(IpcEvent::Error { message: msg });
            }
            c
        }
        Err(e) => {
            warn!(
                "Failed to parse commands: {}. Starting with empty command list.",
                e
            );
            Vec::new()
        }
    };
    info!(
        "Commands initialized. Count: {}, List: {:?}",
        cmds.len(),
        commands::list_paths(&cmds)
    );

    // Scripts are matched live from disk via fetch_script_live() — no stale state on delete/create.
    let script_count = scripts::parse_scripts().len();
    info!(
        "Scripts found on disk: {} (matched live, not pre-registered)",
        script_count
    );

    // scan plugins + load their command packs before registry is populated
    // Scans both bundled (APP_DIR/plugins/) and user-installed (APP_CONFIG_DIR/plugins/).
    {
        use jarvis_core::plugin::manifest;
        let bundled_plugins_dir = APP_DIR.join("plugins");
        let user_plugins_dir = config::user_plugins_dir();

        for (plugins_dir, label) in [
            (&bundled_plugins_dir, "bundled"),
            (&user_plugins_dir, "user-installed"),
        ] {
            if !plugins_dir.exists() {
                info!(
                    "PluginLoader: {} plugins/ directory not found — skipping",
                    label
                );
                continue;
            }
            let manifests = manifest::scan_plugins_dir(plugins_dir);
            info!(
                "PluginLoader: found {} {} plugin(s)",
                manifests.len(),
                label
            );
            for m in &manifests {
                info!(
                    "  Plugin loaded: {} v{} (id={}, source={})",
                    m.name, m.version, m.id, label
                );
                let cmd_dir = plugins_dir.join(&m.id).join("commands");
                if cmd_dir.exists() {
                    let no_user = std::path::PathBuf::from("__no_user_override__");
                    let (plugin_cmds, plugin_errors) =
                        commands::parse_commands_from_dirs(&cmd_dir, &no_user);
                    for msg in plugin_errors {
                        error!("Plugin '{}' command load error: {}", m.id, msg);
                        ipc::send(IpcEvent::Error { message: msg });
                    }
                    // Fix #5: warn if plugin declares process commands but lacks processes permission
                    if !m.permissions.processes {
                        for pack in &plugin_cmds {
                            for cmd in &pack.commands {
                                if cmd.cmd_type == "ahk" || cmd.cmd_type == "cli" {
                                    warn!(
                                        "PluginLoader: plugin '{}' command '{}' spawns a process \
                                         but permissions.processes == false",
                                        m.id, cmd.id
                                    );
                                }
                            }
                        }
                    }
                    info!(
                        "  PluginLoader: {} command pack(s) from plugin '{}'",
                        plugin_cmds.len(),
                        m.id
                    );
                    cmds.extend(plugin_cmds);
                }
            }
        }
    }

    command_registry::load(cmds);

    // init audio
    if audio::init().is_err() {
        // @TODO. Allow continuing even without audio?
        app::close(1); // cannot continue without audio
    }

    // init wake-word engine
    if let Err(e) = listener::init() {
        error!("Wake-word engine init failed: {}", e);
        app::close(1);
    }

    // shared async runtime for intent classification, IPC, etc.
    let rt = Arc::new(tokio::runtime::Runtime::new().expect("Failed to create tokio runtime"));

    // init intent-recognition engine
    // Non-fatal: if the selected model is unavailable the app falls back to
    // regex/fuzzy matching.  A hard exit here would crash the app every time
    // a model binary is a Git LFS pointer or has been deleted.
    let cmds_for_intent = command_registry::get_snapshot();
    rt.block_on(async {
        if let Err(e) = intent::init(&cmds_for_intent).await {
            warn!(
                "Intent classifier init failed ({}). \
                 Continuing without embedding classification — regex/fuzzy matching active.",
                e
            );
        }
    });

    // init slots parsing engine — non-critical, warn on failure
    slots::init()
        .map_err(|e| warn!("Slot extraction unavailable: {}", e))
        .ok();

    // init audio processing
    info!("Initializing audio processing...");
    if let Err(e) = audio_processing::init() {
        warn!("Audio processing init failed: {}", e);
    }

    // --- Startup summary ---
    {
        let intent_backend = settings.lock().intent_backend.clone();
        let mic_idx = recorder::get_selected_microphone_index();
        let mic_name = recorder::get_audio_device_name(mic_idx);
        let total_cmds: usize = command_registry::get_snapshot()
            .iter()
            .map(|l| l.commands.len())
            .sum();
        info!(
            "=== Jarvis v{} startup complete ===",
            config::APP_VERSION.unwrap_or("unknown")
        );
        info!("  intent backend : {}", intent_backend);
        info!("  audio device   : {} (idx {})", mic_name, mic_idx);
        info!("  commands loaded: {}", total_cmds);
        info!("  scripts found  : {}", script_count);
    }

    // init IPC
    info!("Initializing IPC...");
    ipc::init();

    // channel for text commands (manually written in the GUI)
    let (text_cmd_tx, text_cmd_rx) = mpsc::channel::<String>();

    let rt_for_reload = Arc::clone(&rt);
    ipc::set_action_handler(move |action| {
        match action {
            IpcAction::Stop => {
                info!("Received stop command from GUI");
                SHOULD_STOP.store(true, Ordering::SeqCst);
            }
            IpcAction::ReloadCommands => {
                info!("Received reload commands request — reloading from disk");
                match commands::parse_commands() {
                    Ok((new_cmds, reload_errors)) => {
                        for msg in reload_errors {
                            error!("Command reload error: {}", msg);
                            ipc::send(IpcEvent::Error { message: msg });
                        }
                        command_registry::load(new_cmds);
                        info!("Commands reloaded successfully");
                        // Merge script virtual commands so the intent classifier
                        // also learns new script voice triggers on hot-reload.
                        let mut all_cmds = command_registry::get_snapshot();
                        let script_virtual =
                            scripts::as_virtual_commands(&scripts::parse_scripts());
                        all_cmds.extend(script_virtual);
                        let reload_rt = Arc::clone(&rt_for_reload);
                        std::thread::spawn(move || {
                            if let Err(e) = reload_rt.block_on(intent::reinit(&all_cmds)) {
                                error!("Intent classifier reload failed: {}", e);
                            }
                        });
                    }
                    Err(e) => {
                        error!("Failed to reload commands: {}", e);
                    }
                }
            }
            IpcAction::SetMuted { muted } => {
                info!("Received mute request: {}", muted);
                // TODO: implement mute
            }
            IpcAction::TextCommand { text } => {
                info!("Received text command: {}", text);
                if let Err(e) = text_cmd_tx.send(text) {
                    error!("Failed to send text command to app: {}", e);
                }
            }
            IpcAction::PluginInstalled { id } => {
                info!(
                    "Received PluginInstalled for '{}' — scanning user plugins",
                    id
                );
                let user_plugins_dir = config::user_plugins_dir();
                let plugin_dir = user_plugins_dir.join(&id);
                if plugin_dir.exists() {
                    use jarvis_core::plugin::manifest;
                    if let Ok(m) = manifest::load(&plugin_dir.join("plugin.json")) {
                        let cmd_dir = plugin_dir.join("commands");
                        if cmd_dir.exists() {
                            let no_user = std::path::PathBuf::from("__no_user_override__");
                            let (new_packs, pack_errors) =
                                commands::parse_commands_from_dirs(&cmd_dir, &no_user);
                            for msg in pack_errors {
                                error!("PluginInstalled '{}' command load error: {}", m.id, msg);
                                ipc::send(IpcEvent::Error { message: msg });
                            }
                            info!(
                                "PluginInstalled hot-reload: {} command pack(s) from '{}'",
                                new_packs.len(),
                                m.id
                            );
                            let mut all_cmds = command_registry::get_snapshot();
                            all_cmds.extend(new_packs);
                            command_registry::load(all_cmds.clone());
                            let reload_rt = Arc::clone(&rt_for_reload);
                            std::thread::spawn(move || {
                                if let Err(e) = reload_rt.block_on(intent::reinit(&all_cmds)) {
                                    error!(
                                        "Intent classifier reload after plugin install failed: {}",
                                        e
                                    );
                                }
                            });
                        } else {
                            info!("PluginInstalled: plugin '{}' has no commands/ dir", id);
                        }
                    } else {
                        warn!("PluginInstalled: failed to load manifest for '{}'", id);
                    }
                } else {
                    warn!("PluginInstalled: plugin dir not found for '{}'", id);
                }
            }
            IpcAction::Ping => {
                // handled internally by server
            }
        }
    });

    // ### Slow Path — LLM subscriber (ADR-016)
    // Receives CommandAmbiguous from the Event Bus, calls Ollama async,
    // and sends IpcEvent::LlmResponse to the GUI.
    // Runs on its own thread to avoid blocking the audio pipeline or IPC server.
    {
        use jarvis_core::event_bus::{self, JarvisEvent};
        use tokio::sync::broadcast::error::RecvError;

        let llm_rt = Arc::clone(&rt);
        std::thread::spawn(move || {
            llm_rt.block_on(async move {
                let mut rx = event_bus::subscribe();
                loop {
                    match rx.recv().await {
                        Ok(JarvisEvent::CommandAmbiguous { text, confidence }) => {
                            let model = llm::DEFAULT_LLM_MODEL;
                            info!(
                                "SlowPath[LLM]: ambiguous '{}' (conf={:.2}) → Ollama '{}'",
                                text, confidence, model
                            );
                            // Spawn per-request so the loop keeps receiving events
                            // while this Ollama call is in flight (up to 30s timeout).
                            // Sequential await here would block the next CommandAmbiguous.
                            tokio::spawn(async move {
                                match llm::ollama_chat(&text, model).await {
                                    Some(reply) => {
                                        info!("SlowPath[LLM]: response ({} chars)", reply.len());
                                        ipc::send(IpcEvent::LlmResponse { text: reply });
                                    }
                                    None => {
                                        warn!(
                                            "SlowPath[LLM]: Ollama unavailable — no response sent"
                                        );
                                    }
                                }
                            });
                        }
                        Ok(_) => {} // other events — ignore
                        Err(RecvError::Lagged(n)) => {
                            warn!("SlowPath[LLM]: dropped {} events (channel lagged)", n);
                        }
                        Err(RecvError::Closed) => {
                            info!("SlowPath[LLM]: event bus closed, stopping subscriber");
                            break;
                        }
                    }
                }
            });
        });
    }

    // start WebSocket server on the shared runtime
    let ipc_rt = Arc::clone(&rt);
    std::thread::spawn(move || {
        ipc_rt.block_on(ipc::start_server());
    });

    // start the app (in the background thread)
    let app_rt = Arc::clone(&rt);
    std::thread::spawn(move || {
        let _ = app::start(text_cmd_rx, &app_rt);
    });

    tray::init_blocking(settings);

    Ok(())
}

pub fn should_stop() -> bool {
    SHOULD_STOP.load(Ordering::SeqCst)
}
