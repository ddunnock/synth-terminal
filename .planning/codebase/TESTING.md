# Testing Patterns

**Analysis Date:** 2026-01-25

## Test Framework

**Runner:**
- Not detected - No test framework configured

**Assertion Library:**
- Not applicable - No testing setup present

**Run Commands:**
```bash
# No test commands configured in package.json
npm run dev              # Development server (Vite)
npm run build            # TypeScript compilation + build
npm run tauri:dev        # Tauri development
npm run tauri:build      # Tauri production build
```

## Test File Organization

**Location:**
- Not applicable - No test files detected

**Naming:**
- No test files in codebase (no `*.test.ts`, `*.spec.ts` files found)

**Structure:**
- Project currently has no automated test coverage

## Test Framework Absence

**Current State:**
The codebase does not include any automated testing framework. The TypeScript compiler runs in strict mode with type checking, which provides some safety guarantees:

From `tsconfig.json`:
```json
{
  "compilerOptions": {
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true
  }
}
```

This provides compile-time verification for:
- Type safety (no implicit `any`)
- Unused variable/parameter detection
- Exhaustive switch statement checking

**Why No Tests:**
This is a frontend/desktop application with:
- Heavy reliance on DOM APIs and Canvas rendering
- Tauri backend integration (tested separately in Rust)
- Complex visual/animation logic requiring manual verification
- Early-stage development phase

## Testing Opportunities

### Unit Testing

**Candidate areas:**
1. **Keyboard event translation** (`src/keyboard.ts`)
   - Function: `translateKeyEvent(event: KeyboardEvent): string | null`
   - Testable: Returns escape sequences for various key combinations
   - Coverage needed: Control keys, Alt keys, Function keys, Arrow keys, special keys

   Example test structure:
   ```typescript
   describe('translateKeyEvent', () => {
     it('should translate Ctrl+A to null character', () => {
       const event = new KeyboardEvent('keydown', { key: 'a', ctrlKey: true });
       expect(translateKeyEvent(event)).toBe('\x01');
     });

     it('should translate ArrowUp to escape sequence', () => {
       const event = new KeyboardEvent('keydown', { key: 'ArrowUp' });
       expect(translateKeyEvent(event)).toBe('\x1b[A');
     });
   });
   ```

2. **Color conversion** (`src/renderer.ts`)
   - Functions: `colorToCSS()`, `getGlowColor()`, `getIndexedColor()`
   - Testable: Deterministic color output for various input formats
   - Coverage needed: Named colors, indexed colors, RGB colors, edge cases

   Example test structure:
   ```typescript
   describe('colorToCSS', () => {
     it('should convert named colors to hex strings', () => {
       const color = { Named: 'Red' };
       expect(colorToCSS(color)).toBe('#ff4678');
     });

     it('should convert indexed colors', () => {
       const color = { Indexed: 0 };
       expect(colorToCSS(color)).toBe('#261a3c'); // Black
     });
   });
   ```

3. **Dimension calculations** (`src/main.ts`)
   - Function: `calculateDimensions()`
   - Testable: Returns cols/rows based on container size
   - Coverage needed: Various container sizes, minimum sizes

   Example test structure:
   ```typescript
   describe('calculateDimensions', () => {
     it('should calculate terminal dimensions from container', () => {
       // Mock DOM element with getBoundingClientRect
       const dims = calculateDimensions();
       expect(dims.cols).toBeGreaterThanOrEqual(80);
       expect(dims.rows).toBeGreaterThanOrEqual(24);
     });
   });
   ```

### Integration Testing

**Candidate areas:**
1. **Terminal initialization flow** (`src/main.ts`)
   - Steps: Create terminal → Initialize renderer → Start stream → Setup keyboard
   - Manual verification: Launch dev environment, verify terminal appears
   - Depends on: Tauri backend working correctly

2. **Keyboard-to-terminal pipeline**
   - Steps: Keyboard event → Translation → Write to terminal → Update screen
   - Manual verification: Type characters and commands, verify output
   - Depends on: PTY manager in Rust backend

3. **Rendering pipeline**
   - Steps: Terminal output → Cell updates → Canvas render
   - Manual verification: Run terminal commands with color/style output
   - Depends on: Proper ANSI sequence parsing

### What NOT to Test

- **Canvas rendering details**: Direct pixel comparison is fragile; visual testing is more appropriate
- **Animation timing**: requestAnimationFrame-based glow animation would require mocking requestAnimationFrame
- **Tauri IPC**: Covered by Tauri's own test infrastructure
- **PTY operations**: Covered in Rust backend testing

## Recommended Testing Setup

### Option 1: Vitest (Recommended)
- Fast, ESM-native, TypeScript-friendly
- Minimal setup for existing project
- Good for unit testing keyboard/color functions

```json
{
  "devDependencies": {
    "vitest": "^1.x",
    "@vitest/ui": "^1.x"
  }
}
```

Configuration (`vitest.config.ts`):
```typescript
import { defineConfig } from 'vitest/config';

export default defineConfig({
  test: {
    environment: 'jsdom',
    globals: true,
  },
});
```

### Option 2: Jest
- More mature, larger ecosystem
- Requires additional setup for DOM environments
- Good if broader integration testing is planned

## Current Testing Approach

**Compile-time Checks:**
```bash
npm run build          # Runs: tsc && vite build
```

This ensures:
1. TypeScript type checking passes
2. No unused variables/parameters
3. No unused imports
4. Exhaustive switch statements

**Manual Testing:**
- `npm run tauri:dev` - Launch dev environment and manually test
- Interactive terminal usage: type commands, verify output rendering
- Visual verification: Glow effects, colors, cursor, scrollback

## Test Coverage Strategy

### Priority 1 (High Value, Low Effort)
- Keyboard event translation: 40-50 test cases
- Color conversion: 20-30 test cases
- Dimension calculations: 10-15 test cases

### Priority 2 (Medium Value, Medium Effort)
- Bracketed paste mode logic
- Scroll offset calculations
- Terminal state transitions

### Priority 3 (Lower Priority)
- Canvas rendering (visual testing more appropriate)
- Animation loops (requires RAF mocking)
- Tauri command integration (unit test at Rust level)

## Notes for Future Implementation

**Import Pattern for Tests:**
Following existing conventions, tests should:
```typescript
// Test file: src/keyboard.test.ts
import { translateKeyEvent, setupKeyboardHandler } from './keyboard';

// Use consistent naming
describe('keyboard', () => {
  describe('translateKeyEvent', () => {
    // tests
  });
});
```

**Mock Strategy:**
- Mock DOM elements using jsdom (Vitest default)
- Mock Tauri API calls with vi.mock()
- Don't mock internal functions; test them directly

**Coverage Targets:**
- Keyboard translation: 90%+
- Color functions: 95%+
- Overall: Start with 50% statement coverage on critical paths

---

*Testing analysis: 2026-01-25*
