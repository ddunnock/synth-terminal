# Codebase Structure

**Analysis Date:** 2026-01-24

## Directory Layout

```
synthwave-terminal/
├── index.html                 # HTML entry point with app shell
├── package.json              # Frontend dependencies (TypeScript, Vite)
├── tsconfig.json             # TypeScript configuration
├── vite.config.ts            # Vite build configuration
├── src/                       # Frontend TypeScript source
│   ├── main.ts              # Main entry point, terminal init, update loop
│   ├── renderer.ts          # Canvas + DOM rendering engine
│   ├── keyboard.ts          # Keyboard event translation
│   └── styles.css           # Synthwave styling with glow effects
├── src-tauri/                # Tauri backend (Rust)
│   ├── Cargo.toml           # Rust dependencies
│   ├── tauri.conf.json      # Tauri app configuration
│   ├── src/
│   │   ├── main.rs          # Tauri app entry point
│   │   ├── lib.rs           # Tauri builder setup and vibrancy
│   │   ├── commands.rs      # Tauri IPC command handlers
│   │   ├── terminal.rs      # VT parser + emulator state machine
│   │   ├── pty_manager.rs   # PTY creation and I/O management
│   │   └── screen.rs        # Terminal grid buffer with dirty tracking
│   ├── icons/               # App icons for different platforms
│   └── gen/                  # Generated Tauri files (ignore)
└── .planning/
    └── codebase/             # This analysis (ARCHITECTURE.md, STRUCTURE.md, etc.)
```

## Directory Purposes

**`src/` - Frontend (TypeScript):**
- Purpose: User interface, keyboard input handling, screen rendering
- Contains: Application logic running in Tauri WebView
- Key files: `main.ts` (orchestration), `renderer.ts` (visual output), `keyboard.ts` (input)
- Compiled by: Vite to dist/ for inclusion in final app

**`src-tauri/src/` - Backend (Rust):**
- Purpose: Terminal emulation, PTY management, ANSI parsing, system integration
- Contains: High-performance core logic, shell integration, OS-level APIs
- Key files: `terminal.rs` (parser), `screen.rs` (grid), `pty_manager.rs` (process I/O)
- Compiled by: Cargo to native executable

**`src-tauri/icons/` - Application Branding:**
- Purpose: Platform-specific application icons
- Contains: Icon files for macOS, Windows, Linux (multiple resolutions)
- Role: Used by OS for window chrome and dock/taskbar

## Key File Locations

**Entry Points:**

- `index.html` - Initial HTML structure, loads Vite bundle
- `src/main.ts` - TypeScript application entry point (runs on DOMContentLoaded)
- `src-tauri/src/main.rs` - Rust binary entry point (delegates to lib.rs)
- `src-tauri/src/lib.rs` - Tauri builder initialization

**Configuration:**

- `package.json` - Frontend project metadata and dependencies
- `tsconfig.json` - TypeScript compilation settings (strict mode enabled)
- `vite.config.ts` - Frontend build configuration (dev server, build output)
- `src-tauri/Cargo.toml` - Rust dependencies (portable_pty, vte, tauri, etc.)
- `src-tauri/tauri.conf.json` - Tauri app metadata (name, window size, etc.)

**Core Logic:**

- `src-tauri/src/pty_manager.rs` - PTY spawn, keyboard input write, output read
- `src-tauri/src/terminal.rs` - VT escape sequence parser, emulator state
- `src-tauri/src/screen.rs` - Grid buffer, cursor, styling, dirty tracking
- `src-tauri/src/commands.rs` - Tauri command handlers (IPC interface)

**UI & Styling:**

- `src/styles.css` - Synthwave theme colors, glow effects, layout
- `src/renderer.ts` - Canvas rendering and DOM overlay for text
- `src/keyboard.ts` - Keyboard event translation table

**Testing:**

- Not detected - no test files in repository

## Naming Conventions

**Files:**

- TypeScript: snake_case (e.g., `main.ts`, `keyboard.ts`, `pty_manager.rs`)
- Rust: snake_case modules (e.g., `terminal.rs`, `screen.rs`)
- CSS: kebab-case classes (e.g., `.cell-bold`, `.glow-keyword`)
- HTML: kebab-case IDs (e.g., `#terminal-container`, `#titlebar`)

**Directories:**

- Lowercase with hyphens: `src-tauri` (Tauri convention)
- Standard names: `src`, `icons` (project structure)

**TypeScript Classes:**

- PascalCase: `TerminalRenderer`, `KeyboardHandler` (not a class, but function)

**Rust Structs & Enums:**

- PascalCase: `Terminal`, `Screen`, `PtyManager`, `Cell`, `CellStyle`
- Enums: `Color`, `NamedColor`, `PtyError`

**Functions/Methods:**

- snake_case: `write_to_terminal()`, `get_screen_update()`, `render_full_screen()`

**CSS Variables:**

- kebab-case: `--neon-pink`, `--glow-md`, `--font-family`

## Where to Add New Code

**New Feature (Terminal Functionality):**
- Backend emulation: `src-tauri/src/terminal.rs` - Add CSI/escape sequence handler
- Screen buffer operation: `src-tauri/src/screen.rs` - Add method (e.g., `insert_line()`)
- PTY interaction: `src-tauri/src/pty_manager.rs` - If requires new I/O handling
- Frontend rendering: `src/renderer.ts` - If requires visual changes
- Tests: No existing test structure (would go in `src/__tests__/` or `tests/` directories)

**New Component/UI Element:**
- HTML structure: `index.html` - Add element with kebab-case ID
- Styling: `src/styles.css` - Add CSS class and rules
- JavaScript handling: `src/main.ts` - Add event listener or state management
- Follow synthwave color palette from `:root` variables

**New Tauri Command:**
- Handler: `src-tauri/src/commands.rs` - Add `#[tauri::command]` function
- Register: `src-tauri/src/lib.rs` - Add to `invoke_handler!` macro
- Frontend call: `src/main.ts` - Add `invoke()` call with type safety

**Utilities (Shared Helpers):**
- TypeScript helpers: Create in `src/` with appropriate name (e.g., `src/utils.ts`)
- Rust helpers: Add module to `src-tauri/src/` or extend existing module
- Import/export: Use standard ES modules for TS, crate visibility for Rust

**New Styling:**
- Global/theme: `src/styles.css` - Add to root selectors or new section
- Component-specific: Add near related selector (e.g., glow effects grouped)
- Color constants: Define in `:root`, reuse via `var(--name)`

## Special Directories

**`src-tauri/target/`:**
- Purpose: Rust build artifacts (debug/release)
- Generated: Yes
- Committed: No (in .gitignore)
- Clean: Run `cargo clean` to remove

**`src-tauri/gen/`:**
- Purpose: Generated Tauri type definitions and schemas
- Generated: Yes (by Tauri during build)
- Committed: No (in .gitignore)
- Purpose: Provides TypeScript types for Rust commands

**`.planning/codebase/`:**
- Purpose: Analysis documents for development reference
- Generated: Yes (by gsd-map-codebase agent)
- Committed: Typically yes (helps team understanding)
- Contents: ARCHITECTURE.md, STRUCTURE.md, etc.

## Project Structure Summary

| Layer | Technology | Entry | Purpose |
|-------|-----------|-------|---------|
| Frontend | TypeScript + Vite | `src/main.ts` | UI, keyboard, rendering |
| Backend | Rust + Tauri | `src-tauri/src/lib.rs` | Terminal emulation, PTY |
| IPC Bridge | Tauri Commands | `src-tauri/src/commands.rs` | Frontend-backend communication |
| UI Shell | HTML + CSS | `index.html` | Window structure, theme |
| Package Mgmt | npm + Cargo | `package.json` + `Cargo.toml` | Dependencies, build config |

---

*Structure analysis: 2026-01-24*
