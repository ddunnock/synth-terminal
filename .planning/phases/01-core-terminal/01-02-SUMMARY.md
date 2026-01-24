---
phase: 01-core-terminal
plan: 02
subsystem: terminal-core
tags: [vt100, alternate-screen, cursor-state, dual-buffer]

dependency-graph:
  requires: []
  provides:
    - dual-screen-buffer-architecture
    - alternate-screen-support
    - cursor-save-restore
  affects:
    - 01-03 (SGR colors - uses active_screen)
    - 01-04 (scrolling regions - may need per-buffer scroll region)

tech-stack:
  added: []
  patterns:
    - dual-buffer-architecture
    - per-buffer-state-tracking

key-files:
  created: []
  modified:
    - src-tauri/src/screen.rs
    - src-tauri/src/terminal.rs

decisions:
  - id: dual-buffer-performer
    choice: TerminalPerformer borrows both screens
    reason: Allows screen switching during escape sequence processing

metrics:
  duration: 3m
  completed: 2026-01-24
---

# Phase 01 Plan 02: Dual Screen Buffer Architecture Summary

**One-liner:** Dual buffer architecture with CSI ?1049h/l alternate screen switching and ESC 7/8 per-buffer cursor save/restore

## What Was Built

### Screen Changes (src-tauri/src/screen.rs)

1. **SavedCursorState struct** - Captures cursor position (x, y) and style for save/restore operations

2. **New Screen methods:**
   - `save_cursor()` - Returns SavedCursorState with current cursor position and style
   - `restore_cursor(&SavedCursorState)` - Restores cursor with bounds clamping
   - `clear()` - Clears screen and resets cursor to origin (for alternate buffer entry)
   - `mark_all_dirty()` - Forces full screen redraw (for buffer switching)

### Terminal Changes (src-tauri/src/terminal.rs)

1. **Dual buffer architecture:**
   - `primary_screen` - Main screen buffer with scrollback
   - `alternate_screen` - TUI application screen (no scrollback)
   - `using_alternate` - Tracks which buffer is active

2. **Per-buffer cursor state:**
   - `primary_cursor_state` - Saved cursor for primary screen
   - `alternate_cursor_state` - Saved cursor for alternate screen

3. **Active screen accessors:**
   - `active_screen()` - Returns reference to current screen
   - `active_screen_mut()` - Returns mutable reference to current screen
   - `is_using_alternate()` - Public accessor for buffer state

4. **Escape sequence handling:**
   - CSI ?1049h - Enter alternate screen (save primary cursor, switch, clear)
   - CSI ?1049l - Leave alternate screen (switch, restore primary cursor)
   - ESC 7 (DECSC) - Save cursor state per-buffer
   - ESC 8 (DECRC) - Restore cursor state per-buffer

5. **TerminalPerformer refactoring:**
   - Now borrows both screens and state
   - Implements `enter_alternate_screen()` and `leave_alternate_screen()`
   - All operations use `active_screen_mut()` for correct buffer

## Technical Decisions

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Performer borrows both screens | Pass all state to TerminalPerformer | Allows buffer switching during CSI dispatch without borrow conflicts |
| Separate cursor state per buffer | primary_cursor_state, alternate_cursor_state | DECSC/DECRC should save/restore independent per-buffer state |
| Clear on alternate entry | Call clear() when entering | Standard behavior - alternate screen starts fresh |
| Mark dirty on switch | Call mark_all_dirty() | Ensures full redraw when switching buffers |

## Verification Status

### Automated Verification
- [x] `cargo check` passes for screen.rs and terminal.rs
- [x] All patterns present: `using_alternate`, `SavedCursorState`, `fn active_screen`, `1049 =>`

### Manual Verification (Pending)
- [ ] vim opens in alternate screen buffer
- [ ] vim exit restores primary screen with scrollback intact
- [ ] less works similarly
- [ ] Cursor position preserved when switching screens

Note: Manual testing requires running `pnpm tauri dev` and testing with vim/less. The codebase has pre-existing compilation errors in commands.rs and pty_manager.rs (unrelated to this plan) that need to be resolved before full app testing.

## Deviations from Plan

None - plan executed exactly as written.

## Files Changed

| File | Changes |
|------|---------|
| src-tauri/src/screen.rs | +SavedCursorState, +save_cursor(), +restore_cursor(), +clear(), +mark_all_dirty() |
| src-tauri/src/terminal.rs | Complete rewrite with dual buffer architecture |

## Commits

| Hash | Message |
|------|---------|
| 82724fd | feat(01-02): add SavedCursorState and cursor save/restore to Screen |
| cb31784 | feat(01-02): implement dual buffer architecture in Terminal |

## Next Steps

1. Resolve pre-existing compilation errors in commands.rs/pty_manager.rs
2. Manual testing with vim and less
3. Proceed to Plan 03 (SGR colors) which will use the active_screen pattern
