use serde::{Deserialize, Serialize};

/// Template definition — maps to a JSON file under `templates/`
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppTemplate {
    pub id: String,
    pub name: String,
    pub url: String,
    pub icon_url: Option<String>,
    pub window: WindowConfig,
    pub auth: Option<AuthConfig>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowConfig {
    pub width: u32,
    pub height: u32,
    pub min_width: Option<u32>,
    pub min_height: Option<u32>,
    pub resizable: bool,
    pub fullscreen: bool,
    pub decorations: bool,
    pub always_on_top: bool,
    pub transparent: bool,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthConfig {
    pub provider: String,  // "google" | "github" | "none"
    pub client_id: Option<String>,
    pub scopes: Vec<String>,
    pub redirect_scheme: String, // e.g. "web2app"
}

/// Info returned to the frontend about an open window
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowInfo {
    pub label: String,
    pub title: String,
    pub url: String,
    pub is_fullscreen: bool,
    pub is_maximized: bool,
    pub width: f64,
    pub height: f64,
}

/// Payload emitted over the `oauth://callback` event channel
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthCallbackPayload {
    pub url: String,
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
    pub provider: Option<String>,
}
