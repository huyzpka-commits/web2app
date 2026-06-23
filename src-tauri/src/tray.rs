use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Runtime,
};

/// Build the system tray icon and its context menu.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let show     = MenuItem::with_id(app, "tray_show",  "Show Web2App", true, None::<&str>)?;
    let new_win  = MenuItem::with_id(app, "tray_new",   "New Window",   true, Some("CmdOrCtrl+N"))?;
    let sep      = PredefinedMenuItem::separator(app)?;
    let quit     = PredefinedMenuItem::quit(app, Some("Quit"))?;

    let tray_menu = Menu::with_items(app, &[&show, &new_win, &sep, &quit])?;

    let _tray = TrayIconBuilder::new()
        .menu(&tray_menu)
        .menu_on_left_click(false)          // left-click = show window
        .tooltip("Web2App")
        .icon(app.default_window_icon().unwrap().clone())
        .on_tray_icon_event(|tray, event| {
            let app = tray.app_handle();
            match event {
                // Single left-click → show/focus main window
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } => toggle_main_window(app),
                _ => {}
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray_show" => toggle_main_window(app),
            "tray_new"  => { let _ = app.emit("menu://new-window", ()); }
            _ => {}
        })
        .build(app)?;

    Ok(())
}

fn toggle_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}
