#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod favicon;
mod menu;
mod oauth;
mod shortcuts;
mod tray;
mod types;

use tauri::{Manager, WindowEvent};
use tauri_plugin_deep_link::DeepLinkExt;

fn main() {
    env_logger::init();

    tauri::Builder::default()
        // ── Plugins ──────────────────────────────────────────────────────────
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(shortcuts::global_shortcut_handler)
                .build(),
        )
        .plugin(tauri_plugin_single_instance::init(
            |app, argv, _cwd| {
                // When a second instance is launched (e.g. via OAuth redirect),
                // bring the main window to front and process the deep-link URL.
                if let Some(main) = app.get_webview_window("main") {
                    let _ = main.show();
                    let _ = main.set_focus();
                }
                // Forward any deep-link URL passed as CLI arg
                for arg in &argv {
                    if arg.starts_with("web2app://") {
                        oauth::dispatch_oauth_url(app, arg);
                    }
                }
            },
        ))
        // ── Setup ─────────────────────────────────────────────────────────────
        .setup(|app| {
            // Build native menu
            let menu = menu::build(app)?;
            app.set_menu(menu)?;

            // Build system tray
            tray::build(app)?;

            // Register default global shortcuts
            shortcuts::register_defaults(app)?;

            // Listen for deep-link events (macOS / Linux open-url)
            let app_handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    oauth::dispatch_oauth_url(&app_handle, &url.to_string());
                }
            });

            Ok(())
        })
        // ── Window events ─────────────────────────────────────────────────────
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Hide to tray instead of quitting (main window only)
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        // ── IPC commands ──────────────────────────────────────────────────────
        .invoke_handler(tauri::generate_handler![
            commands::open_browser_window,
            commands::close_window,
            commands::set_fullscreen,
            commands::toggle_fullscreen,
            commands::set_always_on_top,
            commands::set_window_title,
            commands::get_window_info,
            commands::minimize_window,
            commands::maximize_window,
            commands::start_dragging,
            commands::open_devtools,
            favicon::fetch_favicon,
            commands::load_template,
            commands::list_templates,
            commands::save_template,
            commands::delete_template,
            oauth::get_last_oauth_token,
            oauth::clear_oauth_token,
        ])
        .run(tauri::generate_context!())
        .expect("error while running web2app");
}
