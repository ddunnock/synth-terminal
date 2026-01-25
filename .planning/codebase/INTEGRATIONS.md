# External Integrations

**Analysis Date:** 2026-01-25

## APIs & External Services

**None configured**

This project has no external API integrations. All functionality is self-contained within the desktop application.

## Data Storage

**Databases:**
- Not applicable - no persistent data storage

**File Storage:**
- Local filesystem only
  - Shell home directory accessed via `dirs` crate (platform-specific paths)
  - No cloud storage integration

**Caching:**
- In-memory scrollback buffer only
  - Maximum 10,000 lines stored in `TerminalRenderer.scrollback` (`src/renderer.ts`)
  - No persistent caching

## Authentication & Identity

**Auth Provider:**
- None - desktop application with no authentication

**User Session:**
- Native system shell process
  - Shell selection: environment variable `SHELL`, defaults to `/bin/zsh`
  - No login/logout mechanism (uses system credentials)

## Monitoring & Observability

**Error Tracking:**
- None - no external error reporting

**Logs:**
- Rust tracing infrastructure via `tracing` and `tracing-subscriber` crates
  - Filtered by `RUST_LOG` environment variable
  - Output to stderr (no persistent log files)
- Browser console logging via `console.log()` / `console.error()`
- No log aggregation or external services

## CI/CD & Deployment

**Hosting:**
- None required - native application
- Distributed as `.dmg` (macOS disk image) or `.app` bundle
- No cloud deployment

**CI Pipeline:**
- Not detected in codebase

**Build Commands:**
```bash
pnpm dev        # Start Vite dev server + Tauri debug
pnpm build      # TypeScript + Vite build
pnpm tauri:dev  # Run Tauri app in development
pnpm tauri:build # Build native application bundle
```

## Environment Configuration

**Required env vars:**
- `SHELL` - Shell executable path (optional, defaults to `/bin/zsh`)
- `RUST_LOG` - Logging level (optional, defaults to no logging)

**Optional env vars (Vite/Tauri):**
- `VITE_` prefix - Vite environment variables
- `TAURI_` prefix - Tauri build configuration
  - `TAURI_DEBUG` - Enable debug builds
  - `TAURI_PLATFORM` - Target platform (windows/darwin/linux)

**Secrets location:**
- No secrets management implemented
- `tauri.conf.json` has `security.csp: null` (no content security policy)

## Webhooks & Callbacks

**Incoming:**
- None

**Outgoing:**
- None

## Operating System Integration

**macOS-specific:**
- Native PTY via `portable-pty` crate (uses system `openpty`)
- Vibrancy/glass effect via `tauri-plugin-liquid-glass` (Objective-C binding to macOS APIs)
- Window decoration control via `tauri-plugin-liquid-glass`
- Private API access enabled: `macos-private-api` feature in Tauri

**Shell Integration:**
- System shell spawning via `tauri-plugin-shell` and `portable-pty`
- Terminal emulation: VT100/xterm via `vte` crate (standard escape sequences)
- PTY resize signaling via `SIGWINCH`
- Bracketed paste mode support (CSI 200~ / CSI 201~)

## IPC & Process Communication

**Frontend-Backend:**
- Tauri command invocation: `@tauri-apps/api/core::invoke()`
- Bi-directional streaming via Tauri `Channel<TerminalOutput>`
  - Command: `stream_terminal` - streams screen updates from backend to frontend
  - Format: MessagePack binary (via `rmp-serde`) for performance
  - Asynchronous event-driven (no polling)

**Commands (RPC):**
- `create_terminal` - Create new PTY + terminal instance
- `write_to_terminal` - Send input (keyboard data) to shell
- `resize_terminal` - Handle window resize
- `stream_terminal` - Start update stream (bidirectional Channel)
- `close_terminal` - Clean up PTY and terminal instance
- `get_screen_update` - Fetch current screen state (not actively used, Channel API preferred)

**State Management:**
- Global `AppState` in Rust: `HashMap<u32, TerminalInstance>` managing all active terminals
  - Identified by numeric ID assigned per session
  - Thread-safe via `parking_lot::Mutex`

## Third-Party Integrations

**None**

No third-party services (Sentry, Datadog, Firebase, Auth0, etc.) are integrated.

---

*Integration audit: 2026-01-25*
