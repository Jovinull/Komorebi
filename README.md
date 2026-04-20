# Komorebi

> Ultra-light desktop productivity client with **on-device LLM inference**. Private by default.

**Stack**: Rust · Tauri 2 · llama.cpp (GGUF) · Next.js 15 (App Router) · Tailwind v4 · Shadcn UI

## Architecture

```
Komorebi/
├── src/                         # Next.js 15 frontend
│   ├── app/                     # App Router entry
│   ├── components/ui/           # Shadcn primitives
│   ├── features/chat/           # Chat feature (prompt → stream)
│   ├── hooks/                   # React hooks
│   └── lib/                     # IPC helpers, utils
├── src-tauri/                   # Rust / Tauri shell
│   └── src/
│       ├── main.rs              # Binary entry
│       ├── lib.rs               # App wiring
│       ├── commands/            # Tauri IPC handlers (thin)
│       ├── inference/           # llama.cpp engine (stub → real)
│       ├── models/              # GGUF download & registry
│       ├── mcp/                 # Model Context Protocol scaffold
│       └── error.rs             # Idiomatic error types
└── models/                      # (gitignored) local GGUF files
```

## Quickstart

```bash
npm install
npm run tauri:dev        # desktop dev (loads Next on :3000)
# or just the web shell (browser fallback — simulates streaming in JS):
npm run dev
```

### System prerequisites

**Rust** ≥ 1.77 and **Node** ≥ 20. Tauri 2 also needs native dev libs:

- **Debian / Ubuntu**
  ```bash
  sudo apt install -y \
    libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev \
    librsvg2-dev libsoup-3.0-dev libxdo-dev build-essential curl wget \
    file libssl-dev pkg-config
  ```
- **Fedora**
  ```bash
  sudo dnf install -y webkit2gtk4.1-devel gtk3-devel \
    libappindicator-gtk3-devel librsvg2-devel libsoup3-devel \
    libxdo-devel openssl-devel
  ```
- **Arch**
  ```bash
  sudo pacman -S --needed webkit2gtk-4.1 gtk3 libayatana-appindicator \
    librsvg libsoup3 xdotool base-devel openssl
  ```
- **macOS**: `xcode-select --install` is enough.
- **Windows**: WebView2 Runtime + Visual Studio Build Tools (C++ workload).

The **icons in `src-tauri/icons/` are 1×1 placeholders**. Before publishing a
release, regenerate them with `npm run tauri -- icon path/to/source.png`.

## Design principles

- **On-device only.** No HTTP calls to external LLM services.
- **Clean separation.** Tauri commands are thin adapters; inference lives in its own module.
- **Streaming-first.** Tokens flow Rust → frontend via Tauri events, not polling.
- **Minimal UI.** Raycast/Spotlight aesthetic — dark-first, soft borders, clean typography.
