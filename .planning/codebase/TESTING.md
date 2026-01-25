# Testing Patterns

**Analysis Date:** 2026-01-24

## Test Framework

**Runner:**
- No test runner installed
- Not detected in dependencies or package.json

**Assertion Library:**
- Not detected

**Run Commands:**
```bash
# No test commands configured in package.json
# Current scripts: dev, build, preview, tauri
```

**Test Configuration Files:**
- jest.config.ts: Not present
- vitest.config.ts: Not present
- No test-related configuration in tsconfig.json

## Test File Organization

**Location:**
- No test files exist in codebase
- No `.test.ts` or `.spec.ts` files found

**Current Coverage:**
- Zero test files across entire TypeScript codebase
- No unit tests for rendering logic
- No integration tests for keyboard handling
- No tests for terminal state management

**Structure:**
- Would be co-located in same directory as source
- Naming convention would be `*.test.ts` based on industry standard
- Test organization not established yet

## Opportunities for Testing

**High-Value Test Candidates:**

**1. Keyboard Input Translation (`src/keyboard.ts`):**
- 147 lines, high complexity with many switch statements
- Should test: key event translations, escape sequences, modifier combinations
- Current risk: No test coverage for escape sequence generation
- Example areas:
  - `translateKeyEvent()` function has 50+ lines with complex logic
  - Function key mapping (F1-F12) to escape sequences
  - Control character generation (Ctrl+A to Ctrl+Z)
  - Arrow key translations with modifier combinations

**2. Color Rendering Logic (`src/renderer.ts`):**
- 298 lines with color transformation functions
- Should test: `colorToCSS()`, `getIndexedColor()`, `shouldGlow()`
- Current risk: Color palette transformation errors would be runtime errors
- Example functions:
  - `colorToCSS()` handles three color variants (Named, Indexed, Rgb)
  - `getIndexedColor()` handles 256-color palette conversion
  - `shouldGlow()` determines visual effects based on color properties

**3. Renderer Grid Management (`src/renderer.ts`):**
- `createEmptyGrid()` initialization logic
- `applyUpdate()` dirty row tracking and application
- Grid bounds checking: `if (rowIndex < this.cells.length)`

**4. Terminal Dimension Calculations (`src/main.ts`):**
- `calculateDimensions()` uses hardcoded character sizes
- Should test: various container dimensions
- Current risk: Dimension calculation errors could cause render issues

**5. State Management (`src/main.ts`):**
- Global state initialization and cleanup
- Window resize handling with debouncing
- Terminal lifecycle (create → update loop → close)

## Mock Patterns (If Testing Were Added)

**What to Mock:**
- DOM APIs: `document.getElementById()`, `document.querySelector()`
- Canvas API: `getContext('2d')`, canvas rendering calls
- Tauri invoke: `invoke<T>()` calls to backend
- Window API: `requestAnimationFrame()`, `setTimeout()`

**What NOT to Mock:**
- Core business logic: color transformations, key translations
- Type definitions and interfaces
- Constants and configuration values
- DOM manipulation helpers (separate from DOM queries)

**Mocking Strategy Pattern:**
```typescript
// Mock DOM elements
jest.mock('document', () => ({
  getElementById: jest.fn(),
  querySelector: jest.fn(),
  addEventListener: jest.fn(),
}));

// Mock Tauri
jest.mock('@tauri-apps/api/core', () => ({
  invoke: jest.fn().mockResolvedValue({...})
}));

// Test keyboard translation (no mocks needed)
const result = translateKeyEvent(mockKeyboardEvent);
```

## Test Priorities by Risk

**Critical (High Risk, No Tests):**
1. Keyboard event translation (`translateKeyEvent`) - Runtime interpretation of user input
2. Color palette conversion (`colorToCSS`, `getIndexedColor`) - Visual rendering correctness
3. Terminal resize operations - State synchronization between frontend and backend
4. Update application (`applyUpdate`) - Screen content correctness

**Important (Medium Risk):**
1. Dimension calculations - Layout correctness
2. Cursor positioning - User experience
3. Cell grid management - Memory efficiency and correctness
4. Event lifecycle - Proper cleanup and resource management

**Lower Priority:**
1. DOM styling classes application - CSS-driven, can be visually verified
2. Window control buttons - Platform-specific behavior
3. Title bar rendering - UI polish, not core functionality

## Manual Testing Guidance

**Current Testing Approach:**
- Manual/visual testing via dev server (`npm run dev`)
- Manual testing of keyboard input
- Manual testing of terminal output rendering
- Manual testing of resize behavior

**Key Manual Test Scenarios:**
1. Launch terminal, verify synthwave color palette renders correctly
2. Type text and verify keyboard events are transmitted
3. Test special keys (Escape, Arrow keys, Function keys, etc.)
4. Test modifier combinations (Ctrl+C, Alt+Enter, etc.)
5. Test paste from clipboard
6. Resize window and verify terminal reflow
7. Test window control buttons (minimize, maximize, close)

## Recommended Test Structure (If Implemented)

**Unit Tests:**
```typescript
// keyboard.ts - Test escape sequence generation
describe('translateKeyEvent', () => {
  it('translates regular characters', () => {
    const event = new KeyboardEvent('keydown', { key: 'a' });
    expect(translateKeyEvent(event)).toBe('a');
  });

  it('translates Ctrl+A to null character', () => {
    const event = new KeyboardEvent('keydown', {
      key: 'a', ctrlKey: true
    });
    expect(translateKeyEvent(event)).toBe('\x01');
  });

  it('handles F1 key', () => {
    const event = new KeyboardEvent('keydown', { key: 'F1' });
    expect(translateKeyEvent(event)).toBe('\x1bOP');
  });
});

// renderer.ts - Test color conversion
describe('colorToCSS', () => {
  it('converts named color to hex', () => {
    const color: Color = { Named: 'Red' };
    expect(colorToCSS(color)).toBe('#ff4678');
  });

  it('converts indexed color to rgb', () => {
    const color: Color = { Indexed: 1 }; // Red index
    expect(colorToCSS(color)).toBe('#ff4678');
  });

  it('converts RGB tuple to css', () => {
    const color: Color = { Rgb: [255, 0, 0] };
    expect(colorToCSS(color)).toBe('rgb(255, 0, 0)');
  });
});

// renderer.ts - Test glow detection
describe('shouldGlow', () => {
  it('glows for neon colors', () => {
    expect(shouldGlow({ Named: 'Red' })).toBe(true);
    expect(shouldGlow({ Named: 'Black' })).toBe(false);
  });

  it('glows for bright RGB colors', () => {
    expect(shouldGlow({ Rgb: [255, 100, 0] })).toBe(true);
    expect(shouldGlow({ Rgb: [50, 50, 50] })).toBe(false);
  });
});
```

**Integration Tests:**
```typescript
// Terminal initialization and update flow
describe('Terminal Update Loop', () => {
  it('initializes terminal and applies updates', async () => {
    // Mock Tauri invoke to simulate backend
    // Create terminal instance
    // Apply mock screen updates
    // Verify renderer state changes
  });

  it('handles resize and updates terminal dimensions', async () => {
    // Initialize terminal
    // Trigger resize event
    // Verify backend and frontend state sync
  });
});
```

## Coverage Gaps

**Untested Areas:**
- `TerminalRenderer.render()` - Main rendering loop (75 lines, complex DOM manipulation)
- `setupKeyboardHandler()` - Event listener attachment and paste handling
- `initTerminal()` - Terminal initialization sequence
- `startUpdateLoop()` - Update polling and frame scheduling
- `handleResize()` - Resize event handling and backend sync
- Window control button event handlers

**Risk of Untested Code:**
- Rendering bugs could appear silently (visual defects)
- Keyboard event handling could silently fail
- Terminal state synchronization could desync frontend/backend
- Memory leaks possible if cleanup not proper (listeners not removed)

## Building Out Test Infrastructure

**To Add Testing (Future Work):**

1. Install test runner:
```bash
npm install --save-dev vitest @vitest/ui
```

2. Configure vitest.config.ts:
```typescript
import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    environment: 'jsdom',
    globals: true,
    setupFiles: ['./test/setup.ts'],
  },
});
```

3. Create test directory structure:
```
src/
├── keyboard.ts
├── keyboard.test.ts
├── renderer.ts
├── renderer.test.ts
└── main.ts
```

4. Add test scripts to package.json:
```json
{
  "test": "vitest",
  "test:ui": "vitest --ui",
  "test:coverage": "vitest --coverage"
}
```

---

*Testing analysis: 2026-01-24*
