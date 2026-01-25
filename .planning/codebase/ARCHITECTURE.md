# Architecture

**Analysis Date:** 2026-01-25

## Pattern Overview

**Overall:** Desktop Terminal Emulator with Split Frontend/Backend Architecture

**Key Characteristics:**
- Tauri desktop application (Rust backend + TypeScript/Canvas frontend)
- Monolithic Rust backend handling PTY, terminal parsing, and screen state
- Stateless frontend consuming updates via event-driven Channel API
- Canvas-based rendering with neon glow effects
- Dual-screen buffer support (primary + alternate) for TUI applications

## Layers

**Backend - PTY & Shell Management (`src-tauri/src/pty_manager.rs`):**
- Purpose: Spawn and manage pseudo-terminal processes, handle OS-level shell communication
- Location: `src-tauri/src/pty_manager.rs`
- Contains: PTY pair creation, reader thread, I/O handling
- Depends on: `portable_pty`, `crossbeam_channel`
- Used by: `Terminal` for raw input/output stream

**Backend - Terminal Parser & Emulator (`src-tauri/src/terminal.rs`):**
- Purpose: Parse ANSI escape sequences and apply state changes to screen
- Location: `src-tauri/src/terminal.rs`
- Contains: VTE parser integration, dual screen buffer management, escape sequence handling
- Depends on: `vte` crate, `Screen` layer
- Used by: `Commands` layer for processing PTY output

**Backend - Screen State (`src-tauri/src/screen.rs`):**
- Purpose: Maintain terminal grid, cursor position, cell styling, scrollback, and dirty tracking
- Location: `src-tauri/src/screen.rs`
- Contains: Cell grid, scrollback buffer management, row dirty-flag tracking, style state
- Depends on: `unicode_width`, `serde`
- Used by: `Terminal` for rendering state

**Backend - Commands/IPC (`src-tauri/src/commands.rs`):**
- Purpose: Expose Tauri command handlers for frontend communication
- Location: `src-tauri/src/commands.rs`
- Contains: Terminal instance management, request/response handlers, Channel setup
- Depends on: All backend layers
- Used by: Frontend via Tauri invoke API

**Frontend - Main Entry Point (`src/main.ts`):**
- Purpose: Initialize application, set up Tauri communication, manage terminal lifecycle
- Location: `src/main.ts`
- Contains: Terminal creation, stream Channel setup, window controls, keyboard handler setup
- Depends on: `TerminalRenderer`, `setupKeyboardHandler`, Tauri API
- Used by: HTML entry point

**Frontend - Renderer (`src/renderer.ts`):**
- Purpose: Pure canvas rendering with neon glow effects and scrollback viewport management
- Location: `src/renderer.ts`
- Contains: Canvas drawing, color mapping, glow animation, scrollback rendering, cursor management
- Depends on: Canvas API, requestAnimationFrame
- Used by: Main for screen updates

**Frontend - Keyboard Handler (`src/keyboard.ts`):**
- Purpose: Translate keyboard events and paste events into terminal escape sequences
- Location: `src/keyboard.ts`
- Contains: Key event translation, modifier handling, bracketed paste mode support
- Depends on: DOM events
- Used by: Main for input capture

## Data Flow

**Terminal Output Stream (Event-Driven):**

1. PTY reader thread in `PtyManager` reads 8KB chunks from shell
2. Data sent via `crossbeam_channel` to `Terminal::process()`
3. `Terminal` parses bytes through `vte::Parser`, applies changes to active `Screen`
4. `Screen` marks modified rows as dirty and accumulates scrollback
5. `Commands::stream_terminal()` receives from channel, collects dirty rows + new scrollback
6. Backend sends `TerminalOutput` through `Channel<TerminalOutput>` to frontend
7. Frontend receives via `streamChannel.onmessage`, passes to `TerminalRenderer`
8. Renderer updates internal grid and re-paints dirty rows on canvas

**Keyboard Input (Synchronous):**

1. User presses key
2. `keyboard.ts::translateKeyEvent()` converts to escape sequence string
3. Frontend calls `invoke('write_to_terminal', { id, data })`
4. Backend `write_to_terminal` command writes bytes to PTY via `PtyManager::write()`
5. Shell reads input, produces output
6. Loop back to step 1 in Terminal Output Stream

**State Management:**

- **Backend State:** Immutable during processing. Updates are read-only from `Screen`. Dirty tracking ensures only changed rows are sent.
- **Frontend State:** Minimal. Only stores current grid cells in renderer, scroll position, cursor position. Updated each time `applyUpdate()` is called.
- **No bidirectional sync:** Frontend never modifies backend state. All state mutations originate from shell output.

## Key Abstractions

**Screen Buffer (Primary/Alternate):**
- Purpose: Dual screen model matching VT100 standards (for vim, tmux, etc.)
- Examples: `src-tauri/src/screen.rs::Screen` struct with `primary_screen` and `alternate_screen`
- Pattern: Active buffer accessed via `active_screen()`, switches via `enter_alternate_screen()`

**Cell & CellStyle:**
- Purpose: Represents a single character cell with complete styling (color, bold, underline, etc.)
- Examples: `src-tauri/src/screen.rs::Cell` and `CellStyle`
- Pattern: Immutable after creation, serialized to frontend for rendering

**VTE Parser Integration:**
- Purpose: Parse arbitrary byte stream into structured escape sequences
- Examples: `vte::Parser::new()` in `src-tauri/src/terminal.rs`, `Perform` trait for handling sequences
- Pattern: Streaming parser - accepts bytes incrementally via `parser.advance(&mut performer, bytes)`

**Dirty Row Tracking:**
- Purpose: Optimize updates by only sending changed rows to frontend
- Examples: `src-tauri/src/screen.rs::Screen::dirty_rows`, `take_dirty_rows()`
- Pattern: Boolean vector marking which rows changed. Taken after each process() call, reset on read.

**Scrollback Management:**
- Purpose: Preserve terminal history when lines scroll off top of screen
- Examples: `src-tauri/src/screen.rs::Screen::scrollback`, `take_new_scrollback()`
- Pattern: Circular buffer capped at 10,000 lines. Trimmed on overflow. Separate from live screen.

**Channel-Based Streaming:**
- Purpose: Event-driven updates instead of polling
- Examples: `Channel<TerminalOutput>` in Tauri, `crossbeam_channel` for PTY I/O
- Pattern: Fire-and-forget. Backend sends when updates exist, frontend receives asynchronously.

## Entry Points

**Desktop Application Launch:**
- Location: `src-tauri/src/main.rs`
- Triggers: User opens app
- Responsibilities: Call `lib::run()` to initialize Tauri builder

**Tauri App Initialization:**
- Location: `src-tauri/src/lib.rs`
- Triggers: Desktop app startup
- Responsibilities: Initialize logging, register commands, set up plugins (shell, liquid glass), start event loop

**Frontend Initialization:**
- Location: `src/main.ts::DOMContentLoaded`
- Triggers: HTML loaded in WebView
- Responsibilities: Apply liquid glass effect, set up window controls, create terminal, start streaming

**Terminal Creation:**
- Location: `src/main.ts::initTerminal()`
- Triggers: Frontend initialization
- Responsibilities: Call `create_terminal` command (spawns PTY + terminal emulator), initialize renderer

**Update Stream:**
- Location: `src/main.ts::startTerminalStream()`
- Triggers: Terminal created successfully
- Responsibilities: Set up Channel listener, start receiving `TerminalOutput` events

## Error Handling

**Strategy:** Typed errors with string messages. Frontend logs errors, continues operation.

**Patterns:**

- **PTY Errors** (`src-tauri/src/pty_manager.rs`): `PtyError::OpenFailed`, `SpawnFailed`, `WriteFailed` - propagate to command layer
- **Command Layer** (`src-tauri/src/commands.rs`): Convert all errors to `TerminalError` with message string, return `Result<T, TerminalError>`
- **Frontend Errors** (`src/main.ts`): Wrapped in try/catch, logged to console, user continues (no crash)
- **Channel Errors**: Stream termination checked via `output.send().is_err()` (silent disconnection)

## Cross-Cutting Concerns

**Logging:** Configured via `tracing` crate with `EnvFilter` (set via `RUST_LOG` env var). Default logs to stderr.

**Validation:** Minimal. PTY size validated in `PtyManager::new()`. Screen resize bounds checked. No UI validation layer.

**Authentication:** None. Single-user local PTY. No auth needed.

**Clipboard:** Paste support via DOM `paste` event with bracketed paste mode awareness (`keyboard.ts::setupKeyboardHandler`).

**Window Management:** OS-level via Tauri window API in `main.ts::setupWindowControls()` (minimize, maximize, close).

**Device Scaling:** High-DPI support via `devicePixelRatio` in renderer - canvas scaled internally, CSS size separate.

---

*Architecture analysis: 2026-01-25*
