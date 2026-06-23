use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    AppHandle, Runtime,
};

/// Build the application native menu bar.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    // ── File ──────────────────────────────────────────────────────────────────
    let new_window = MenuItem::with_id(app, "new_window", "New Window", true, Some("CmdOrCtrl+N"))?;
    let open_template = MenuItem::with_id(app, "open_template", "Open Template…", true, Some("CmdOrCtrl+O"))?;
    let close_window = MenuItem::with_id(app, "close_window", "Close Window", true, Some("CmdOrCtrl+W"))?;
    let separator1 = PredefinedMenuItem::separator(app)?;
    let quit = PredefinedMenuItem::quit(app, Some("Quit Web2App"))?;

    let file_menu = Submenu::with_items(
        app,
        "File",
        true,
        &[&new_window, &open_template, &close_window, &separator1, &quit],
    )?;

    // ── Edit ──────────────────────────────────────────────────────────────────
    let undo  = PredefinedMenuItem::undo(app, None)?;
    let redo  = PredefinedMenuItem::redo(app, None)?;
    let sep2  = PredefinedMenuItem::separator(app)?;
    let cut   = PredefinedMenuItem::cut(app, None)?;
    let copy  = PredefinedMenuItem::copy(app, None)?;
    let paste = PredefinedMenuItem::paste(app, None)?;
    let selall = PredefinedMenuItem::select_all(app, None)?;

    let edit_menu = Submenu::with_items(
        app,
        "Edit",
        true,
        &[&undo, &redo, &sep2, &cut, &copy, &paste, &selall],
    )?;

    // ── View ──────────────────────────────────────────────────────────────────
    let fullscreen   = MenuItem::with_id(app, "toggle_fullscreen", "Toggle Fullscreen", true, Some("F11"))?;
    let zoom_in      = MenuItem::with_id(app, "zoom_in",  "Zoom In",  true, Some("CmdOrCtrl+Plus"))?;
    let zoom_out     = MenuItem::with_id(app, "zoom_out", "Zoom Out", true, Some("CmdOrCtrl+Minus"))?;
    let zoom_reset   = MenuItem::with_id(app, "zoom_reset","Actual Size",true, Some("CmdOrCtrl+0"))?;
    let sep3         = PredefinedMenuItem::separator(app)?;
    let devtools     = MenuItem::with_id(app, "devtools", "Developer Tools", true, Some("F12"))?;
    let reload       = MenuItem::with_id(app, "reload", "Reload Page", true, Some("CmdOrCtrl+R"))?;

    let view_menu = Submenu::with_items(
        app,
        "View",
        true,
        &[&fullscreen, &sep3, &zoom_in, &zoom_out, &zoom_reset, &sep3, &reload, &devtools],
    )?;

    // ── Window ────────────────────────────────────────────────────────────────
    let minimize  = PredefinedMenuItem::minimize(app, None)?;
    let maximize  = PredefinedMenuItem::maximize(app, None)?;
    let always_on = MenuItem::with_id(app, "toggle_always_on_top", "Always on Top", true, Some("CmdOrCtrl+Shift+T"))?;
    let sep4      = PredefinedMenuItem::separator(app)?;
    let hide      = PredefinedMenuItem::hide(app, None)?;

    let window_menu = Submenu::with_items(
        app,
        "Window",
        true,
        &[&minimize, &maximize, &always_on, &sep4, &hide],
    )?;

    // ── Help ──────────────────────────────────────────────────────────────────
    let about    = PredefinedMenuItem::about(app, None, None)?;
    let gh_link  = MenuItem::with_id(app, "open_github", "GitHub Repository", true, None::<&str>)?;

    let help_menu = Submenu::with_items(app, "Help", true, &[&gh_link, &about])?;

    // ── Assemble ──────────────────────────────────────────────────────────────
    let menu = Menu::with_items(
        app,
        &[&file_menu, &edit_menu, &view_menu, &window_menu, &help_menu],
    )?;

    // Wire up menu events
    let handle = app.clone();
    app.on_menu_event(move |app, event| {
        handle_menu_event(app, event.id().as_ref());
    });

    Ok(menu)
}

fn handle_menu_event<R: Runtime>(app: &AppHandle<R>, id: &str) {
    use tauri_plugin_shell::ShellExt;

    match id {
        "new_window" => {
            let _ = app.emit("menu://new-window", ());
        }
        "open_template" => {
            let _ = app.emit("menu://open-template", ());
        }
        "close_window" => {
            let _ = app.emit("menu://close-window", ());
        }
        "toggle_fullscreen" => {
            let _ = app.emit("menu://toggle-fullscreen", ());
        }
        "zoom_in" => {
            let _ = app.emit("menu://zoom", 0.1_f64);
        }
        "zoom_out" => {
            let _ = app.emit("menu://zoom", -0.1_f64);
        }
        "zoom_reset" => {
            let _ = app.emit("menu://zoom-reset", ());
        }
        "reload" => {
            let _ = app.emit("menu://reload", ());
        }
        "devtools" => {
            let _ = app.emit("menu://devtools", ());
        }
        "toggle_always_on_top" => {
            let _ = app.emit("menu://toggle-always-on-top", ());
        }
        "open_github" => {
            let _ = app
                .shell()
                .open("https://github.com/your-org/web2app", None);
        }
        _ => {}
    }
}
