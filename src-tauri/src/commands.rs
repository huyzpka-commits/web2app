use std::fs;
use std::path::PathBuf;

use serde_json::Value;
use tauri::{
    command, AppHandle, Manager, Runtime, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};

use crate::types::{AppTemplate, WindowInfo};

// ── Window Management ─────────────────────────────────────────────────────────

/// Open a new browser window for `url`, optionally applying template settings.
#[command]
pub async fn open_browser_window<R: Runtime>(
    app: AppHandle<R>,
    url: String,
    label: Option<String>,
    title: Option<String>,
    width: Option<f64>,
    height: Option<f64>,
    decorations: Option<bool>,
    always_on_top: Option<bool>,
    fullscreen: Option<bool>,
) -> Result<String, String> {
    // Generate a unique label if not provided
    let win_label = label.unwrap_or_else(|| {
        format!("browser-{}", chrono_label())
    });

    // Reuse if already open
    if let Some(existing) = app.get_webview_window(&win_label) {
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(win_label);
    }

    let win = WebviewWindowBuilder::new(
        &app,
        &win_label,
        WebviewUrl::External(url.parse().map_err(|e: url::ParseError| e.to_string())?),
    )
    .title(title.as_deref().unwrap_or("Web2App"))
    .inner_size(width.unwrap_or(1280.0), height.unwrap_or(800.0))
    .min_inner_size(640.0, 480.0)
    .resizable(true)
    .fullscreen(fullscreen.unwrap_or(false))
    .decorations(decorations.unwrap_or(true))
    .always_on_top(always_on_top.unwrap_or(false))
    .disable_drag_drop_handler()   // let the website handle drag-drop natively
    .zoom_hotkeys_enabled(true)
    .build()
    .map_err(|e| e.to_string())?;

    // Close browser windows cleanly (don't suppress)
    let label_clone = win_label.clone();
    win.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { .. } = event {
            log::info!("Browser window {label_clone} closed");
        }
    });

    Ok(win_label)
}

/// Close a window by label.
#[command]
pub async fn close_window<R: Runtime>(
    app: AppHandle<R>,
    label: String,
) -> Result<(), String> {
    app.get_webview_window(&label)
        .ok_or_else(|| format!("Window '{label}' not found"))?
        .close()
        .map_err(|e| e.to_string())
}

/// Set fullscreen state.
#[command]
pub async fn set_fullscreen<R: Runtime>(
    app: AppHandle<R>,
    label: String,
    fullscreen: bool,
) -> Result<(), String> {
    app.get_webview_window(&label)
        .ok_or_else(|| format!("Window '{label}' not found"))?
        .set_fullscreen(fullscreen)
        .map_err(|e| e.to_string())
}

/// Toggle fullscreen.
#[command]
pub async fn toggle_fullscreen<R: Runtime>(
    app: AppHandle<R>,
    label: String,
) -> Result<bool, String> {
    let window = app
        .get_webview_window(&label)
        .ok_or_else(|| format!("Window '{label}' not found"))?;
    let current = window.is_fullscreen().map_err(|e| e.to_string())?;
    window
        .set_fullscreen(!current)
        .map_err(|e| e.to_string())?;
    Ok(!current)
}

/// Set always-on-top.
#[command]
pub async fn set_always_on_top<R: Runtime>(
    app: AppHandle<R>,
    label: String,
    value: bool,
) -> Result<(), String> {
    app.get_webview_window(&label)
        .ok_or_else(|| format!("Window '{label}' not found"))?
        .set_always_on_top(value)
        .map_err(|e| e.to_string())
}

/// Set window title.
#[command]
pub async fn set_window_title<R: Runtime>(
    app: AppHandle<R>,
    label: String,
    title: String,
) -> Result<(), String> {
    app.get_webview_window(&label)
        .ok_or_else(|| format!("Window '{label}' not found"))?
        .set_title(&title)
        .map_err(|e| e.to_string())
}

/// Get current window size / state.
#[command]
pub async fn get_window_info<R: Runtime>(
    app: AppHandle<R>,
    label: String,
) -> Result<WindowInfo, String> {
    let window = app
        .get_webview_window(&label)
        .ok_or_else(|| format!("Window '{label}' not found"))?;

    let size = window.inner_size().map_err(|e| e.to_string())?;
    let is_fullscreen = window.is_fullscreen().map_err(|e| e.to_string())?;
    let is_maximized = window.is_maximized().map_err(|e| e.to_string())?;

    Ok(WindowInfo {
        label: label.clone(),
        title: window.title().map_err(|e| e.to_string())?,
        url: window
            .url()
            .map(|u| u.to_string())
            .unwrap_or_default(),
        is_fullscreen,
        is_maximized,
        width: size.width as f64,
        height: size.height as f64,
    })
}

/// Minimize window.
#[command]
pub async fn minimize_window<R: Runtime>(
    app: AppHandle<R>,
    label: String,
) -> Result<(), String> {
    app.get_webview_window(&label)
        .ok_or_else(|| format!("Window '{label}' not found"))?
        .minimize()
        .map_err(|e| e.to_string())
}

/// Maximize / restore window.
#[command]
pub async fn maximize_window<R: Runtime>(
    app: AppHandle<R>,
    label: String,
) -> Result<(), String> {
    let window = app
        .get_webview_window(&label)
        .ok_or_else(|| format!("Window '{label}' not found"))?;
    if window.is_maximized().unwrap_or(false) {
        window.unmaximize().map_err(|e| e.to_string())
    } else {
        window.maximize().map_err(|e| e.to_string())
    }
}

/// Start window drag (for custom titlebars).
#[command]
pub async fn start_dragging<R: Runtime>(
    app: AppHandle<R>,
    label: String,
) -> Result<(), String> {
    app.get_webview_window(&label)
        .ok_or_else(|| format!("Window '{label}' not found"))?
        .start_dragging()
        .map_err(|e| e.to_string())
}

/// Open devtools for a window.
#[command]
pub async fn open_devtools<R: Runtime>(
    app: AppHandle<R>,
    label: String,
) -> Result<(), String> {
    #[cfg(debug_assertions)]
    {
        let window = app
            .get_webview_window(&label)
            .ok_or_else(|| format!("Window '{label}' not found"))?;
        window.open_devtools();
        Ok(())
    }
    #[cfg(not(debug_assertions))]
    {
        let _ = (app, label);
        Err("DevTools are only available in debug builds".into())
    }
}

// ── Template Management ───────────────────────────────────────────────────────

fn templates_dir<R: Runtime>(app: &AppHandle<R>) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("templates")
}

fn builtin_templates_dir<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    app.path()
        .resource_dir()
        .ok()
        .map(|p| p.join("templates"))
}

/// List all available templates (builtin + user-saved).
#[command]
pub async fn list_templates<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Vec<AppTemplate>, String> {
    let mut templates: Vec<AppTemplate> = vec![];

    // Builtin templates shipped with the app
    if let Some(builtin) = builtin_templates_dir(&app) {
        templates.extend(read_templates_from_dir(&builtin));
    }

    // User-created templates
    let user_dir = templates_dir(&app);
    templates.extend(read_templates_from_dir(&user_dir));

    Ok(templates)
}

fn read_templates_from_dir(dir: &PathBuf) -> Vec<AppTemplate> {
    let mut out = vec![];
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("json") {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(tmpl) = serde_json::from_str::<AppTemplate>(&content) {
                        out.push(tmpl);
                    }
                }
            }
        }
    }
    out
}

/// Load a single template by id.
#[command]
pub async fn load_template<R: Runtime>(
    app: AppHandle<R>,
    id: String,
) -> Result<AppTemplate, String> {
    // Check user templates first, then builtins
    let user_path = templates_dir(&app).join(format!("{id}.json"));
    let content = if user_path.exists() {
        fs::read_to_string(&user_path).map_err(|e| e.to_string())?
    } else if let Some(builtin) = builtin_templates_dir(&app) {
        let path = builtin.join(format!("{id}.json"));
        fs::read_to_string(&path).map_err(|e| format!("Template '{id}' not found"))?
    } else {
        return Err(format!("Template '{id}' not found"));
    };

    serde_json::from_str::<AppTemplate>(&content).map_err(|e| e.to_string())
}

/// Save / update a user template.
#[command]
pub async fn save_template<R: Runtime>(
    app: AppHandle<R>,
    template: AppTemplate,
) -> Result<(), String> {
    let dir = templates_dir(&app);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{}.json", template.id));
    let json = serde_json::to_string_pretty(&template).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

/// Delete a user template (builtins cannot be deleted).
#[command]
pub async fn delete_template<R: Runtime>(
    app: AppHandle<R>,
    id: String,
) -> Result<(), String> {
    let path = templates_dir(&app).join(format!("{id}.json"));
    if path.exists() {
        fs::remove_file(path).map_err(|e| e.to_string())
    } else {
        Err(format!("User template '{id}' not found (builtins cannot be deleted)"))
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn chrono_label() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_millis().to_string())
        .unwrap_or_else(|_| "0".to_string())
}
