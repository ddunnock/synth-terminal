# Roadmap: Synthwave Terminal v1

**Created:** 2026-01-24
**Milestone:** v1.0 — Feature-complete terminal with SynthWave aesthetic

---

## Phase Overview

| Phase | Name | Goal | Requirements |
|-------|------|------|--------------|
| 1 | Core Terminal | Working terminal with proper VT support | TERM-*, PERF-01/02/05, COMP-01/02/04/05 |
| 2 | WebGL Renderer | GPU-accelerated rendering with ligatures | RNDR-01/08, PERF-03 |
| 3 | Glow Effects | SynthWave aesthetic (neon, CRT, bloom) | RNDR-02/03/04/05/06/07 |
| 4 | Tabs & Panes | Multi-terminal UI with search | UI-*, TERM-08, COMP-03 |
| 5 | Shell & Config | Shell integration and user config | SHEL-*, CONF-*, INTR-* |
| 6 | Polish | Performance tuning and compatibility | PERF-04, final testing |

---

## Phase 1: Core Terminal

**Goal:** Working terminal that can run vim, htop, and passes basic compatibility tests.

**Why First:** Foundation that everything else builds on. Must be solid before visual effects.

**Plans:** 5 plans

Plans:
- [ ] 01-01-PLAN.md — Event-driven IPC (replace polling with Channel API)
- [ ] 01-02-PLAN.md — Dual screen buffer + cursor save/restore
- [ ] 01-03-PLAN.md — Scrolling regions (DECSTBM)
- [ ] 01-04-PLAN.md — Bracketed paste mode
- [ ] 01-05-PLAN.md — Verification checkpoint

### Requirements Covered
- TERM-01: PTY spawns default shell
- TERM-02: VT/ANSI parsing (vte)
- TERM-03: Alternate screen buffer
- TERM-04: Cursor save/restore
- TERM-05: Scrolling regions
- TERM-06: 256-color support
- TERM-07: True color support
- TERM-09: Bracketed paste mode
- PERF-01: Event-driven updates
- PERF-02: Sub-5ms input latency
- PERF-05: Dirty region tracking
- UI-05: Scrollback buffer
- INTR-04: Window title from OSC
- COMP-01: Works with zsh/bash/fish
- COMP-02: Works with vim/neovim
- COMP-04: Works with htop/btop
- COMP-05: Works with fzf/eza/bat/rg

### Key Deliverables
1. Event-driven IPC (replace polling)
2. Alternate screen buffer implementation
3. Cursor save/restore (ESC 7/8)
4. Scrolling regions (CSI r)
5. Scrollback buffer with configurable depth
6. Bracketed paste mode
7. Dirty region tracking

### Success Criteria
- [ ] vim opens and exits cleanly (scrollback preserved)
- [ ] htop displays correctly
- [ ] Input latency < 5ms measured
- [ ] No polling when terminal idle

### Dependencies
- Existing scaffolding (PTY, vte parser)

### Risks
- Alternate screen buffer complexity
- Input latency from IPC chain

---

## Phase 2: WebGL Renderer

**Goal:** GPU-accelerated text rendering with glyph atlas and ligature support.

**Why Second:** Required foundation for glow effects. Replaces DOM rendering.

### Requirements Covered
- RNDR-01: WebGL with glyph atlas
- RNDR-08: Full ligature support
- PERF-03: >100MB/s throughput

### Key Deliverables
1. WebGL 2 context setup
2. Glyph atlas generation (canvas to texture)
3. Text rendering with instanced quads
4. Ligature shaping (HarfBuzz or canvas measureText)
5. Remove DOM overlay rendering

### Success Criteria
- [ ] `cat` large file renders at >100MB/s
- [ ] Ligatures render on active input line
- [ ] No DOM elements for text rendering

### Dependencies
- Phase 1 (stable terminal state)

### Risks
- WebGL complexity
- Ligature shaping performance

---

## Phase 3: Glow Effects

**Goal:** SynthWave aesthetic with neon glow, bloom, and CRT effects.

**Why Third:** Core differentiator. Requires WebGL renderer.

### Requirements Covered
- RNDR-02: Glow on syntax-highlighted output
- RNDR-03: Glow on prompt elements
- RNDR-04: Glowing, pulsing cursor
- RNDR-05: Glowing selection highlight
- RNDR-06: CRT scanline overlay
- RNDR-07: Subtle flicker/glitch

### Key Deliverables
1. Two-pass bloom shader (bright extraction + blur)
2. Color-based glow targeting (neon colors only)
3. Pulsing cursor animation
4. Selection highlight with glow
5. CRT scanline overlay shader
6. Optional flicker effect

### Success Criteria
- [ ] Neon colors glow with bloom effect
- [ ] Cursor pulses smoothly
- [ ] Scanlines visible (toggleable)
- [ ] Performance maintained (60fps)

### Dependencies
- Phase 2 (WebGL renderer)

### Risks
- Glow performance on large outputs
- Balancing aesthetic with readability

---

## Phase 4: Tabs & Panes

**Goal:** Multi-terminal UI with tabs, splits, and search.

**Why Fourth:** Major UI feature. Requires stable single-terminal first.

### Requirements Covered
- UI-01: Multiple tabs
- UI-02: Split panes
- UI-03: Pane keyboard navigation
- UI-04: Tab keyboard navigation
- UI-06: Search with regex
- UI-07: Text selection
- UI-08: Copy/paste
- TERM-08: Mouse tracking
- COMP-03: Works with tmux

### Key Deliverables
1. Tab bar component
2. Pane tree data structure
3. Pane resize with drag handles
4. Keyboard shortcuts (Cmd+T, Cmd+D, etc.)
5. Search bar with regex support
6. Mouse selection and clipboard
7. Mouse tracking modes for vim/tmux

### Success Criteria
- [ ] Create/close tabs
- [ ] Split panes horizontally/vertically
- [ ] Navigate with Cmd+Opt+Arrow
- [ ] Search finds text in scrollback
- [ ] Select and copy text
- [ ] tmux mouse mode works

### Dependencies
- Phase 1 (terminal state)
- Phase 2 (renderer for selection highlight)

### Risks
- Pane resize logic complexity
- Selection across wrapped lines

---

## Phase 5: Shell Integration & Config

**Goal:** Shell integration features and user configuration.

**Why Fifth:** Polish features. Core must be solid first.

### Requirements Covered
- SHEL-01: OSC 7 directory tracking
- SHEL-02: OSC 133 command boundaries
- SHEL-03: Command duration
- SHEL-04: Exit status indicator
- CONF-01: TOML config file
- CONF-02: Configurable colors
- CONF-03: Configurable fonts
- CONF-04: Configurable glow intensity
- CONF-05: Configurable scrollback
- CONF-06: Hot reload
- INTR-01: Clickable URLs
- INTR-02: Configurable keybindings
- INTR-03: Font size adjustment

### Key Deliverables
1. Shell integration scripts (zsh, bash, fish)
2. OSC 7 and OSC 133 parsing
3. Command timing display
4. Exit status indicator
5. TOML config parser
6. Config file watching
7. URL detection and click handling
8. Keybinding configuration

### Success Criteria
- [ ] Current directory tracked
- [ ] Command duration shown
- [ ] Config file loads on startup
- [ ] Config hot-reloads
- [ ] URLs clickable with Cmd+click

### Dependencies
- Phase 1-4 complete

### Risks
- Shell script compatibility across zsh/bash/fish
- Config schema design

---

## Phase 6: Polish

**Goal:** Performance tuning, bug fixes, and final compatibility testing.

**Why Last:** Polish requires feature-complete product.

### Requirements Covered
- PERF-04: <100ms startup

### Key Deliverables
1. Startup time optimization
2. Memory profiling and optimization
3. Compatibility testing matrix
4. Bug fixes from testing
5. Documentation

### Success Criteria
- [ ] Startup < 100ms
- [ ] Memory stable over long sessions
- [ ] All COMP-* requirements verified
- [ ] No critical bugs

### Dependencies
- Phase 1-5 complete

### Risks
- Unknown bugs from real-world usage

---

## Milestone Completion Criteria

**v1.0 is complete when:**
1. All 42 v1 requirements marked complete
2. Performance targets met (latency, throughput, startup)
3. Compatibility verified (shells, vim, tmux, htop, CLI tools)
4. Glow effects polished and performant
5. Configuration system working with hot reload

---
*Roadmap created: 2026-01-24*
*Last updated: 2026-01-24 after Phase 1 planning*
