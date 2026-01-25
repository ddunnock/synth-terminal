# Codebase Concerns

**Analysis Date:** 2026-01-24

## Tech Debt

**Cursor Positioning Not Implemented:**
- Issue: Save/restore cursor position (ESC 7 and ESC 8 sequences) are TODO stubs
- Files: `src-tauri/src/terminal.rs` (lines 177-182)
- Impact: Applications relying on cursor save/restore will not display correctly
- Fix approach: Implement cursor state stack in Screen struct to save/restore (x, y, style, visibility)

**Incomplete Scrolling Region Implementation:**
- Issue: CSI 'r' (Set Scrolling Region) is not implemented, just marked as simplified
- Files: `src-tauri/src/terminal.rs` (line 160)
- Impact: Full-screen applications using alternate screen buffers may not render correctly
- Fix approach: Add scroll_top and scroll_bottom fields to Screen, track current scroll region, adjust line_feed behavior

**No Alternate Screen Buffer:**
- Issue: Terminal doesn't support alternate screen buffer mode (CSI ? 1049)
- Files: `src-tauri/src/terminal.rs`, `src-tauri/src/screen.rs`
- Impact: Full-screen applications (vim, less, top) cannot switch between normal and alternate buffers, losing history
- Fix approach: Implement Screen::alternate_buffer mode with swap between primary and alternate, handle CSI ?1049 h/l

**Hard-coded Tab Width:**
- Issue: Tab stop calculation uses fixed 8-character width, not customizable
- Files: `src-tauri/src/screen.rs` (line 221)
- Impact: Applications expecting different tab widths will have misaligned output
- Fix approach: Add configurable tab_width field to Screen, allow VT sequences to customize

**Keyboard Input Does Not Support Multiple Mod Keys:**
- Issue: Ctrl+Shift combinations not fully handled in keyboard translation
- Files: `src/keyboard.ts` (lines 40-72)
- Impact: Some shell shortcuts (Ctrl+Shift+V for paste on some terminals) won't work
- Fix approach: Extend translateKeyEvent to handle all modKey combinations, verify against xterm key codes

**No Proper Bell/Audio Support:**
- Issue: BEL character (0x07) is silently ignored
- Files: `src-tauri/src/terminal.rs` (line 55)
- Impact: Applications signaling completion or errors with bell will be silent
- Fix approach: Emit Tauri event to frontend, play audio or show visual notification

## Known Bugs

**Possible Terminal ID Leakage:**
- Symptoms: Closed terminals may not be properly cleaned up, accumulating memory
- Files: `src-tauri/src/commands.rs` (line 164)
- Trigger: Create and close many terminals rapidly
- Workaround: Terminal processes are dropped when HashMap entry is removed, but PTY reader thread cleanup depends on Drop
- Current state: PTY reader thread stores reference to sender, should terminate on channel close, but no explicit cleanup signal

**Character Width Calculation May Fail:**
- Symptoms: Wide characters (emoji, CJK) may not display with proper spacing
- Files: `src/renderer.ts` (line 149), `src-tauri/src/screen.rs` (line 159)
- Trigger: Paste or type emoji or CJK characters
- Cause: Unicode width is approximated; not all combining characters handled
- Fix: Add proper combining character support via unicode_width crate options

**Canvas and DOM Overlay Positioning Mismatch:**
- Symptoms: Text may appear misaligned between cursor and DOM overlay
- Files: `src/renderer.ts` (lines 157-167), `src/main.ts` (lines 66-78)
- Trigger: Window resize or font change
- Cause: charWidth calculated from canvas context but positioning may drift with DPI scaling
- Workaround: Set explicit line-height in CSS matching charHeight calculation

**Rendering After Resize Is Out of Sync:**
- Symptoms: After window resize, cursor position or text may lag
- Files: `src/main.ts` (lines 135-146)
- Trigger: Resize window rapidly
- Cause: Resize debounce is 100ms but update loop runs at 60fps, can show old state
- Fix: Use ResizeObserver instead of setTimeout-based debounce

## Security Considerations

**Clipboard Data Not Sanitized:**
- Risk: Malicious clipboard content could execute code or crash parser
- Files: `src/keyboard.ts` (lines 31-37)
- Current mitigation: Paste data is directly written to PTY stdin, which can execute commands
- Recommendations: Consider adding warning for large paste operations, document that clipboard is trusted

**Arbitrary Shell Execution:**
- Risk: Terminal spawns shell without restrictions; user can run any command
- Files: `src-tauri/src/pty_manager.rs` (lines 32-42)
- Current mitigation: Only default shell is spawned; no shell injection possible from terminal content
- Recommendations: If shell path becomes configurable, validate against allowed shells

**macOS Unsafe Cocoa API Usage:**
- Risk: Unsafe Objective-C message sends could crash or misbehave on newer macOS
- Files: `src-tauri/src/lib.rs` (lines 67-96)
- Current mitigation: Only uses documented NSVisualEffectView APIs
- Recommendations: Add checks for macOS version >= 10.15, wrap in feature flag, add error handling

**No Validation of Terminal Dimensions:**
- Risk: Extremely large dimensions could cause DoS (memory exhaustion)
- Files: `src-tauri/src/commands.rs` (line 54), `src/main.ts` (line 74)
- Current mitigation: No upper bounds on cols/rows
- Recommendations: Add max dimensions (e.g., 500x500), validate in create_terminal and resize_terminal

## Performance Bottlenecks

**Full Grid Clone on Each Update:**
- Problem: Every dirty row is cloned and serialized to send to frontend
- Files: `src-tauri/src/screen.rs` (line 331), `src-tauri/src/commands.rs` (lines 150-151)
- Cause: Vec<Vec<Cell>> clone is O(rows * cols) even for small changes
- Improvement path: Use reference-counted cells (Rc<Cell>) or send only cell indices that changed

**DOM Overlay Completely Rebuilds Every Frame:**
- Problem: innerHTML is cleared and rebuilt for all rows on every update
- Files: `src/renderer.ts` (lines 218-224, 282-286)
- Cause: No diffing between old and new DOM state
- Improvement path: Only update dirty rows' DOM elements, reuse span elements instead of rebuild

**requestAnimationFrame Loop Without Backpressure:**
- Problem: Frontend polls backend continuously regardless of actual updates
- Files: `src/main.ts` (lines 113-131)
- Cause: No mechanism to throttle polling when no updates are available
- Improvement path: Backend signals when updates available (event-based) instead of continuous polling

**Scrollback Storage Unbounded:**
- Problem: Scrollback can grow to 10,000 lines with full clones
- Files: `src-tauri/src/screen.rs` (lines 99-120)
- Cause: No limit to scrollback memory or compression
- Improvement path: Implement circular buffer or LRU cache for scrollback, add configurable max size

**Cursor Blink Animation Runs on Every Frame:**
- Problem: CSS animation creates continuous repaints even when content unchanged
- Files: `src/styles.css` (lines 280-286)
- Cause: Blinking cursor forces GPU to re-render every second
- Improvement path: Use requestAnimationFrame for cursor blink, update only cursor element

## Fragile Areas

**Terminal Parser State Machine:**
- Files: `src-tauri/src/terminal.rs` (lines 88-166)
- Why fragile: Extensive match statements on CSI parameters; missing handlers cause silent failures
- Safe modification: Add logging for unhandled CSI sequences (already done), add tests for edge cases
- Test coverage: No unit tests for CSI parsing; relying on integration tests only

**Screen Buffer Bounds Checking:**
- Files: `src-tauri/src/screen.rs` (lines 152-175, 227-232)
- Why fragile: Cursor position is clamped after every operation; potential off-by-one errors
- Safe modification: Add invariant checks that cursor always in bounds, write property-based tests
- Test coverage: No tests for boundary conditions (cursor at edge, wide characters at edge)

**Keyboard Translation with Multiple Modifiers:**
- Files: `src/keyboard.ts` (lines 40-147)
- Why fragile: Complex nested conditionals for key combinations; easy to miss cases
- Safe modification: Use lookup table for key combinations, add escape sequence tests against xterm
- Test coverage: No unit tests; manual testing only

**Canvas/DOM Hybrid Rendering:**
- Files: `src/renderer.ts` (lines 218-297)
- Why fragile: Two rendering systems (canvas + DOM) must stay synchronized; glow logic complex
- Safe modification: Consider pure DOM rendering to eliminate canvas sync issues, add visual regression tests
- Test coverage: No tests; rendering verified manually only

## Scaling Limits

**Terminal Instance Storage:**
- Current capacity: No explicit limit on HashMap size in AppState
- Limit: Could support thousands of terminals before memory becomes issue (each ~1MB for 80x24)
- Scaling path: Add connection pooling or instance limits, implement cleanup for long-idle terminals

**PTY Buffer Size:**
- Current capacity: 8KB read buffer, 1000-item bounded channel
- Limit: ~8MB max buffered data before backpressure slows output
- Scaling path: Increase buffer sizes if supporting high-throughput applications, add metrics

**Scrollback Storage:**
- Current capacity: 10,000 lines × 80 cols × ~100 bytes per cell = ~80MB
- Limit: High memory usage for long-running sessions
- Scaling path: Compress old scrollback, implement disk-based storage, add configurable retention

## Dependencies at Risk

**vte Crate (0.13):**
- Risk: Terminal parser is from Alacritty project; updates may introduce compatibility changes
- Impact: Unhandled escape sequences could break on updates
- Migration plan: Monitor vte releases, add integration tests for common apps (vim, less, htop)

**portable-pty Crate (0.8):**
- Risk: Cross-platform PTY abstraction; platform-specific bugs possible
- Impact: Shell spawning could fail on new OS versions
- Migration plan: Test on new macOS/OS versions before release, have fallback shell paths

**Tauri 2:**
- Risk: Desktop framework updates could break IPC or native integration
- Impact: Commands may fail, macOS vibrancy effect may break
- Migration plan: Pin Tauri version, test on each new Tauri release

## Missing Critical Features

**No Search in Scrollback:**
- Problem: Users cannot find text in terminal history
- Blocks: Copy-paste workflow for finding command results
- Workaround: Scroll manually through history, or pipe output to file

**No Session Persistence:**
- Problem: Terminal contents and history lost on application close
- Blocks: Long-running workflows, terminal recovery
- Workaround: Use tmux/screen inside terminal

**No Configuration UI or Settings:**
- Problem: All settings (colors, fonts, keybindings) require code changes
- Blocks: User customization, first-time user experience
- Workaround: Manual CSS and TS file edits

**No Copy/Select Support:**
- Problem: Cannot select and copy text from terminal
- Blocks: Common terminal workflow
- Workaround: Use cmd+c after text highlighted (not implemented)

## Test Coverage Gaps

**No Unit Tests for Terminal Parser:**
- What's not tested: CSI sequence parsing, SGR attribute handling, edge cases
- Files: `src-tauri/src/terminal.rs`, `src-tauri/src/screen.rs`
- Risk: Regression in escape sequence handling goes undetected
- Priority: High (Parser is complex state machine)

**No Tests for PTY Integration:**
- What's not tested: Shell spawning, output reading, write operations, resizing
- Files: `src-tauri/src/pty_manager.rs`
- Risk: Platform-specific PTY issues only discovered on user systems
- Priority: High (Core infrastructure)

**No Frontend Tests:**
- What's not tested: Keyboard input translation, DOM rendering, update synchronization
- Files: `src/keyboard.ts`, `src/renderer.ts`, `src/main.ts`
- Risk: UI regressions, keyboard mapping issues
- Priority: Medium (Visual feedback catches most issues)

**No Integration Tests:**
- What's not tested: End-to-end terminal workflow (create → input → render → update)
- Files: All
- Risk: Architectural issues between frontend/backend integration
- Priority: Medium (Manual testing covers basic flows)

---

*Concerns audit: 2026-01-24*
