# Architecture

**Analysis Date:** 2026-01-24

## Pattern Overview

**Overall:** Layered Desktop Application with Tauri IPC Bridge

**Key Characteristics:**
- Separation of concerns: Rust backend (low-level terminal/PTY management) and TypeScript frontend (rendering/UI)
- Real-time polling architecture with dirty-row optimization for efficient screen updates
- Canvas + DOM hybrid rendering for combining text performance with CSS glow effects
- Event-driven keyboard input pipeline translated to terminal escape sequences
- Stateful terminal emulation with VT parser integration

## Layers

**Backend (Rust) - Fast Core:**
- Location: `src-tauri/src/`
- Contains: PTY management, terminal emulation, screen buffer, ANSI parsing
- Depends on: `portable_pty`, `vte` parser crate, `parking_lot` synchronization
- Used by: Frontend via Tauri IPC commands

**Frontend (TypeScript) - Rendering & Input:**
- Location: `src/`
- Contains: DOM event handling, keyboard translation, canvas rendering, overlay text rendering
- Depends on: `@tauri-apps/api` for IPC communication
- Used by: Browser (Vite dev server), Tauri WebView in production

**IPC Bridge (Tauri Commands):**
- Location: `src-tauri/src/commands.rs`
- Exposes: `create_terminal`, `write_to_terminal`, `get_screen_update`, `resize_terminal`, `close_terminal`
- Communication: Bidirectional async/await with JSON serialization

**UI Chrome:**
- Location: `index.html`, `src/styles.css`
- Contains: Titlebar, terminal container, window controls
- Styling: Synthwave synthwave dark theme with CSS glow effects

## Data Flow

**Terminal Initialization:**

1. Frontend loads, calls `create_terminal(cols, rows)` via Tauri
2. Backend creates PTY with default shell (`$SHELL` or `/bin/zsh`)
3. Terminal emulator instance created with Screen buffer
4. Backend returns `CreateTerminalResponse` with terminal ID and initial screen state
5. Frontend renders initial state via `TerminalRenderer.renderFullScreen()`
6. Update loop starts polling for new data

**Input Pipeline:**

1. User presses key
2. `keyboard.ts` captures `keydown` event
3. `translateKeyEvent()` converts to terminal escape sequence or ASCII
4. Sends data to backend via `write_to_terminal(id, data)`
5. Backend writes bytes to PTY stdin
6. Shell processes input and outputs to PTY stdout

**Output Pipeline:**

1. Frontend poll calls `get_screen_update(id)` (~60fps via `requestAnimationFrame`)
2. Backend reads all available PTY output (non-blocking `recv_all()`)
3. Output piped through VT parser which calls `Terminal.Perform` trait methods
4. Terminal state machine updates `Screen` buffer with parsed sequences
5. Dirty rows collected from screen buffer
6. Backend returns `ScreenUpdate` with only changed rows + cursor position
7. Frontend applies update via `renderer.applyUpdate()` - only re-renders dirty rows
8. Cursor DOM element repositioned

**State Management:**

- **Backend:** `AppState` holds `HashMap<u32, TerminalInstance>` - each terminal is independent
- **Frontend:** Global state in `main.ts`: `terminalId`, `renderer`, `updateInterval`
- **Synchronization:** Parking lot `Mutex` for thread-safe access on backend
- **Screen Buffer:** Dirty tracking vector prevents re-rendering unchanged content

## Key Abstractions

**TerminalRenderer (TypeScript):**
- Purpose: Bridge between terminal grid data and visual DOM/Canvas
- Examples: `src/renderer.ts`
- Pattern: Class-based singleton per window, manages canvas context and overlay
- Key methods:
  - `renderFullScreen(state)` - Full redraw on init or resize
  - `applyUpdate(update)` - Efficient incremental update
  - `render()` - Private method that does actual DOM manipulation
  - Color conversion and glow effect classification

**Terminal (Rust):**
- Purpose: ANSI/VT escape sequence parser and emulator state machine
- Examples: `src-tauri/src/terminal.rs`
- Pattern: Implements `vte::Perform` trait to react to parsed sequences
- Stateful: Maintains current style, intermediate sequences, screen reference
- Key sequences handled: Cursor movement (CSI), SGR (colors/bold), erase commands, window title

**Screen (Rust):**
- Purpose: Grid buffer with dirty tracking and cursor management
- Examples: `src-tauri/src/screen.rs`
- Pattern: 2D vector of `Cell` structs with metadata vectors for dirty rows and scrollback
- Key operations:
  - `write_char()` - Add character at cursor, auto-wrap/feed
  - `apply_escape_sequence()` - Process ANSI commands (move, color, erase)
  - `take_dirty_rows()` - Extract and clear dirty row tracking for efficient updates
  - Scrollback buffer (max 10,000 lines) for terminal history

**PtyManager (Rust):**
- Purpose: OS-level pseudo-terminal abstraction
- Examples: `src-tauri/src/pty_manager.rs`
- Pattern: Wraps `portable_pty` crate, owns reader thread and crossbeam channel
- Key responsibility: Background thread continuously reads PTY output into bounded channel
- Isolation: Each terminal instance has independent PTY, shell process

**KeyboardHandler (TypeScript):**
- Purpose: Keyboard event to terminal escape sequence translation
- Examples: `src/keyboard.ts`
- Pattern: Pure function-based with switch statements for key mapping
- Handles: Regular keys, arrow keys, function keys, control sequences, modifiers
- Special case: Meta/Cmd key combinations passed through OS (except paste)

## Entry Points

**Backend (Rust):**
- Location: `src-tauri/src/main.rs`
- Triggers: Application launch
- Responsibilities:
  - Initialize Tauri builder
  - Register Tauri command handlers
  - Apply macOS vibrancy effect
  - Setup logging with `tracing_subscriber`

**Frontend (TypeScript):**
- Location: `src/main.ts`
- Triggers: `DOMContentLoaded` event
- Responsibilities:
  - Setup window controls (minimize, maximize, close buttons)
  - Initialize terminal with `create_terminal` command
  - Start update polling loop
  - Setup keyboard and resize event listeners
  - Cleanup on page unload

**HTML Entry Point:**
- Location: `index.html`
- Contains: Canvas, overlay div, titlebar, and app container structure
- Script: Loads `/src/main.ts` as ES module

## Error Handling

**Strategy:** Two-tier error handling with Rust Result propagation and TypeScript console logging

**Patterns:**

**Backend (Rust):**
- Custom `PtyError` enum with `thiserror` derive for ergonomic error conversion
- Error types: `OpenFailed`, `SpawnFailed`, `CloneFailed`, `WriteFailed`, `ResizeFailed`
- Commands return `Result<T, TerminalError>` serialized to JSON
- Errors logged via `tracing::error!()` and propagated to frontend

**Frontend (TypeScript):**
- Terminal commands wrapped in try-catch blocks
- Errors logged to console: `console.error('Detailed context:', error)`
- No UI error dialogs currently - silent failures with console logging
- Fatal errors: Terminal initialization failure prevents interactive use
- Polling errors: Individual update failures don't crash loop (caught and logged)

## Cross-Cutting Concerns

**Logging:**
- Backend: `tracing` crate with `EnvFilter` from environment (RUST_LOG)
- Frontend: Browser console (`console.log`, `console.error`)
- Unhandled sequences: `tracing::trace!("Unhandled CSI: ...")` for debugging

**Validation:**
- Backend: PTY size bounds checked (min 80x24 from frontend calculation)
- Frontend: Terminal ID null-checks before operations
- Cursor bounds: Clamped to grid size on resize and move operations
- Cell grid resizing: Preserves existing content, fills new space with defaults

**Authentication:**
- Not applicable - desktop application, no authentication layer

**Resource Management:**
- PTY: Managed by `PtyManager`, reader thread runs until EOF
- WebView: Closed via `currentWindow.close()` in titlebar
- Memory: Screen scrollback limited to 10,000 lines
- Timers: Update loop uses `requestAnimationFrame` (browser managed)
- Cleanup: Window beforeunload cancels animation frame and closes terminal via IPC

**Keyboard Input:**
- Single focus target: `document.body` always receives focus
- Click anywhere in app returns focus to body
- Keyboard capture: `keydown` event listener intercepts all input
- Paste handling: Special handling for clipboard data via `paste` event

---

*Architecture analysis: 2026-01-24*
