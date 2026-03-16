// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use jarvis_core::{config, db, i18n, voices, SettingsManager, DB};

#[macro_use]
extern crate simple_log;

mod events;

mod tauri_commands;

#[derive(Clone)]
pub struct AppState {
    pub settings: SettingsManager,
}

fn main() {
    config::init_dirs().expect("Failed to init dirs");

    // Initialize logging early so all subsequent startup messages go to the log file
    simple_log::quick!("info");

    // Log user data paths so operators can verify persistence at a glance
    {
        let user_cmds = jarvis_core::config::user_commands_dir();
        let user_scripts = jarvis_core::config::user_scripts_dir();
        info!("[STARTUP] User data — commands: {:?}", user_cmds);
        info!("[STARTUP] User data — scripts:  {:?}", user_scripts);
    }

    // Seed user data on first run (copies bundled defaults to app_data_dir)
    tauri_commands::seed_user_commands();

    // init settings
    let manager = db::init();

    // init i18n
    i18n::init(&manager.lock().language);

    // init voices
    if let Err(e) = voices::init(&manager.lock().voice, &manager.lock().language) {
        warn!("Failed to init voices: {}", e);
    }

    // init audio backend
    if let Err(e) = jarvis_core::audio::init() {
        warn!("Failed to init audio: {:?}", e);
    }

    // set global DB (for core modules that read settings at init time)
    DB.set(manager.arc().clone())
        .expect("DB already initialized");

    tauri::Builder::default()
        .manage(AppState { settings: manager })
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            // audio
            tauri_commands::pv_get_audio_devices,
            tauri_commands::pv_get_audio_device_name,
            tauri_commands::play_sound,
            // db
            tauri_commands::db_read,
            tauri_commands::db_write,
            // etc
            tauri_commands::get_app_version,
            tauri_commands::get_author_name,
            tauri_commands::get_repository_link,
            tauri_commands::get_tg_official_link,
            tauri_commands::get_boosty_link,
            tauri_commands::get_patreon_link,
            tauri_commands::get_feedback_link,
            // fs
            tauri_commands::get_log_file_path,
            tauri_commands::show_in_folder,
            // sys
            tauri_commands::get_current_ram_usage,
            tauri_commands::get_peak_ram_usage,
            tauri_commands::get_cpu_temp,
            tauri_commands::get_cpu_usage,
            tauri_commands::get_jarvis_app_stats,
            tauri_commands::is_jarvis_app_running,
            tauri_commands::run_jarvis_app,
            tauri_commands::reload_jarvis_commands,
            // vosk
            tauri_commands::list_vosk_models,
            // gliner
            tauri_commands::list_gliner_models,
            // model registry — available backends per task
            tauri_commands::list_available_models,
            // i18n
            tauri_commands::get_translations,
            tauri_commands::translate,
            tauri_commands::get_current_language,
            tauri_commands::set_language,
            tauri_commands::get_supported_languages,
            // commands
            tauri_commands::get_commands_count,
            tauri_commands::get_commands_list,
            tauri_commands::list_command_packs,
            tauri_commands::create_command_pack,
            tauri_commands::append_command_to_pack,
            tauri_commands::update_command,
            tauri_commands::delete_command,
            tauri_commands::delete_command_pack,
            // voices
            tauri_commands::list_voices,
            tauri_commands::get_voice,
            tauri_commands::preview_voice,
            tauri_commands::list_sound_files,
            tauri_commands::import_sound_file,
            // scripts
            tauri_commands::list_scripts,
            tauri_commands::save_script,
            tauri_commands::delete_script,
            tauri_commands::run_script,
            // marketplace
            tauri_commands::fetch_marketplace,
            tauri_commands::install_plugin,
            tauri_commands::list_installed_plugins,
            tauri_commands::uninstall_plugin,
            tauri_commands::install_plugin_from_zip,
            tauri_commands::install_plugin_from_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
