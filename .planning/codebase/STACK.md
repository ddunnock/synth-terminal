# Technology Stack

**Analysis Date:** 2026-01-25

## Languages

**Primary:**
- TypeScript 5.9.3 - Frontend UI and Tauri IPC logic (`src/main.ts`, `src/renderer.ts`, `src/keyboard.ts`)
- Rust 2024 Edition - Backend PTY management and terminal emulation (`src-tauri/src/`)

**Secondary:**
- HTML5 - Application shell (`index.html`)
- CSS3 - Styling with neon glow effects (`src/styles.css`)

## Runtime

**Environment:**
- Node.js (managed via pnpm)
- Tauri Runtime 2.9.5 (cross-platform app framework using WebView)

**Package Manager:**
- pnpm (configured via `pnpm-workspace.yaml` with `onlyBuiltDependencies: [esbuild]`)
- Lockfile: `pnpm-lock.yaml` (present)

## Frameworks

**Core:**
- Tauri 2.9.5 - Application framework for native desktop app with WebView frontend
  - Backend: `src-tauri/src/` (Rust application)
  - Frontend bridge: `@tauri-apps/api` 2.9.1 (IPC communication)
  - Shell integration: `tauri-plugin-shell` 2.3.4 (spawn shell processes)
  - Visual effects (macOS): `tauri-plugin-liquid-glass-api` 0.1.6 (vibrancy/blur effects)

**Build/Dev:**
- Vite 7.3.1 - Frontend bundler and dev server
  - Config: `vite.config.ts`
  - Port: 5173 (strict mode)
  - Targets: Safari 13+ (macOS), Chrome 105+ (Windows)

**Rust Build System:**
- Cargo (Rust package manager)
- Tauri build integration: `tauri-build` 2.5.3

## Key Dependencies

**Frontend IPC & API:**
- `@tauri-apps/api` 2.9.1 - Core Tauri API (invoke, Channel, window management)
- `@tauri-apps/plugin-shell` 2.3.4 - Shell command execution on backend
- `tauri-plugin-liquid-glass-api` 0.1.6 - macOS only, vibrancy/glass effect

**Backend Terminal Emulation:**
- `portable-pty` 0.9.0 - PTY (pseudo-terminal) creation and management (`src-tauri/src/pty_manager.rs`)
- `vte` 0.15.0 - VT100/xterm escape sequence parser (`src-tauri/src/terminal.rs`)
- `tokio` 1.49.0 - Async runtime (features: full, sync, rt-multi-thread) for concurrent terminal handling

**Backend Serialization:**
- `serde` 1.0.228 - Serialization framework
- `serde_json` 1.0.149 - JSON serialization for Tauri commands
- `rmp-serde` 1.3.1 - MessagePack binary serialization (optimized for IPC performance)

**Backend Utilities:**
- `parking_lot` 0.12.5 - High-performance mutex and synchronization primitives
- `crossbeam-channel` 0.5.15 - Multi-producer multi-consumer channels for thread communication
- `thiserror` 2.0.18 - Error type derivation
- `tracing` 0.1.44 - Structured logging and diagnostics
- `tracing-subscriber` 0.3.22 - Logging provider with `env-filter` feature
- `dirs` 6.0.0 - Platform-specific directory paths
- `unicode-width` 0.2.2 - Unicode character width calculation for terminal rendering

**macOS-specific:**
- `cocoa` 0.24.0 - Objective-C bindings for macOS APIs
- `objc` 0.2.7 - Objective-C runtime bindings
- `tauri-plugin-liquid-glass` 0.1.6 - Glass morphism effect (blur + tint)

## Configuration

**Environment:**
- Shell detection: `SHELL` environment variable, defaults to `/bin/zsh`
- Terminal configuration: `TERM=xterm-256color`, `COLORTERM=truecolor`, `LANG=en_US.UTF-8`
- No `.env` file currently used (static configuration in code)

**Build:**
- Vite config: `vite.config.ts`
  - Dev server: `localhost:5173`
  - Build target based on platform (determined by `TAURI_PLATFORM`)
  - Minification: esbuild (except in debug mode)
  - Sourcemaps: enabled in debug mode only

- TypeScript config: `tsconfig.json`
  - Target: ES2020
  - Strict mode enabled
  - Module: ESNext, resolution: bundler
  - Path aliases: not configured

- Tauri app config: `src-tauri/tauri.conf.json`
  - App ID: `com.synthwave.terminal`
  - Window: 900x600px, resizable, transparent, custom decorations (Overlay titlebar)
  - macOS settings: minimum 10.15, private API enabled, no code signing required
  - Security: CSP set to null (allows all)

- Rust release profile (`src-tauri/Cargo.toml`)
  - Panic mode: abort (smaller binary)
  - Link-time optimization: enabled
  - Code generation units: 1 (maximum optimization, slower compile)
  - Optimization level: 3 (maximum)
  - Strip symbols: enabled

## Platform Requirements

**Development:**
- macOS (Apple Silicon or Intel)
- Node.js + pnpm
- Rust toolchain (via Tauri)
- TypeScript 5.9+

**Production:**
- Deployed as native macOS application (dmg/app bundle)
- No backend server required (fully desktop-based)
- No external API dependencies
- Bundled shell access via native PTY

---

*Stack analysis: 2026-01-25*
