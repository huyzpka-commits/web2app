use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// Called by the plugin builder — handles every global shortcut that fires.
pub fn global_shortcut_handler<R: Runtime>(
    app: &AppHandle<R>,
    shortcut: &Shortcut,
    event: ShortcutState,
) {
    if event != ShortcutState::Pressed {
        return;
    }

    // CmdOrCtrl+Shift+W  →  toggle main window visibility
    if shortcut.matches(Modifiers::SUPER | Modifiers::SHIFT, Code::KeyW)
        || shortcut.matches(Modifiers::CONTROL | Modifiers::SHIFT, Code::KeyW)
    {
        if let Some(w) = app.get_webview_window("main") {
            if w.is_visible().unwrap_or(false) {
                let _ = w.hide();
            } else {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }
    }

    // CmdOrCtrl+Shift+N  →  new browser window
    if shortcut.matches(Modifiers::SUPER | Modifiers::SHIFT, Code::KeyN)
        || shortcut.matches(Modifiers::CONTROL | Modifiers::SHIFT, Code::KeyN)
    {
        let _ = app.emit("shortcut://new-window", ());
    }
}

/// Register the default global shortcuts on app start.
pub fn register_defaults<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let shortcuts = [
        // Show/hide main window from anywhere
        Shortcut::new(
            Some(Modifiers::SUPER | Modifiers::SHIFT),
            Code::KeyW,
        ),
        Shortcut::new(
            Some(Modifiers::CONTROL | Modifiers::SHIFT),
            Code::KeyW,
        ),
        // New window
        Shortcut::new(
            Some(Modifiers::SUPER | Modifiers::SHIFT),
            Code::KeyN,
        ),
        Shortcut::new(
            Some(Modifiers::CONTROL | Modifiers::SHIFT),
            Code::KeyN,
        ),
    ];

    for s in shortcuts {
        // Ignore errors — shortcut may already be taken by another app
        let _ = app.global_shortcut().register(s);
    }

    Ok(())
}
