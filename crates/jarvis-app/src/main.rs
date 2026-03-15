use jarvis_core::slots;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;

// include core
use jarvis_core::{
    audio, audio_processing, command_registry, commands, config, db, i18n, intent,
    ipc::{self, IpcAction},
    listener, models, recorder, scripts, stt, voices, APP_CONFIG_DIR, APP_DIR, APP_LOG_DIR, DB,
};

// include log
#[macro_use]
extern crate simple_log;
mod log;

// include app
mod app;
mod fast_path;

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
        Ok(c) => c,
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
    {
        use jarvis_core::plugin::manifest;
        let plugins_dir = APP_DIR.join("plugins");
        if plugins_dir.exists() {
            let manifests = manifest::scan_plugins_dir(&plugins_dir);
            info!(
                "PluginLoader: found {} plugin(s) in plugins/",
                manifests.len()
            );
            for m in &manifests {
                info!("  Plugin loaded: {} v{} (id={})", m.name, m.version, m.id);
                let cmd_dir = plugins_dir.join(&m.id).join("commands");
                if cmd_dir.exists() {
                    // pass a nonexistent user_dir so only the plugin's bundled commands load
                    let no_user = std::path::PathBuf::from("__no_user_override__");
                    let plugin_cmds = commands::parse_commands_from_dirs(&cmd_dir, &no_user);
                    info!(
                        "  PluginLoader: {} command pack(s) from plugin '{}'",
                        plugin_cmds.len(),
                        m.id
                    );
                    cmds.extend(plugin_cmds);
                }
            }
        } else {
            info!("PluginLoader: plugins/ directory not found — skipping");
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
                    Ok(new_cmds) => {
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
            IpcAction::Ping => {
                // handled internally by server
            }
        }
    });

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
