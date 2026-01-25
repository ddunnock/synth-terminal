# Technology Stack

**Analysis Date:** 2026-01-24

## Languages

**Primary:**
- TypeScript 5.4.0 - Frontend UI and Tauri IPC integration
- Rust 2021 edition - Backend terminal emulation and PTY management

**Secondary:**
- HTML5 - DOM structure and web container
- CSS3 - Styling, animations, and glow effects

## Runtime

**Environment:**
- Node.js (implied from package.json, pnpm package manager)

**Package Manager:**
- pnpm (referenced in tauri.conf.json)
- npm compatible (package.json present)
- Cargo (Rust package manager)
- Lockfiles: Managed by respective package managers

## Frameworks

**Core:**
- Tauri 2.x - Desktop application framework with Rust backend + WebView frontend
  - `@tauri-apps/api` ^2.0.0 - IPC communication and window management
  - `@tauri-apps/plugin-shell` ^2.0.0 - Shell command execution capabilities

**Terminal Emulation:**
- vte 0.13 - ANSI/VT escape sequence parser (handles terminal control codes)
- portable-pty 0.8 - Cross-platform PTY (pseudo-terminal) management

**Async Runtime:**
- tokio 1.x - Async runtime with features: full, sync, rt-multi-thread

**Rendering:**
- HTML5 Canvas - Terminal character rendering (2D context)
- DOM overlay - Cursor and glow effects positioning

**Build/Dev:**
- Vite 5.4.0 - Frontend build tool and dev server (port 5173)
- TypeScript compiler - Type checking and transpilation

## Key Dependencies

**Critical:**
- tauri-plugin-shell 2.x - Enables shell integration for terminal environment
- vte 0.13 - VT emulator sequence parsing (core terminal functionality)
- portable-pty 0.8 - PTY lifecycle and I/O management (essential for terminal operation)

**Infrastructure:**
- tokio 1.x (full features) - Async I/O, threading, synchronization
- parking_lot 0.12 - Fast mutex implementation for terminal state locking
- crossbeam-channel 0.5 - Multi-producer bounded channels for PTY output buffering

**Serialization:**
- serde 1.x - Serialization framework
- serde_json 1.x - JSON serialization for IPC messages
- rmp-serde 1.x - MessagePack binary serialization for high-performance IPC

**Utilities:**
- thiserror 1.x - Ergonomic error type derivation
- tracing 0.1 - Structured logging framework
- tracing-subscriber 0.3 - Logging subscriber implementation
- dirs 5.x - Platform-specific directory location helpers
- unicode-width 0.1 - Unicode character width calculation (monospace alignment)

**macOS-Specific:**
- cocoa 0.26 - macOS/Cocoa API bindings for window effects
- objc 0.2 - Objective-C runtime interaction for vibrancy/glass effect

## Configuration

**Environment:**
- SHELL - Default shell selection (defaults to /bin/zsh)
- TERM - Terminal type (set to xterm-256color)
- COLORTERM - Color capability flag (set to truecolor for 24-bit color)
- LANG - Locale (set to en_US.UTF-8)
- TAURI_PLATFORM - Build target platform detection (windows/macos/linux)
- TAURI_DEBUG - Source map and minification control

**Build:**
- `tsconfig.json` - TypeScript compiler options (ES2020 target, strict mode)
- `vite.config.ts` - Vite build configuration with Tauri environment prefixes
- `src-tauri/Cargo.toml` - Rust dependencies and release optimization
- `tauri.conf.json` - Tauri application metadata and window configuration

## Platform Requirements

**Development:**
- Node.js with pnpm package manager
- Rust toolchain (1.70+)
- macOS development tools (for cocoa bindings)
- TypeScript 5.4.0+

**Production:**
- Tauri desktop application (macOS, Windows, Linux support)
- macOS minimum version: 10.15 (from tauri.conf.json)
- Transparent window support required for glass effect
- Device pixel ratio support for crisp rendering

---

*Stack analysis: 2026-01-24*
