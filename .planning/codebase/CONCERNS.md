# Codebase Concerns

**Analysis Date:** 2025-01-25

## Tech Debt

**Missing Error Recovery:**
- Issue: Critical unwrap() call in Tauri app startup with no graceful fallback
- Files: `src-tauri/src/lib.rs:41`
- Impact: Any Tauri builder failure causes panic with unhelpful error message
- Fix approach: Wrap tauri builder in Result, implement error logging before exit, provide diagnostic output

**Hardcoded Shell Fallback:**
- Issue: PTY manager defaults to `/bin/zsh` without checking if shell exists
- Files: `src-tauri/src/pty_manager.rs:40`
- Impact: Terminal fails silently on systems without zsh, leaving users confused
- Fix approach: Check shell existence, fall back to `/bin/sh`, return error if no shell available

**Canvas Rendering Without Cleanup Guarantee:**
- Issue: Animation frame loop continues indefinitely if destroy() is not called
- Files: `src/renderer.ts:539-546`
- Impact: Memory leaks if terminal closes abruptly or destroy() is unreachable
- Fix approach: Implement WeakRef wrapper, auto-cleanup in window unload handler, add try/finally cleanup

**Double-Locking in Screen Updates:**
- Issue: get_screen_update acquires terminal lock multiple times in sequence
- Files: `src-tauri/src/commands.rs:147-148`, repeated calls to `.lock()`
- Impact: Contention on busy terminals, brief latency spikes in UI responsiveness
- Fix approach: Acquire lock once, extract all needed state in single lock scope

## Known Bugs

**Font Measurement Fallback Silently Used:**
- Symptoms: Console warning "Font measurement failed, using fallback" appears on startup
- Files: `src/renderer.ts:252-254`
- Trigger: Happens when ctx.measureText returns invalid width
- Workaround: Manual refresh of page resets font context
- Root cause: Font not loaded before measurement attempt - race condition with font loading

**Scroll Region Validation Too Strict:**
- Symptoms: Setting scroll regions with certain ANSI sequences fails silently
- Files: `src-tauri/src/screen.rs:265-269`
- Trigger: When `bottom <= top` or region is single row
- Workaround: Application must set valid regions
- Root cause: Validation checks `bottom > top` but spec allows single-row regions; also checks `bottom < self.rows` which fails for maximum valid values

**Cursor Not Hidden When Scrolled:**
- Symptoms: Cursor element remains visible in DOM when scrolling through history
- Files: `src/renderer.ts:298-299`
- Trigger: User scrolls up with mouse wheel
- Workaround: Scroll back to bottom to see cursor
- Root cause: Cursor visibility correctly set, but DOM element not removed - just hidden, accumulating in memory

## Security Considerations

**No Input Validation on Paste Content:**
- Risk: Malicious clipboard data (extremely long strings, control sequences) could overflow or crash terminal
- Files: `src/keyboard.ts:44-58`
- Current mitigation: Browser clipboard API is sandboxed, paste wrapped in paste mode sequences
- Recommendations: Add length limit on paste (e.g., max 1MB), sanitize/escape control sequences before wrapping

**PTY Command Execution Trusts Shell Binary:**
- Risk: If SHELL env var is compromised, arbitrary code executes in spawned shell
- Files: `src-tauri/src/pty_manager.rs:40, 42`
- Current mitigation: Shell spawned with restricted environment (TERM, COLORTERM, LANG only)
- Recommendations: Validate SHELL path (check if it's in /bin or /usr/bin), provide allowlist of approved shells

**Unvalidated Terminal Dimension Parameters:**
- Risk: Frontend can request extremely large terminal (e.g., 1,000,000x1,000,000 columns)
- Files: `src-tauri/src/commands.rs:67-70, 114-118`
- Current mitigation: None - dimensions passed directly to PTY and screen
- Recommendations: Clamp cols to [80, 512] and rows to [24, 256], add size validation before allocation

**No Rate Limiting on Keyboard Input:**
- Risk: Malicious client sends thousands of keystrokes per second, starving backend
- Files: `src-tauri/src/commands.rs:95-109`
- Current mitigation: Tauri IPC has implicit rate limit (serialization overhead)
- Recommendations: Add token bucket limiter on write_to_terminal, track per-terminal input rate

## Performance Bottlenecks

**Entire Grid Clone on Each Frame:**
- Problem: Dirty row tracking works, but applyUpdate rebuilds entire row arrays
- Files: `src/renderer.ts:380-383`
- Cause: `rowCells` is cloned wholesale into `this.cells[rowIndex]`
- Improvement path: Use sparse updates - only modify changed cells within rows, batch DOM operations

**Canvas Render on Every Animation Frame:**
- Problem: Render loop executes 60fps even with no terminal updates
- Files: `src/renderer.ts:208-211`
- Cause: requestAnimationFrame callback always renders due to glow animation
- Improvement path: Only render when state changes (dirty flag), throttle glow animation to 30fps for non-active window

**Scrollback Array Splice on Max Capacity:**
- Problem: When scrollback hits max (10,000 lines), `splice(0, excess)` is O(n) operation
- Files: `src/renderer.ts:400-404`, `src-tauri/src/screen.rs:221-223`
- Cause: JavaScript array splice shifts all elements left
- Improvement path: Use circular buffer or Ring data structure for O(1) capacity management

**String Allocation in PTY Read Loop:**
- Problem: Each read creates new Vec<u8> from buffer slice
- Files: `src-tauri/src/pty_manager.rs:81`
- Cause: `buf[..n].to_vec()` allocates and copies
- Improvement path: Use crossbeam bounded channel with pre-allocated buffers, reuse allocations

**Color Lookup Calculations Per Cell:**
- Problem: getIndexedColor() recalculates RGB values for 256-color palette on every cell render
- Files: `src/renderer.ts:47-67`
- Cause: No caching of computed palette
- Improvement path: Pre-compute 256-color palette as static array, use direct index lookup

## Fragile Areas

**Terminal State Machine with Borrow Checker Gymnastics:**
- Files: `src-tauri/src/terminal.rs:102-130`
- Why fragile: TerminalPerformer wrapper exists solely to work around borrow checker - vte crate's Perform trait requires exclusive self, but we need multiple borrows
- Safe modification: Never call parser.advance() without constructing fresh TerminalPerformer; if vte crate API changes (uses different trait), entire performer pattern breaks
- Test coverage: Minimal - only manual testing with TUI apps

**Scroll Region with Overlapping Responsibilities:**
- Files: `src-tauri/src/screen.rs:206-252`, `src-tauri/src/terminal.rs:474-490`
- Why fragile: Scroll region logic split between screen (scroll_up/down) and terminal (IND/RI sequences); cursor movement in line_feed also respects region; any change to region bounds may break scrolling
- Safe modification: Changes to scroll region must be tested with: basic DECSTBM, IND/RI at region edges, cursor at bottom of region during line_feed
- Test coverage: Gaps - no tests for edge cases (region of 2 rows, cursor at exact boundary)

**Canvas Animation Loop Without Error Boundaries:**
- Files: `src/renderer.ts:193-217`
- Why fragile: Any error in render() will silently stop animation (promise rejection not caught), terminal appears frozen to user
- Safe modification: Wrap render() calls in try/catch, log errors to console, continue animation even on render failure
- Test coverage: None - no error injection tests

**Character Width Calculation with Unicode Assumption:**
- Files: `src-tauri/src/screen.rs:176-198`
- Why fragile: Uses unicode_width crate which returns 1 or 2 for width; code assumes width is always accurate, but emoji/wide chars can be 1, 2, or even variable
- Safe modification: Cache character width computations, handle width=0 (combining chars), add explicit test for: regular chars, emoji, CJK, zero-width joiners
- Test coverage: Minimal - no tests for wide character wrapping

## Scaling Limits

**Fixed Scrollback Buffer Size:**
- Current capacity: 10,000 lines hardcoded
- Limit: On heavy terminal use (e.g., compilation logs), scrollback fills in ~10-15 minutes, oldest history lost
- Scaling path: Make configurable, implement adaptive limit based on available memory, use file-backed history on disk

**Memory Growth with Dual Screen Buffers:**
- Current capacity: 2 full screens + 10k scrollback lines = ~3-4MB per terminal at 80x24
- Limit: Opening 10+ terminals in app causes noticeable memory growth; 100x100 terminal = 20+MB for buffers alone
- Scaling path: Compress scrollback with zstd, use sparse grid representation (only store non-empty cells), implement virtual scrolling

**Single-Threaded Tokio Spawn for Each Terminal:**
- Current capacity: Reasonably handles 5-10 concurrent terminals
- Limit: Each stream_terminal spawns an async task; many tasks + contention on AppState mutex causes latency spikes
- Scaling path: Use task pool with bounded queue, add backpressure on channel, implement async lock timeout

**Canvas Rendering Resolution with DPR:**
- Current capacity: Works fine up to 2x pixel ratio; 3x or 4x causes 4-16x memory increase for canvas buffers
- Limit: Very high-DPI displays (5K monitors) or extreme zoom causes browser lag
- Scaling path: Implement offscreen canvas pool, only render visible region, use WebGL for high-DPR

## Dependencies at Risk

**VTE Crate (0.15.0) - Niche Maintenance:**
- Risk: VTE is used by Alacritty but has minimal releases; breaking changes in parser could require full rewrite
- Impact: Terminal escape sequence parsing breaks with new ANSI sequences (e.g., hyperlink support)
- Migration plan: Switch to windowseat/vte (fork) or porting_pty's built-in parser if vte abandoned

**Portable-PTY (0.9.0) - Platform-Specific Code:**
- Risk: Only Windows/macOS/Linux support; uses platform-specific system calls; bugs in PTY spawn can cause hangs
- Impact: Terminal creation fails on unsupported platforms or if platform APIs change (especially on macOS)
- Migration plan: Use built-in PTY libraries (libc on Unix, CreatePseudoConsole on Windows) if portable-pty becomes unmaintained

**Tauri 2.9.5 - Rapid Release Cycle:**
- Risk: Major versions every ~6 months; IPC API (Channel) may change or be deprecated
- Impact: Channel-based streaming could break in Tauri 3.x, requiring frontend/backend rewrite
- Migration plan: Avoid using bleeding-edge Tauri features; stick to stable IPC (invoke, events); test against next major version early

## Missing Critical Features

**No Mouse Support:**
- Problem: Terminal doesn't respond to mouse clicks, right-clicks, or selections; makes apps like htop unusable
- Blocks: Running TUI tools that require mouse input (selection, navigation)

**No Sixel/iTerm2 Image Protocol:**
- Problem: Terminal cannot display images; image-heavy CLI tools don't work
- Blocks: Running kitty, iTerm2, or tools that output inline images

**No URL Hyperlink Support (OSC 8):**
- Problem: Applications can't create clickable links in terminal output
- Blocks: Modern CLI tools that use hyperlink sequences to provide interactive elements

**No Clipboard Copy/Paste with Visual Selection:**
- Problem: Text selection on canvas for copy not implemented; only paste works
- Blocks: Copying terminal output (users must manually select text)

**No Configuration File or Settings UI:**
- Problem: Font, colors, scrollback size all hardcoded; no way to customize
- Blocks: Users can't adapt terminal to their preferences

## Test Coverage Gaps

**Untested: ANSI Color Edge Cases:**
- What's not tested: 256-color palette wraparound, RGB color values with 0-255 range, color reset behavior
- Files: `src-tauri/src/terminal.rs:219-301`, `src/renderer.ts:47-108`
- Risk: Color rendering glitches on certain escape sequences go unnoticed
- Priority: Medium

**Untested: Wide Character Handling:**
- What's not tested: Emoji rendering with width=2, combining characters, CJK characters with cursor placement
- Files: `src-tauri/src/screen.rs:175-198`
- Risk: UI corruption when wide characters wrap or cursor lands on wide char boundary
- Priority: Medium

**Untested: PTY Failure Scenarios:**
- What's not tested: Shell not found, PTY open fails, read loop gets I/O error, channel disconnection
- Files: `src-tauri/src/pty_manager.rs`
- Risk: Silent failures or panics in edge cases
- Priority: High

**Untested: Large Input Processing:**
- What's not tested: Pasting 100KB text, rapid keystrokes, burst of PTY output while processing input
- Files: `src-tauri/src/commands.rs`, `src/keyboard.ts`
- Risk: Memory spikes, dropped input, race conditions in buffering
- Priority: High

**Untested: Terminal Resize During Active Streaming:**
- What's not tested: Resize while PTY output is flowing, resize with buffered channel data
- Files: `src-tauri/src/commands.rs:114-129`, `src/renderer.ts:362-368`
- Risk: Off-by-one errors in cell indices after resize, corrupted screen state
- Priority: High

**Untested: Scroll Region Boundary Conditions:**
- What's not tested: Setting region to 1-1 (single row), region of 2 rows, IND/RI at region edge, cursor at region bottom
- Files: `src-tauri/src/screen.rs:254-290`, `src-tauri/src/terminal.rs:434-450`, `src-tauri/src/terminal.rs:473-490`
- Risk: Silent failures or incorrect scrolling behavior
- Priority: Medium

**Untested: Multiple Terminal Instances:**
- What's not tested: Creating/destroying many terminals rapidly, state isolation between instances, AppState mutex contention
- Files: `src-tauri/src/commands.rs:13-26`
- Risk: Memory leaks, state corruption, id collision
- Priority: Medium

---

*Concerns audit: 2025-01-25*
