# Coding Conventions

**Analysis Date:** 2026-01-24

## Naming Patterns

**Files:**
- Kebab-case for TypeScript modules: `keyboard.ts`, `renderer.ts`, `main.ts`
- CSS files follow lowercase naming: `styles.css`
- Rust modules use snake_case: `pty_manager.rs`, `commands.rs`, `screen.rs`
- No index files currently used in TypeScript (flat structure)

**Functions:**
- camelCase for TypeScript functions: `calculateDimensions()`, `initTerminal()`, `setupKeyboardHandler()`, `escapeHtml()`
- camelCase for async functions: `handleResize()`, `pollUpdates()`, `createTerminal()`
- Utility functions prefixed with action verbs: `setup*`, `handle*`, `calculate*`, `render*`, `get*`, `write*`
- Private methods in classes use camelCase with leading underscore: `_renderFullScreen()`, `_createEmptyGrid()`, `_measureFont()`

**Variables:**
- camelCase for local variables and parameters: `terminalId`, `renderer`, `updateInterval`, `cols`, `rows`, `charWidth`, `charHeight`
- Global state variables explicitly declared: `let terminalId: number | null = null;`
- Loop counters use single letters: `x`, `y`, `i`
- Event parameters match handler pattern: `(event: KeyboardEvent)`, `(data: string)`, `(update: ScreenUpdate)`
- Color and style objects use descriptive names: `fgColor`, `bgColor`, `classes`, `rowHtml`, `rowDiv`

**Types:**
- PascalCase for interface names: `Cell`, `CellStyle`, `Color`, `NamedColor`, `ScreenState`, `ScreenUpdate`, `CreateTerminalResponse`, `AppState`
- Union types for discriminated variants: `Color = | { Named: NamedColor } | { Indexed: number } | { Rgb: [number, number, number] }`
- Type names reflect their purpose: `NamedColor`, `CellStyle`, `ScreenState`
- Interfaces document structure clearly with JSDoc comments above types

**Constants:**
- UPPERCASE for constants: `COLORS`, but inside objects use camelCase keys
- Color palette stored in UPPERCASE `COLORS` record with PascalCase keys matching type names
- CSS variables use kebab-case: `--bg-primary`, `--neon-pink`, `--glow-lg`
- Class names use kebab-case: `cell`, `cell-bold`, `glow-keyword`, `titlebar-btn`
- CSS class names are semantic, prefixed with intent: `glow-*` for effects, `cell-*` for cell styles, `titlebar-*` for title bar

## Code Style

**Formatting:**
- TypeScript config enforces strict mode with no unused variables (`"noUnusedLocals": true`, `"noUnusedParameters": true`)
- Target ES2020 with ESNext modules
- No formatter explicitly configured (Prettier not in use)
- Indentation appears to be 2 spaces based on source files
- Line length not enforced (vite.config.ts shows some long lines at ~90 chars)

**Linting:**
- No ESLint configuration present
- TypeScript compiler provides strictness: `"strict": true`
- No null assertion without context: `canvas.getContext('2d')!` used only when safe
- Fallthrough cases prevented: `"noFallthroughCasesInSwitch": true`

**Classes:**
- TypeScript class pattern used for `TerminalRenderer`
- Private fields declared with explicit types
- Constructor initializes all fields
- Methods organized: constructor, initialization, public methods, private methods
- No inheritance used (composition through injection)

## Import Organization

**Order:**
1. External library imports from packages: `import { invoke } from '@tauri-apps/api/core'`
2. Type/interface imports: `import type { Cell, CellStyle, Color, ... } from './main'`
3. Local module imports: `import { TerminalRenderer } from './renderer'`, `import { setupKeyboardHandler } from './keyboard'`
4. Constants and utilities: `const COLORS: Record<NamedColor, string> = { ... }`

**Path Aliases:**
- Relative imports only: `./main`, `./renderer`, `./keyboard`
- No path aliases configured in tsconfig.json
- Deep nesting not used (flat src directory structure)

**Export Patterns:**
- Named exports for functions: `export function setupKeyboardHandler(...)`
- Named exports for classes: `export class TerminalRenderer`
- Type exports explicit: `export type { Cell, CellStyle, Color, ... }`
- No default exports used

## Error Handling

**Patterns:**
- Try-catch blocks around async Tauri invocations: `try { ... } catch (error) { console.error(...) }`
- Error logging to console only: `console.error('Failed to create terminal:', error)`
- No custom error classes (errors logged as-is)
- Null checks before operations: `if (terminalId === null || renderer === null) return`
- Optional chaining for DOM queries: `document.querySelector('.titlebar-btn.close')?.addEventListener(...)`

**Null Safety:**
- Explicit null checks required before accessing potentially null values
- Non-null assertions (`!`) used only when guaranteed safe by context
- Functions return early on error/null conditions
- State checks (terminalId !== null) prevent operations on uninitialized state

## Logging

**Framework:** console methods (console.log, console.error)

**Patterns:**
- Info-level logs on successful initialization: `console.log('Terminal initialized:', terminalId)`
- Error-level logs on failures: `console.error('Failed to create terminal:', error)`
- No structured logging or log levels
- Limited logging - only critical events and errors

## Comments

**When to Comment:**
- File-level documentation at top of module: `/** * Synthwave Terminal - Main Entry Point */`
- Architecture notes in lib files: `//! Architecture: ...`
- Complex logic explained inline: `// Approximate character size (will be refined by renderer)`
- Why more than what: `// Aim for 60fps` explains intent

**JSDoc/TSDoc:**
- Function documentation above signatures in some cases
- Types documented with comment above: `// Types matching Rust structs`
- Not consistently applied across all functions
- No type annotations in comments (TypeScript provides types)

**Inline Comments:**
- Explain non-obvious calculations: `const charWidth = 8; // Approximate character size`
- Mark special values: `return '\x1b'; // Escape` for escape sequences
- Clarify platform-specific code: `#[cfg(target_os = "macos")]`

## Function Design

**Size:**
- Most functions 5-20 lines
- Long functions with clear structure: `render()` at 75 lines is clearly organized
- Functions have single responsibility
- Utility functions are focused (e.g., `colorToCSS`, `shouldGlow`, `translateKeyEvent`)

**Parameters:**
- No function overloading
- Type annotations required (TypeScript strict mode)
- Consistent ordering: event parameters first, then options/state
- Destructuring used in parameters: `const { key, ctrlKey, altKey, shiftKey, metaKey } = event`

**Return Values:**
- Explicit return types on public functions
- Async functions return Promise: `async function initTerminal()`
- Void functions for effects: `function setupWindowControls()`
- Functions return null to indicate no value: `ScreenUpdate | null`
- Early returns for guards: `if (terminalId === null) return`

## Module Design

**Exports:**
- Single class per file: `TerminalRenderer` from `renderer.ts`
- Setup functions exported: `setupKeyboardHandler` from `keyboard.ts`
- Types exported alongside implementations
- Constants exported implicitly (const is file-scoped)

**Barrel Files:**
- Not used in this codebase (flat structure)

**Dependency Direction:**
- main.ts imports renderer and keyboard (main depends on components)
- renderer imports types from main (types centralized)
- keyboard stands alone (no internal dependencies)
- No circular dependencies

**Initialization Pattern:**
- Setup functions called on DOMContentLoaded event
- Classes initialized in setup functions
- Global state declared at module level
- Event listeners attached after DOM ready

---

*Convention analysis: 2026-01-24*
