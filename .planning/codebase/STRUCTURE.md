# Codebase Structure

**Analysis Date:** 2026-01-25

## Directory Layout

```
synthwave-terminal/
├── index.html                    # HTML entry point (Tauri WebView container)
├── package.json                  # Frontend dependencies & scripts
├── pnpm-lock.yaml                # Frontend lockfile
├── tsconfig.json                 # TypeScript compiler config
├── vite.config.ts                # Frontend build config
├── README.md                      # Project documentation
├── src/                           # Frontend TypeScript sources
│   ├── main.ts                   # App initialization & lifecycle
│   ├── renderer.ts               # Canvas rendering engine
│   ├── keyboard.ts               # Input event handling
│   └── styles.css                # Styling (glow effects, layout)
├── src-tauri/                     # Tauri desktop app (Rust backend)
│   ├── Cargo.toml                # Rust dependencies & config
│   ├── Cargo.lock                # Rust lockfile
│   ├── tauri.conf.json           # Tauri window & build config
│   ├── build.rs                  # Build script
│   ├── src/                       # Rust source
│   │   ├── main.rs               # Tauri app entry point
│   │   ├── lib.rs                # Library init & command registration
│   │   ├── commands.rs           # Tauri IPC command handlers
│   │   ├── terminal.rs           # VTE parser & screen buffer orchestration
│   │   ├── screen.rs             # Screen grid state & dirty tracking
│   │   └── pty_manager.rs        # PTY spawning & I/O management
│   ├── gen/                       # Generated files (Tauri schema, ignore)
│   ├── icons/                     # App icons (PNG, ICNS, ICO)
│   └── capabilities/              # Tauri permission configs
├── dist/                          # Built frontend (generated)
├── node_modules/                  # Frontend dependencies (generated)
└── .planning/                     # Planning & analysis docs
```

## Directory Purposes

**`src/`**
- Purpose: Frontend TypeScript source code
- Contains: Application initialization, terminal rendering, keyboard input handling, styling
- Key files: `main.ts` (entry), `renderer.ts` (drawing), `keyboard.ts` (input)

**`src-tauri/`**
- Purpose: Rust backend (Tauri app framework)
- Contains: PTY management, terminal emulation, state management, IPC commands
- Key files: `lib.rs` (backend init), `terminal.rs` (parsing), `screen.rs` (state)

**`src-tauri/src/`**
- Purpose: All Rust source code
- Contains: Six modules handling PTY, parsing, screen state, and IPC
- Key files: `main.rs` (entry point), `commands.rs` (IPC handlers)

**`src-tauri/icons/`**
- Purpose: Application icons for bundling
- Contains: PNG (Linux), ICNS (macOS), ICO (Windows) at various sizes
- Generated: No (committed source)

**`dist/`**
- Purpose: Compiled frontend (JavaScript bundle)
- Generated: Yes (via `pnpm build` → Vite)
- Committed: No (in .gitignore)

**`node_modules/`**
- Purpose: Frontend npm dependencies
- Generated: Yes (via `pnpm install`)
- Committed: No (in .gitignore)

## Key File Locations

**Entry Points:**

- `index.html` - HTML template loaded by Tauri WebView. Contains canvas element and script tag.
- `src/main.ts` - Frontend initialization. Called via `<script type="module">`. Orchestrates app startup.
- `src-tauri/src/main.rs` - Rust binary entry point. Calls `lib::run()`.
- `src-tauri/src/lib.rs` - Backend library init. Builds Tauri app, registers commands, starts event loop.

**Configuration:**

- `tsconfig.json` - TypeScript target ES2020, strict mode, no unused variables/parameters
- `vite.config.ts` - Vite dev server (port 5173), build targets (safari13 for macOS, chrome105 for Windows)
- `package.json` - Frontend scripts: `dev` (vite dev), `build` (tsc + vite), `tauri:dev`, `tauri:build`
- `src-tauri/Cargo.toml` - Rust dependencies: tauri 2.9.5, vte 0.15, portable-pty 0.9, tokio 1.49
- `src-tauri/tauri.conf.json` - Window size 900x600, transparent + no decorations, macOS private API enabled

**Core Logic:**

- `src-tauri/src/pty_manager.rs` - Spawns shell via `portable_pty`, reader thread sends output via `crossbeam_channel`
- `src-tauri/src/terminal.rs` - VTE parser loop, dual screen buffers (primary + alternate), applies escape sequences
- `src-tauri/src/screen.rs` - Grid of Cells, dirty row tracking, scrollback buffer, cursor position/visibility
- `src/renderer.ts` - Canvas 2D drawing, neon glow via shadowBlur, scrollback viewport, animation loop
- `src/keyboard.ts` - KeyboardEvent → escape sequence translation, bracketed paste mode support

**Testing:**

- None found. No test files (`*.test.ts`, `*.spec.ts`, `*.test.rs`, `*.spec.rs`) in repository.

## Naming Conventions

**Files:**

- **Rust modules:** Lowercase with underscores: `pty_manager.rs`, `screen.rs`
- **TypeScript:** Lowercase with dots for classification: `main.ts`, `renderer.ts`, `keyboard.ts`, `styles.css`
- **HTML:** Root element: `index.html`
- **Config:** UPPERCASE with dots: `Cargo.toml`, `tsconfig.json`, `vite.config.ts`, `tauri.conf.json`

**Directories:**

- **Source:** Lowercase, plural for collections: `src/`, `src-tauri/src/`
- **Generated:** Plural or descriptive: `dist/`, `gen/`, `node_modules/`, `icons/`, `capabilities/`

**Functions & Methods:**

- **Rust (backend):** snake_case: `create_terminal()`, `write_to_terminal()`, `read_loop()`, `active_screen_mut()`
- **TypeScript (frontend):** camelCase: `calculateDimensions()`, `initTerminal()`, `startTerminalStream()`, `translateKeyEvent()`

**Types & Classes:**

- **Rust (backend):** PascalCase: `Terminal`, `Screen`, `PtyManager`, `TerminalOutput`, `CellStyle`
- **TypeScript (frontend):** PascalCase: `TerminalRenderer`, `Cell`, `CellStyle`, `Color`, `ScreenState`

**Constants:**

- **Rust:** UPPERCASE: `DEFAULT_SCROLLBACK_SIZE` (inferred, not found in code)
- **TypeScript:** UPPERCASE or camelCase (in objects): `COLORS`, `GLOW_COLORS`

## Where to Add New Code

**New Feature (Backend - Terminal Emulation):**
- Primary code: `src-tauri/src/terminal.rs` - Add new `Perform` handler method in `TerminalPerformer`
- Supporting state: `src-tauri/src/screen.rs` - Add new fields/methods to `Screen` if needed
- Expose to frontend: `src-tauri/src/commands.rs` - Add field to `TerminalOutput` if new state must reach UI

**New Feature (Frontend - Rendering):**
- Primary code: `src/renderer.ts` - Add new drawing method to `TerminalRenderer` class
- Styling: `src/styles.css` - Add CSS for new UI elements
- Glow effects: `renderer.ts::drawGlowText()` handles all text rendering

**New Feature (Keyboard/Input):**
- Primary code: `src/keyboard.ts::translateKeyEvent()` - Add new key binding logic
- State: `src/main.ts` - Add new global variable if needed to track new input mode

**New Command (IPC):**
- Backend: `src-tauri/src/commands.rs` - Define new async function with `#[tauri::command]` attribute
- Frontend: `src/main.ts` - Call via `invoke('command_name', { params })`
- Register: `src-tauri/src/lib.rs` - Add to `invoke_handler!(tauri::generate_handler![...])`

**New Tauri Plugin:**
- Declare: `src-tauri/Cargo.toml` - Add dependency: `tauri-plugin-xxx = "x.y.z"`
- Initialize: `src-tauri/src/lib.rs` - Add `.plugin(tauri_plugin_xxx::init())` to builder
- Use: Any command or frontend code via plugin API

**Utilities & Helpers:**
- Shared color logic: `src/renderer.ts::colorToCSS()`, `getGlowColor()`, `getIndexedColor()`
- Escape sequence translation: `src/keyboard.ts::translateKeyEvent()`
- Escape sequence handling: `src-tauri/src/terminal.rs::TerminalPerformer` methods

## Special Directories

**`src-tauri/gen/`**
- Purpose: Tauri-generated code (Rust + TypeScript bindings)
- Generated: Yes (via `tauri build` or `tauri dev`)
- Committed: No (in .gitignore)

**`src-tauri/icons/`**
- Purpose: App icons for installers and desktop shortcuts
- Generated: No (manually added or designed)
- Committed: Yes (source icons)

**`src-tauri/capabilities/`**
- Purpose: Tauri security permission configs
- Contains: `default.json` - permissions for stable APIs
- Committed: Yes (configured)

**`dist/`**
- Purpose: Frontend build output
- Contents: Bundled JS, CSS, HTML from Vite
- Generated: Yes (`pnpm build`)
- Committed: No (.gitignore)

**`node_modules/`**
- Purpose: npm dependencies cache
- Generated: Yes (`pnpm install`)
- Committed: No (.gitignore)

---

*Structure analysis: 2026-01-25*
