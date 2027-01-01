/*!******************************************************************************
 * Copyright (c) 2024-2027 Voguh
 *
 * This program and the accompanying materials are made
 * available under the terms of the Eclipse Public License 2.0
 * which is available at https://www.eclipse.org/legal/epl-2.0/
 *
 * SPDX-License-Identifier: EPL-2.0
 ******************************************************************************/

// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use std::fs;
use std::panic;
use std::process;
use std::sync::OnceLock;
use std::thread;
use std::time::Instant;

use anyhow::Error;
use anyhow::anyhow;
use tauri::Listener;

use crate::utils::paths;
use crate::utils::paths::AppPaths;

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/target/gen/metadata.rs"));

mod addons;
mod api;
mod axum;
mod cache;
mod commands;
mod crash;
mod currency;
mod events;
mod plugins;
mod scraper;
mod settings;
mod shared_emotes;
mod twitch;
mod utils;
mod widgets;
mod wm;
mod youtube;

/* ========================================================================== */

static APP_HANDLE: OnceLock<tauri::AppHandle<tauri::Wry>> = OnceLock::new();
pub fn get_app_handle() -> &'static tauri::AppHandle<tauri::Wry> {
    return APP_HANDLE.get().expect("APP_HANDLE was not initialized");
}

fn set_app_handle(app_handle: tauri::AppHandle<tauri::Wry>) {
    APP_HANDLE.set(app_handle).expect("APP_HANDLE was already initialized");
}

/* ========================================================================== */

fn start_startup() {
    // Runs off the event loop thread, otherwise the splash screen would freeze instead of showing
    // the progress it is being fed.
    thread::spawn(|| {
        let result = panic::catch_unwind(run_startup).unwrap_or_else(|payload| {
            let text = payload.downcast_ref::<String>().map(String::as_str);
            let message = text.or_else(|| payload.downcast_ref::<&str>().copied());
            return Err(anyhow!("{}", message.unwrap_or("Unknown panic")));
        });

        if let Err(err) = result {
            log::error!("An error occurred on startup process: {:#?}", err);
            wm::error_window::open(&err);
        }
    });
}

fn setup(app: &mut tauri::App<tauri::Wry>) -> Result<(), Box<dyn std::error::Error>> {
    set_app_handle(app.handle().clone());

    /* ====================================================================== */

    let splash_screen = wm::splash_window::create()?;
    splash_screen.once(wm::splash_window::SPLASH_WINDOW_READY_EVENT, |_| start_startup());

    return Ok(());
}

/* ========================================================================== */

fn ensure_app_dir(app_path: AppPaths) -> Result<(), Error> {
    let dir = paths::get(app_path);
    if !dir.exists() {
        log::info!("Creating directory {:?}", dir);
        fs::create_dir_all(&dir)?;
    }

    return Ok(());
}

fn run_startup() -> Result<(), Error> {
    let start = Instant::now();
    wm::splash_window::begin(format!("Starting {} v{}...", UNICHAT_DISPLAY_NAME, *UNICHAT_VERSION));

    /* ====================================================================== */

    wm::splash_window::stage(1, "Initializing paths...");
    paths::init()?;

    wm::splash_window::stage(2, "Initializing settings...");
    settings::init()?;

    /* ====================================================================== */

    wm::splash_window::stage(3, "Setting up application plugins directory...");
    ensure_app_dir(AppPaths::UniChatUserPlugins)?;

    wm::splash_window::stage(4, "Setting up application gallery directory...");
    ensure_app_dir(AppPaths::UniChatGallery)?;

    wm::splash_window::stage(5, "Setting up application widgets directory...");
    ensure_app_dir(AppPaths::UniChatUserWidgets)?;

    /* ====================================================================== */

    wm::splash_window::stage(6, "Initializing events emitter module...");
    events::init();

    wm::splash_window::stage(7, "Initializing currency module...");
    currency::init();

    wm::splash_window::stage(8, "Fetching global shared emotes...");
    shared_emotes::fetch_global_shared_emotes();

    wm::splash_window::stage(9, "Initializing plugins module...");
    plugins::init()?;

    wm::splash_window::stage(10, "Initializing userstore module...");
    utils::userstore::init()?;

    wm::splash_window::stage(11, "Initializing widgets module...");
    widgets::init()?;

    /* ====================================================================== */

    wm::splash_window::stage(12, "Initializing scraper module...");
    scraper::init();

    wm::splash_window::stage(13, "Registering Twitch integration...");
    twitch::init()?;

    wm::splash_window::stage(14, "Registering YouTube integration...");
    youtube::init()?;

    wm::splash_window::stage(15, "Loading plugins...");
    plugins::load_plugins()?;

    /* ====================================================================== */

    wm::splash_window::stage(16, "Initializing HTTP server...");
    tauri::async_runtime::spawn(axum::start());

    /* ====================================================================== */

    let end = Instant::now();
    let duration = end.duration_since(start);
    wm::splash_window::end(format!("Setup completed successfully in {:.2?}.", duration));

    /* ====================================================================== */

    wm::main_window::create()?;

    return Ok(());
}

fn parse_log_level(raw: &str) -> log::LevelFilter {
    return match raw.to_lowercase().as_str() {
        "error" => log::LevelFilter::Error,
        "warn" | "warning" => log::LevelFilter::Warn,
        "info" => log::LevelFilter::Info,
        "debug" => log::LevelFilter::Debug,
        "trace" => log::LevelFilter::Trace,
        _ => log::LevelFilter::Info
    };
}

fn main() {
    if let Some(exit_code) = crash::supervise() {
        process::exit(exit_code);
    }

    crash::install_panic_hook();

    let log_level: log::LevelFilter;
    if let Ok(log_level_raw) = env::var("UNICHAT_LOG_LEVEL") {
        log_level = parse_log_level(&log_level_raw);
    } else if utils::is_dev() {
        log_level = log::LevelFilter::Debug;
    } else {
        log_level = log::LevelFilter::Info;
    }

    tauri::Builder::default()
        .setup(setup)
        .on_window_event(wm::on_window_event)
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log_level)
                .clear_targets()
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(7))
                .max_file_size(1024 * 1024)
                .target(tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout))
                .target(tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
                    file_name: Some(UNICHAT_NAME.to_string())
                }))
                .build()
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .register_uri_scheme_protocol(plugins::SETTINGS_PROTOCOL, plugins::handle_settings_protocol)
        .invoke_handler(tauri::generate_handler![
            commands::dispatch_clear_chat,
            commands::get_releases,
            commands::get_system_hosts,
            commands::get_third_party_licenses,
            commands::restart_app,
            commands::addon::get_community_plugin,
            commands::addon::get_community_plugins,
            commands::addon::get_community_widget,
            commands::addon::get_community_widgets,
            commands::addon::install_community_plugin,
            commands::addon::install_community_widget,
            commands::currency::get_currencies,
            commands::emulator::close_custom_event_window,
            commands::emulator::dispatch_emulated_event,
            commands::emulator::open_custom_event_window,
            commands::gallery::get_gallery_items,
            commands::gallery::upload_gallery_items,
            commands::plugins::get_plugins,
            commands::scrapers::get_scraper,
            commands::scrapers::get_scraper_stored_url,
            commands::scrapers::get_scraper_webview_url,
            commands::scrapers::get_scrapers,
            commands::scrapers::start_scraper,
            commands::scrapers::stop_scraper,
            commands::scrapers::toggle_scraper_webview,
            commands::scrapers::validate_scraper_url,
            commands::store::settings_get_item,
            commands::store::settings_get_items,
            commands::store::settings_set_item,
            commands::store::settings_set_items,
            commands::tour::get_prev_tour_steps,
            commands::tour::get_tour_steps,
            commands::tour::set_tour_steps,
            commands::tour::tour_steps_has_new,
            commands::userstore::get_userstore,
            commands::userstore::set_userstore,
            commands::widgets::get_widget_fields,
            commands::widgets::get_widget_fieldstate,
            commands::widgets::get_widgets,
            commands::widgets::set_widget_fieldstate
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| panic!("Failed to run {} v{}!\n{:#?}", UNICHAT_DISPLAY_NAME, *UNICHAT_VERSION, e));
}
