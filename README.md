# Web2App — Rust + Tauri

Biến bất kỳ website nào thành desktop app nhẹ, nhanh, cross-platform.

---

## ⚡ 1. Khởi tạo project (lệnh tối ưu)

```bash
# Cài Rust (nếu chưa có)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Cài Node (dùng fnm hoặc nvm)
fnm install 20 && fnm use 20

# Cài Tauri CLI v2
cargo install tauri-cli --version "^2" --locked

# Cài các target build cross-platform (tuỳ OS)
rustup target add \
  x86_64-pc-windows-msvc \   # Windows x64
  aarch64-apple-darwin \      # macOS Apple Silicon
  x86_64-apple-darwin \       # macOS Intel
  x86_64-unknown-linux-gnu    # Linux x64

# Clone / khởi động project
cd web2app
npm install
```

---

## 🔧 2. Cấu trúc project

```
web2app/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs        ← Entry, setup plugins
│   │   ├── menu.rs        ← Native menu bar
│   │   ├── tray.rs        ← System tray icon
│   │   ├── shortcuts.rs   ← Global keyboard shortcuts
│   │   ├── oauth.rs       ← Deep-link / OAuth callback
│   │   ├── favicon.rs     ← Tự động fetch favicon
│   │   ├── commands.rs    ← IPC commands (open window, CRUD templates…)
│   │   └── types.rs       ← Shared structs
│   ├── Cargo.toml
│   ├── tauri.conf.json    ← Window, bundle, permissions
│   └── capabilities/
│       └── default.json   ← Tauri v2 permission system
├── src/                   ← Frontend launcher UI (Vanilla JS)
├── templates/             ← Built-in app configs (JSON)
│   ├── chatgpt.json
│   ├── gemini.json
│   ├── deepseek.json
│   ├── grok.json
│   ├── youtube-music.json
│   └── excalidraw.json
├── package.json
└── vite.config.js
```

---

## 🚀 3. Chạy dev

```bash
npm run tauri:dev
```

---

## 📦 4. Build release

### Linux / macOS

```bash
npm run tauri:build
# Output: src-tauri/target/release/bundle/
#   macOS → .dmg + .app
#   Linux → .deb + .rpm + AppImage
```

### Windows (từ Windows hoặc cross-compile)

```bash
npm run tauri:build
# Output: src-tauri/target/release/bundle/
#   Windows → .exe (NSIS installer) + .msi (WiX)
```

### Build tất cả target cùng lúc (CI/CD)

```yaml
# .github/workflows/release.yml (example)
strategy:
  matrix:
    include:
      - os: ubuntu-22.04
        target: x86_64-unknown-linux-gnu
      - os: macos-latest
        target: aarch64-apple-darwin
      - os: windows-latest
        target: x86_64-pc-windows-msvc
steps:
  - uses: actions/checkout@v4
  - uses: dtolnay/rust-toolchain@stable
    with: { targets: "${{ matrix.target }}" }
  - run: npm ci
  - run: npm run tauri:build -- --target ${{ matrix.target }}
```

### Build debug (có DevTools)

```bash
npm run tauri:build:debug
```

---

## 🔑 5. Cấu hình OAuth (Google / GitHub)

### Bước 1 — Đăng ký OAuth app

**Google:**
1. Vào [Google Cloud Console](https://console.cloud.google.com/)
2. APIs & Services → Credentials → Create OAuth Client ID
3. Application type: **Desktop app**
4. Authorized redirect URIs: `web2app://oauth/google`

**GitHub:**
1. Vào [GitHub Developer Settings](https://github.com/settings/developers)
2. New OAuth App
3. Authorization callback URL: `web2app://oauth/github`

### Bước 2 — Dùng trong JS (PKCE flow)

```js
import { open } from "@tauri-apps/plugin-shell";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

const CLIENT_ID = "YOUR_GOOGLE_CLIENT_ID";
const REDIRECT_URI = "web2app://oauth/google";

// 1. Mở browser hệ thống để user đăng nhập
async function startGoogleLogin() {
  const state = crypto.randomUUID();
  const authUrl = new URL("https://accounts.google.com/o/oauth2/auth");
  authUrl.searchParams.set("client_id", CLIENT_ID);
  authUrl.searchParams.set("redirect_uri", REDIRECT_URI);
  authUrl.searchParams.set("response_type", "code");
  authUrl.searchParams.set("scope", "openid email profile");
  authUrl.searchParams.set("state", state);

  await open(authUrl.toString());
}

// 2. Lắng nghe callback từ deep-link
await listen("oauth://callback", async (event) => {
  const { provider, code, error } = event.payload;
  if (error) { console.error(error); return; }
  if (provider === "google" && code) {
    // Đổi code lấy access token ở backend/edge function
    console.log("Got auth code:", code);
  }
});
```

---

## 🎨 6. Thêm template mới

Tạo file JSON trong `templates/`:

```json
{
  "id": "notion",
  "name": "Notion",
  "url": "https://notion.so",
  "iconUrl": "https://notion.so/favicon.ico",
  "window": {
    "title": "Notion",
    "width": 1200,
    "height": 820,
    "minWidth": 800,
    "minHeight": 600,
    "resizable": true,
    "fullscreen": false,
    "decorations": true,
    "alwaysOnTop": false,
    "transparent": false
  },
  "auth": { "provider": "none", "clientId": null, "scopes": [], "redirectScheme": "web2app" },
  "userAgent": null
}
```

---

## 📊 Benchmark so với Electron

| Metric       | Electron  | Web2App (Tauri) |
|--------------|-----------|-----------------|
| Bundle size  | ~150 MB   | ~3–8 MB         |
| RAM (idle)   | ~200 MB   | ~30–60 MB       |
| Startup time | 2–5 s     | < 0.5 s         |
| GPU process  | 3+        | 1               |

---

## 🛠 Dependencies hệ thống (Linux)

```bash
# Ubuntu / Debian
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
  librsvg2-dev patchelf

# Fedora
sudo dnf install webkit2gtk4.1-devel gtk3-devel libayatana-appindicator-gtk3-devel \
  librsvg2-devel patchelf
```
