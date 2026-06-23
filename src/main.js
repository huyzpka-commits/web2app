import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open as shellOpen } from "@tauri-apps/plugin-shell";

// ── State ─────────────────────────────────────────────────────────────────────
const openWindows = new Map(); // label → { url, title }

// ── DOM refs ──────────────────────────────────────────────────────────────────
const urlInput       = document.getElementById("urlInput");
const btnOpen        = document.getElementById("btnOpen");
const btnFetchIcon   = document.getElementById("btnFetchIcon");
const faviconPreview = document.getElementById("faviconPreview");
const faviconImg     = document.getElementById("faviconImg");
const faviconStatus  = document.getElementById("faviconStatus");
const chkAlwaysOnTop = document.getElementById("chkAlwaysOnTop");
const chkFullscreen  = document.getElementById("chkFullscreen");
const chkDecorations = document.getElementById("chkDecorations");
const templateGrid   = document.getElementById("templateGrid");
const windowsList    = document.getElementById("windowsList");

// ── Open URL ──────────────────────────────────────────────────────────────────
async function openUrl(url, opts = {}) {
  if (!url) return;
  if (!url.startsWith("http://") && !url.startsWith("https://")) {
    url = "https://" + url;
  }
  try {
    const label = await invoke("open_browser_window", {
      url,
      title: opts.title || new URL(url).hostname,
      alwaysOnTop: opts.alwaysOnTop ?? chkAlwaysOnTop.checked,
      fullscreen:  opts.fullscreen  ?? chkFullscreen.checked,
      decorations: opts.decorations ?? chkDecorations.checked,
      width:  opts.width  ?? 1280,
      height: opts.height ?? 800,
    });
    openWindows.set(label, { url, title: opts.title || new URL(url).hostname });
    renderWindowsList();
  } catch (err) {
    alert("Error opening window:\n" + err);
  }
}

btnOpen.addEventListener("click", () => openUrl(urlInput.value.trim()));
urlInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") openUrl(urlInput.value.trim());
});

// ── Favicon ───────────────────────────────────────────────────────────────────
btnFetchIcon.addEventListener("click", async () => {
  const url = urlInput.value.trim();
  if (!url) return;
  faviconStatus.textContent = "Fetching…";
  faviconPreview.hidden = false;
  faviconImg.src = "";
  try {
    const dataUrl = await invoke("fetch_favicon", { siteUrl: url });
    faviconImg.src = dataUrl;
    faviconStatus.textContent = "✅ Found";
  } catch (err) {
    faviconStatus.textContent = "❌ " + err;
  }
});

// ── Templates ─────────────────────────────────────────────────────────────────
async function loadTemplates() {
  try {
    const templates = await invoke("list_templates");
    templateGrid.innerHTML = "";
    templates.forEach(renderTemplateCard);
  } catch (err) {
    templateGrid.innerHTML = `<p class="error">Failed to load templates: ${err}</p>`;
  }
}

function renderTemplateCard(tmpl) {
  const card = document.createElement("div");
  card.className = "template-card";
  card.innerHTML = `
    <img class="tmpl-icon" src="${tmpl.iconUrl || ''}" onerror="this.src=''" alt="" />
    <div class="tmpl-info">
      <strong>${tmpl.name}</strong>
      <small>${new URL(tmpl.url).hostname}</small>
    </div>
    <button class="btn-launch">Launch</button>
  `;
  card.querySelector(".btn-launch").addEventListener("click", () => {
    openUrl(tmpl.url, {
      title:       tmpl.window.title,
      width:       tmpl.window.width,
      height:      tmpl.window.height,
      alwaysOnTop: tmpl.window.alwaysOnTop,
      fullscreen:  tmpl.window.fullscreen,
      decorations: tmpl.window.decorations,
    });
  });
  templateGrid.appendChild(card);
}

// ── Open windows list ─────────────────────────────────────────────────────────
function renderWindowsList() {
  if (openWindows.size === 0) {
    windowsList.innerHTML = '<p class="empty">No windows open yet.</p>';
    return;
  }
  windowsList.innerHTML = "";
  for (const [label, info] of openWindows) {
    const row = document.createElement("div");
    row.className = "window-row";
    row.innerHTML = `
      <span class="win-title">${info.title}</span>
      <span class="win-url">${info.url}</span>
      <button class="btn-focus">Focus</button>
      <button class="btn-close">✕</button>
    `;
    row.querySelector(".btn-focus").addEventListener("click", async () => {
      try { await invoke("get_window_info", { label }); }
      catch { openWindows.delete(label); renderWindowsList(); }
    });
    row.querySelector(".btn-close").addEventListener("click", async () => {
      await invoke("close_window", { label });
      openWindows.delete(label);
      renderWindowsList();
    });
    windowsList.appendChild(row);
  }
}

// ── Menu / shortcut event listeners ──────────────────────────────────────────
await listen("menu://new-window", () => {
  urlInput.focus();
  urlInput.select();
});

await listen("menu://toggle-fullscreen", async () => {
  await invoke("toggle_fullscreen", { label: "main" });
});

await listen("menu://reload", () => {
  window.location.reload();
});

await listen("menu://toggle-always-on-top", async () => {
  const info = await invoke("get_window_info", { label: "main" });
  await invoke("set_always_on_top", { label: "main", value: !info.isAlwaysOnTop });
});

await listen("menu://devtools", async () => {
  await invoke("open_devtools", { label: "main" }).catch(() => {});
});

await listen("shortcut://new-window", () => {
  urlInput.focus();
  urlInput.select();
});

// ── OAuth callback listener ───────────────────────────────────────────────────
await listen("oauth://callback", (event) => {
  const { provider, code, error, url } = event.payload;
  if (error) {
    console.error(`OAuth error from ${provider}:`, error);
    return;
  }
  console.log(`OAuth callback from ${provider} — code received`);
  // Dispatch a custom DOM event so any open page can pick it up
  window.dispatchEvent(new CustomEvent("web2app:oauth", { detail: event.payload }));
});

// ── Init ──────────────────────────────────────────────────────────────────────
loadTemplates();
