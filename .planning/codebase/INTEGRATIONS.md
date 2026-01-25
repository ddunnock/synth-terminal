# External Integrations

**Analysis Date:** 2026-01-24

## APIs & External Services

**System Integrations:**
- Platform Shell Environment - Spawns system shell process
  - Default: SHELL environment variable or /bin/zsh fallback
  - Capabilities: Full shell access, command execution, environment variables
  - Implementation: portable-pty spawns CommandBuilder with shell path

## Data Storage

**Databases:**
- Not used - This is a terminal emulator application

**File Storage:**
- Local filesystem only
  - Uses `dirs` crate for platform-specific config/cache locations
  - No network-based file storage

**Caching:**
- None - Real-time terminal rendering, no persistent caching

**Screen Buffer:**
- In-memory only
  - Scrollback buffer: configurable max_scrollback size
  - Dirty tracking: Efficient updates via dirty_rows vector
  - State: Held in AppState managed by Tauri

## Authentication & Identity

**Auth Provider:**
- None - Single-user desktop application
- Shell environment inherits user context from system
- No user/password authentication required

## Monitoring & Observability

**Error Tracking:**
- None detected

**Logs:**
- Structured logging via tracing crate
- Output: Console/stderr only
- Levels: trace, debug, info, warn, error
- Examples in codebase:
  - `tracing::error!("PTY read error: {}", e)` in `src-tauri/src/pty_manager.rs:79`
  - `tracing::trace!("Unhandled CSI: {:?} {:?} {}", ...)` in `src-tauri/src/terminal.rs:164`

## CI/CD & Deployment

**Hosting:**
- Desktop application (Tauri)
- Platforms: macOS, Windows, Linux (configurable via tauri.conf.json)
- Bundle targets: All platforms

**CI Pipeline:**
- Not detected in codebase

**Build Process:**
- Frontend: `pnpm build` → TypeScript compilation via tsc + Vite bundling
- Backend: Cargo build with release optimizations
- Pre-build: Frontend must be built before Tauri app packaging

## Environment Configuration

**Required env vars:**
- SHELL - System shell to spawn (optional, defaults to /bin/zsh)
- TAURI_PLATFORM - Build target (set by Tauri build system)
- TAURI_DEBUG - Debug mode flag (controls source maps and minification)

**Optional env vars:**
- RUST_LOG - Tracing/logging level control (via tracing-subscriber EnvFilter)

**Secrets location:**
- Not applicable - No API keys, credentials, or secrets in architecture
- Application operates within user's shell context and permissions

## Webhooks & Callbacks

**Incoming:**
- None

**Outgoing:**
- None

## Platform-Specific Integrations

**macOS:**
- Cocoa framework integration (`cocoa 0.26`, `objc 0.2`)
  - Uses `NSVisualEffectView` for glass/vibrancy blur effect
  - Transparent window (`setOpaque_(NO)`)
  - Ultra-dark material setting (NSVisualEffectMaterialUltraDark = 9)
  - Implementation: `src-tauri/src/lib.rs:66-97`

## IPC Communication

**Frontend ↔ Backend:**
- Tauri command-based communication (`@tauri-apps/api/core::invoke`)
- Serialization: Binary (MessagePack via rmp-serde) for performance
- Commands defined in `src-tauri/src/commands.rs`:
  - `create_terminal(cols: u16, rows: u16)` - Spawn PTY session
  - `write_to_terminal(id: u32, data: String)` - Send keyboard input
  - `resize_terminal(id: u32, cols: u16, rows: u16)` - Handle window resize
  - `get_screen_update(id: u32)` - Poll for screen changes (60fps)
  - `close_terminal(id: u32)` - Cleanup PTY session

**State Management:**
- AppState (in `src-tauri/src/commands.rs`) holds HashMap of TerminalInstance
- Mutex-protected for thread-safe access (parking_lot::Mutex)
- Terminal ID management for multi-tab support (ready for expansion)

## Window Management

**Window Control:**
- Tauri window API integration
- Window controls: Close, Minimize, Maximize
- Transparent window with custom titlebar
- Resize debouncing (100ms) on window resize events

---

*Integration audit: 2026-01-24*
