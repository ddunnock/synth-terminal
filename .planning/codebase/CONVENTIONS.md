# Coding Conventions

**Analysis Date:** 2026-01-25

## Naming Patterns

**Files:**
- TypeScript files: lowercase with hyphens (e.g., `keyboard.ts`, `renderer.ts`, `main.ts`)
- Rust files: snake_case (e.g., `pty_manager.rs`, `screen.rs`, `terminal.rs`)
- CSS files: lowercase (e.g., `styles.css`)

**Functions:**
- TypeScript: camelCase (e.g., `calculateDimensions`, `initTerminal`, `handleResize`, `setupKeyboardHandler`, `translateKeyEvent`)
- Rust: snake_case (e.g., `create_terminal`, `write_to_terminal`, `resize_terminal`, `stream_terminal`, `get_full_state`)
- Private functions/methods: prefixed with underscore (e.g., `_startGlowAnimation`, `_setupScrollHandler`)

**Variables:**
- TypeScript: camelCase (e.g., `terminalId`, `streamChannel`, `cursorX`, `glowPhase`)
- Rust: snake_case (e.g., `cols`, `rows`, `cursor_x`, `cursor_y`, `bracketed_paste_mode`)
- Constants: UPPER_SNAKE_CASE in both (e.g., `MAX_SCROLLBACK` in TypeScript as `maxScrollback` property)

**Types:**
- TypeScript interfaces: PascalCase (e.g., `Cell`, `CellStyle`, `ScreenState`, `ScreenUpdate`, `TerminalOutput`)
- Rust structs: PascalCase (e.g., `Terminal`, `Screen`, `Cell`, `CellStyle`, `Color`)
- Rust enums: PascalCase variants (e.g., `Named`, `Indexed`, `Rgb` in Color enum)

**Classes:**
- PascalCase (e.g., `TerminalRenderer`)
- Private properties: `private` keyword with camelCase (e.g., `private canvas`, `private ctx`, `private cols`)

## Code Style

**Formatting:**
- TypeScript/JavaScript: No explicit formatter configured in package.json (no Prettier/ESLint)
- Line length: Adheres to ~80-100 character lines in comments and code
- Indentation: 2 spaces (standard TypeScript/JavaScript convention)
- No semicolons enforced, but present in existing code

**Linting:**
- TypeScript strict mode enabled in `tsconfig.json`:
  - `"strict": true` - All strict type checking options enabled
  - `"noUnusedLocals": true` - Error on unused local variables
  - `"noUnusedParameters": true` - Error on unused function parameters
  - `"noFallthroughCasesInSwitch": true` - Error on switch fallthrough

**Rust:**
- Standard Rust conventions (snake_case for functions/variables, PascalCase for types)
- Module documentation with `//!` style comments for module-level docs
- Doc comments with `///` for public items

## Import Organization

**Order (TypeScript):**
1. CSS imports (e.g., `import './styles.css'`)
2. External library imports (e.g., `@tauri-apps/api`, `tauri-plugin-liquid-glass-api`)
3. Internal module imports (e.g., `from './renderer'`, `from './keyboard'`)
4. Type imports (e.g., `import type { Cell, Color } from './main'`)

**Examples from codebase:**
```typescript
// main.ts order
import './styles.css';
import { invoke, Channel } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { setLiquidGlassEffect } from 'tauri-plugin-liquid-glass-api';
import { TerminalRenderer } from './renderer';
import { setupKeyboardHandler, setBracketedPasteMode } from './keyboard';
```

```typescript
// renderer.ts - type import separated
import type { Cell, Color, NamedColor, ScreenState, ScreenUpdate } from './main';
```

**Path Aliases:**
- No path aliases configured; relative imports used throughout

## Error Handling

**Patterns:**
- TypeScript async operations use try/catch blocks:
  ```typescript
  try {
    const response = await invoke<CreateTerminalResponse>('create_terminal', { cols, rows });
    // success handling
  } catch (error) {
    console.error('Failed to create terminal:', error);
  }
  ```

- Null/undefined checks before operations:
  ```typescript
  if (terminalId === null || renderer === null) return;
  if (!this.cursorElement) return;
  ```

- Result pattern in Rust (no exceptions):
  ```rust
  pub fn new(cols: u16, rows: u16) -> Result<Self, PtyError>
  ```

## Logging

**Framework:** `console` methods in TypeScript

**Patterns:**
- `console.log()` for informational messages: `console.log('Terminal initialized:', terminalId)`
- `console.error()` for error messages: `console.error('Failed to create terminal:', error)`
- `console.warn()` for warnings: `console.warn('Liquid glass not available:', error)`

**Rust:**
- Uses `tracing_subscriber` with `tracing` crate for structured logging
- Initialized in `lib.rs`: `tracing_subscriber::registry()...init()`
- Log level controlled via `EnvFilter::from_default_env()`

## Comments

**When to Comment:**
- Explain "why" not "what" - code should be self-documenting
- Complex calculations or non-obvious logic (e.g., terminal dimension calculations)
- Design decisions and architecture notes (e.g., multi-pass canvas rendering, dual screen buffers)
- External references and standards (e.g., VT100 escape sequences, ANSI standards)
- Implementation notes for future maintainers (e.g., "workaround for X reason")

**Examples:**
```typescript
// Character size must match renderer (13px font = ~8px wide, 18px line height)
const charWidth = 8;

// Account for container padding (24px) and internal glow padding (40px = 20px each side)
const cols = Math.floor((rect.width - 24 - 40) / charWidth);

// Note: macOS dims vibrancy when window loses focus - this is expected behavior
```

**JSDoc/TSDoc:**
- Used for module-level documentation and complex functions
- Example from `renderer.ts`:
  ```typescript
  /**
   * Draw text with neon glow effect
   * Uses shadow-only approach to keep text crisp
   */
  private drawGlowText(...)
  ```

- Rust style with `//!` for module docs and `///` for items:
  ```rust
  //! Terminal emulator - VT parser integration
  //!
  //! Parses ANSI escape sequences and updates the screen buffer.

  /// Process input bytes from PTY
  pub fn process(&mut self, bytes: &[u8]) {
  ```

## Function Design

**Size:**
- Functions kept relatively small and focused
- Largest functions: ~50 lines for complex rendering logic (`render()`, `drawGlowText()`)
- Typical helper functions: 5-20 lines

**Parameters:**
- TypeScript: Use destructured objects for multiple parameters:
  ```typescript
  function calculateDimensions(): { cols: number; rows: number }
  ```

- Rust: Type annotations required, parameters are explicit:
  ```rust
  pub async fn create_terminal(
    state: State<'_, AppState>,
    cols: u16,
    rows: u16,
  ) -> Result<CreateTerminalResponse, TerminalError>
  ```

**Return Values:**
- TypeScript: Explicit return types in async contexts:
  ```typescript
  async function initTerminal() { }
  function calculateDimensions(): { cols: number; rows: number } { }
  ```

- Rust: Explicit Result/Option types:
  ```rust
  pub fn new(cols: u16, rows: u16) -> Result<Self, PtyError>
  pub fn screen(&self) -> &Screen
  ```

## Module Design

**Exports:**
- TypeScript: Use named exports and explicit export statements:
  ```typescript
  export class TerminalRenderer { }
  export function setupKeyboardHandler(onInput: InputCallback) { }
  export type { Cell, CellStyle, Color, NamedColor, ScreenState, ScreenUpdate };
  ```

- Rust: Public items marked with `pub`, Re-exports in `lib.rs`:
  ```rust
  pub use pty_manager::PtyManager;
  pub use terminal::Terminal;
  pub use screen::{Screen, Cell, CellStyle};
  ```

**Barrel Files:**
- `lib.rs` acts as main barrel file, re-exporting key types and modules
- No barrel files in TypeScript src directory; direct imports from modules

**Module Organization:**
- One class/struct per file (TypeScript: `TerminalRenderer` in `renderer.ts`)
- Related utilities in single file (TypeScript: keyboard handling and paste mode in `keyboard.ts`)
- Rust modules separated by concern: `terminal.rs`, `screen.rs`, `pty_manager.rs`, `commands.rs`

## Type System

**TypeScript:**
- Strict mode enforced (no implicit `any`)
- Union types used for discriminated unions: `type Color = | { Named: NamedColor } | { Indexed: number } | { Rgb: [number, number, number] }`
- Type aliases for complex types: `type NamedColor = 'Black' | 'Red' | ... | 'Background'`
- Interface keyword for object shapes that may be implemented

**Rust:**
- Enums for discriminated unions: `pub enum Color { Named(NamedColor), Indexed(u8), Rgb(u8, u8, u8) }`
- Structs for complex data with named fields
- Pattern matching for working with enums and Options/Results

## Property Access

**TypeScript Classes:**
- Properties declared as `private` before initialization:
  ```typescript
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private cols: number;
  ```

- Properties with initial values:
  ```typescript
  private dpr: number;
  private flickerOff: boolean = false;
  private animationId: number | null = null;
  ```

**Rust:**
- Fields public when needed by commands: `pub id: u32`, `pub message: String`
- Private fields for internal state: `cols: usize`, `cells: Vec<Vec<Cell>>`
- Getters/methods for controlled access: `pub fn screen(&self) -> &Screen`

---

*Convention analysis: 2026-01-25*
