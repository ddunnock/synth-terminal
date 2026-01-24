---
phase: 01-core-terminal
plan: 03
subsystem: terminal
tags: [vt100, decstbm, scroll-region, tui, ansi]

# Dependency graph
requires:
  - phase: 01-02
    provides: Dual screen buffer architecture with Screen struct
provides:
  - Scroll region state tracking (scroll_top, scroll_bottom)
  - DECSTBM (CSI r) implementation for setting scroll regions
  - Scroll operations that respect region boundaries
  - Index (ESC D) and Reverse Index (ESC M) sequences
affects: [mouse-support, vim-compatibility, tui-apps]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "Scroll region state in Screen struct with 0-indexed internal representation"
    - "1-indexed VT convention for CSI r parameters"

key-files:
  created: []
  modified:
    - src-tauri/src/screen.rs
    - src-tauri/src/terminal.rs

key-decisions:
  - "Store scroll region as 0-indexed internally, convert from 1-indexed VT input"
  - "Only add to scrollback when scroll region starts at line 0"
  - "Reset scroll region to full screen on resize"

patterns-established:
  - "Scroll region bounds check pattern: check cursor_y against scroll_top/scroll_bottom"
  - "VT parameter convention: 0 means 'last row' for bottom parameter"

# Metrics
duration: 3min
completed: 2026-01-24
---

# Phase 1 Plan 3: Scrolling Regions (DECSTBM) Summary

**DECSTBM scroll region support with CSI r, CSI S/T scroll commands, and ESC D/M index sequences for TUI app compatibility**

## Performance

- **Duration:** 3 min
- **Started:** 2026-01-24T21:51:45Z
- **Completed:** 2026-01-24T21:54:48Z
- **Tasks:** 3
- **Files modified:** 2

## Accomplishments
- Added scroll_top and scroll_bottom fields to Screen struct with proper initialization
- Implemented set_scroll_region() and reset_scroll_region() methods
- Updated scroll_up() to respect scroll region bounds and only add to scrollback at top
- Added scroll_down() for reverse scrolling within region
- Modified line_feed() to respect scroll region boundaries
- Implemented CSI r (DECSTBM) to set scroll region
- Added CSI S (SU) and CSI T (SD) for explicit scroll up/down
- Added ESC D (IND) and ESC M (RI) for index and reverse index with scroll

## Task Commits

Each task was committed atomically:

1. **Task 1: Add scroll region state and methods to Screen** - `a79c18e` (feat)
2. **Task 2: Implement DECSTBM handling in Terminal** - `23a4765` (feat)
3. **Task 3: Test scrolling regions with TUI apps** - (verification only, no code changes)

## Files Created/Modified
- `src-tauri/src/screen.rs` - Added scroll_top/scroll_bottom fields, scroll region methods, updated scroll_up/line_feed
- `src-tauri/src/terminal.rs` - Added CSI r, CSI S, CSI T, ESC D, ESC M handlers

## Decisions Made
- Store scroll region bounds as 0-indexed internally but accept 1-indexed VT convention input
- Only push to scrollback when scroll region top is at line 0 (full-screen scrolling)
- Reset scroll region to full screen on terminal resize
- DECSTBM side effect: cursor moves to home position (VT standard behavior)

## Deviations from Plan
None - plan executed exactly as written.

## Issues Encountered
None

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- Scroll regions fully implemented for TUI app support
- vim status bar should stay fixed at bottom
- less pagination should work correctly
- htop header should remain fixed while process list scrolls
- Ready for mouse support (01-05) and further TUI compatibility testing

---
*Phase: 01-core-terminal*
*Completed: 2026-01-24*
