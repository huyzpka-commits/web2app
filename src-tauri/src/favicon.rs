/// Favicon fetcher — downloads a site's icon and returns it as base64 PNG.
///
/// Strategy (in order):
///  1. Try `<url-origin>/favicon.ico`
///  2. Parse the HTML homepage for `<link rel="icon" href="...">` tags
///  3. Try Apple touch icon: `/apple-touch-icon.png`
///  4. Try Google Favicon API as last resort

use base64::Engine;
use reqwest::header::{ACCEPT, USER_AGENT};
use scraper::{Html, Selector};
use tauri::command;
use url::Url;

const UA: &str =
    "Mozilla/5.0 (compatible; Web2App/1.0; +https://github.com/your-org/web2app)";

#[command]
pub async fn fetch_favicon(site_url: String) -> Result<String, String> {
    let base = Url::parse(&site_url).map_err(|e| format!("Invalid URL: {e}"))?;
    let origin = format!(
        "{}://{}",
        base.scheme(),
        base.host_str().unwrap_or_default()
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
        .map_err(|e| e.to_string())?;

    // 1. favicon.ico at root
    let ico_url = format!("{origin}/favicon.ico");
    if let Ok(bytes) = fetch_bytes(&client, &ico_url).await {
        if !bytes.is_empty() {
            return Ok(encode_png_or_ico(bytes));
        }
    }

    // 2. Parse <link rel="icon"> from homepage HTML
    if let Ok(html) = fetch_text(&client, &site_url).await {
        let icon_url = extract_icon_from_html(&html, &origin);
        if let Some(url) = icon_url {
            if let Ok(bytes) = fetch_bytes(&client, &url).await {
                if !bytes.is_empty() {
                    return Ok(encode_png_or_ico(bytes));
                }
            }
        }
    }

    // 3. Apple touch icon
    let apple_url = format!("{origin}/apple-touch-icon.png");
    if let Ok(bytes) = fetch_bytes(&client, &apple_url).await {
        if !bytes.is_empty() {
            return Ok(encode_png_or_ico(bytes));
        }
    }

    // 4. Google Favicon API (external fallback — requires internet)
    let google_url = format!(
        "https://www.google.com/s2/favicons?domain={}&sz=64",
        base.host_str().unwrap_or_default()
    );
    if let Ok(bytes) = fetch_bytes(&client, &google_url).await {
        if !bytes.is_empty() {
            return Ok(encode_png_or_ico(bytes));
        }
    }

    Err(format!("Could not find a favicon for {site_url}"))
}

async fn fetch_bytes(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    let resp = client
        .get(url)
        .header(USER_AGENT, UA)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    resp.bytes()
        .await
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

async fn fetch_text(client: &reqwest::Client, url: &str) -> Result<String, String> {
    let resp = client
        .get(url)
        .header(USER_AGENT, UA)
        .header(ACCEPT, "text/html")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    resp.text().await.map_err(|e| e.to_string())
}

fn extract_icon_from_html(html: &str, origin: &str) -> Option<String> {
    let doc = Html::parse_document(html);

    // Prefer sizes="32x32" or sizes="64x64", then any icon
    let selectors = [
        r#"link[rel="icon"][sizes="32x32"]"#,
        r#"link[rel="icon"][sizes="64x64"]"#,
        r#"link[rel="shortcut icon"]"#,
        r#"link[rel="icon"]"#,
        r#"link[rel="apple-touch-icon"]"#,
    ];

    for sel_str in &selectors {
        if let Ok(sel) = Selector::parse(sel_str) {
            if let Some(el) = doc.select(&sel).next() {
                if let Some(href) = el.value().attr("href") {
                    // Resolve relative URLs
                    let resolved = if href.starts_with("http") {
                        href.to_string()
                    } else if href.starts_with("//") {
                        format!("https:{href}")
                    } else {
                        format!("{origin}{}", if href.starts_with('/') { href.to_string() } else { format!("/{href}") })
                    };
                    return Some(resolved);
                }
            }
        }
    }
    None
}

fn encode_png_or_ico(bytes: Vec<u8>) -> String {
    // Return as a data URL the <img> or Tauri icon API can consume directly
    let mime = if bytes.starts_with(b"\x89PNG") {
        "image/png"
    } else if bytes.starts_with(b"GIF") {
        "image/gif"
    } else {
        "image/x-icon"
    };
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    format!("data:{mime};base64,{b64}")
}
