/// OAuth / deep-link handler
///
/// Flow:
///  1. Frontend calls `open_oauth_popup()` (JS) which opens the provider's auth
///     URL in the *system browser* (not a Tauri webview), e.g.:
///       https://accounts.google.com/o/oauth2/auth?redirect_uri=web2app://oauth/google&...
///  2. After the user authenticates, the provider redirects to:
///       web2app://oauth/google?code=AUTH_CODE&state=...
///  3. The OS hands that URI back to our single running instance via:
///       - deep_link on_open_url  (macOS / Linux)
///       - single_instance callback argv  (Windows)
///  4. We parse the URL, store the payload, and emit `oauth://callback` so the
///     frontend can complete the PKCE exchange and store the access token.

use std::collections::HashMap;
use std::sync::Mutex;

use tauri::{command, AppHandle, Manager, Runtime, State};
use url::Url;

use crate::types::OAuthCallbackPayload;

/// Global in-memory store for the latest OAuth callback payload per provider.
/// Cleared once the frontend calls `get_last_oauth_token`.
pub struct OAuthStore(pub Mutex<HashMap<String, OAuthCallbackPayload>>);

impl Default for OAuthStore {
    fn default() -> Self {
        OAuthStore(Mutex::new(HashMap::new()))
    }
}

/// Parse a deep-link URL and emit `oauth://callback` to all windows.
pub fn dispatch_oauth_url<R: Runtime>(app: &AppHandle<R>, raw_url: &str) {
    log::info!("Deep-link received: {raw_url}");

    let Ok(url) = Url::parse(raw_url) else {
        log::warn!("Could not parse deep-link URL: {raw_url}");
        return;
    };

    // Only handle web2app://oauth/* URLs
    if url.scheme() != "web2app" {
        return;
    }

    let path = url.path().trim_matches('/').to_lowercase();
    let provider = match path.as_str() {
        "oauth/google" => "google",
        "oauth/github" => "github",
        other => other,
    };

    let params: HashMap<_, _> = url.query_pairs().into_owned().collect();

    let payload = OAuthCallbackPayload {
        url: raw_url.to_string(),
        code: params.get("code").cloned(),
        state: params.get("state").cloned(),
        error: params.get("error").cloned(),
        provider: Some(provider.to_string()),
    };

    // Store for polling
    if let Some(store) = app.try_state::<OAuthStore>() {
        if let Ok(mut guard) = store.0.lock() {
            guard.insert(provider.to_string(), payload.clone());
        }
    }

    // Broadcast to frontend
    if let Err(e) = app.emit("oauth://callback", &payload) {
        log::error!("Failed to emit oauth://callback: {e}");
    }

    // Bring main window to front
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
        let _ = window.request_user_attention(Some(tauri::UserAttentionType::Informational));
    }
}

// ── IPC Commands ─────────────────────────────────────────────────────────────

/// Frontend polls this after the browser window closes.
/// Returns the payload for the given provider and clears it from the store.
#[command]
pub async fn get_last_oauth_token(
    provider: String,
    store: State<'_, OAuthStore>,
) -> Result<Option<OAuthCallbackPayload>, String> {
    let mut guard = store.0.lock().map_err(|e| e.to_string())?;
    Ok(guard.remove(&provider))
}

/// Explicitly clear any stored token for a provider.
#[command]
pub async fn clear_oauth_token(
    provider: String,
    store: State<'_, OAuthStore>,
) -> Result<(), String> {
    let mut guard = store.0.lock().map_err(|e| e.to_string())?;
    guard.remove(&provider);
    Ok(())
}

// ── Helper kept for single_instance callback (no async needed) ───────────────
pub fn handle_oauth_callback<R: Runtime>(app: &AppHandle<R>, url: &str) {
    dispatch_oauth_url(app, url);
}
