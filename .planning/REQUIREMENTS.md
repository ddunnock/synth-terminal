# Requirements: Synthwave Terminal

**Defined:** 2026-01-24
**Core Value:** The terminal you actually want to use — beautiful enough to show off, fast enough you never notice the rendering, and smart enough to replace Starship/Oh-My-Zsh with built-in prompt intelligence.

## v1 Requirements

Requirements for initial release. Each maps to roadmap phases.

### Rendering (RNDR)

- [ ] **RNDR-01**: Terminal renders text via WebGL with glyph atlas
- [ ] **RNDR-02**: Neon glow effects on syntax-highlighted output
- [ ] **RNDR-03**: Neon glow on prompt elements
- [ ] **RNDR-04**: Glowing, pulsing cursor
- [ ] **RNDR-05**: Glowing selection highlight
- [ ] **RNDR-06**: CRT scanline overlay effect (toggleable)
- [ ] **RNDR-07**: Subtle flicker/glitch effect (toggleable)
- [ ] **RNDR-08**: Full ligature support including active input line

### Core Terminal (TERM)

- [ ] **TERM-01**: PTY spawns user's default shell
- [ ] **TERM-02**: Basic VT/ANSI escape sequence parsing (via vte)
- [ ] **TERM-03**: Alternate screen buffer (CSI ?1049 h/l)
- [ ] **TERM-04**: Cursor save/restore (ESC 7/8)
- [ ] **TERM-05**: Scrolling regions (CSI r)
- [ ] **TERM-06**: 256-color support
- [ ] **TERM-07**: True color (24-bit) support
- [ ] **TERM-08**: Mouse tracking modes
- [ ] **TERM-09**: Bracketed paste mode

### Performance (PERF)

- [ ] **PERF-01**: Event-driven updates (not polling)
- [ ] **PERF-02**: Sub-5ms input latency (keypress to PTY)
- [ ] **PERF-03**: >100MB/s throughput (cat large file)
- [ ] **PERF-04**: <100ms startup to interactive
- [ ] **PERF-05**: Dirty region tracking (only send changed rows)

### User Interface (UI)

- [ ] **UI-01**: Multiple tabs in single window
- [ ] **UI-02**: Split panes (horizontal and vertical)
- [ ] **UI-03**: Pane navigation with keyboard shortcuts
- [ ] **UI-04**: Tab navigation with keyboard shortcuts
- [ ] **UI-05**: Scrollback buffer (configurable, default 10K lines)
- [ ] **UI-06**: Search through scrollback with regex
- [ ] **UI-07**: Text selection with mouse
- [ ] **UI-08**: Copy/paste integration

### Interaction (INTR)

- [ ] **INTR-01**: Clickable URLs (Cmd+click opens browser)
- [ ] **INTR-02**: Configurable keybindings
- [ ] **INTR-03**: Font size adjustment (Cmd+/-)
- [ ] **INTR-04**: Window title from OSC sequences

### Shell Integration (SHEL)

- [ ] **SHEL-01**: OSC 7 current directory tracking
- [ ] **SHEL-02**: OSC 133 command boundary markers
- [ ] **SHEL-03**: Command duration display
- [ ] **SHEL-04**: Exit status indicator

### Configuration (CONF)

- [ ] **CONF-01**: TOML configuration file
- [ ] **CONF-02**: Configurable colors/theme
- [ ] **CONF-03**: Configurable fonts
- [ ] **CONF-04**: Configurable glow intensity
- [ ] **CONF-05**: Configurable scrollback depth
- [ ] **CONF-06**: Hot reload of config changes

### Compatibility (COMP)

- [ ] **COMP-01**: Works with zsh, bash, fish shells
- [ ] **COMP-02**: Works with vim, neovim
- [ ] **COMP-03**: Works with tmux
- [ ] **COMP-04**: Works with htop, btop
- [ ] **COMP-05**: Works with fzf, eza, bat, ripgrep

## v2 Requirements

Deferred to future release. Tracked but not in current roadmap.

### Built-in Prompt System

- **PRMT-01**: Git branch display
- **PRMT-02**: Git dirty/clean status
- **PRMT-03**: Git ahead/behind count
- **PRMT-04**: Styled directory path
- **PRMT-05**: Python venv indicator
- **PRMT-06**: Time display
- **PRMT-07**: Transient prompt (collapse previous)

### Advanced Features

- **ADVN-01**: Inline image support (iTerm2 protocol)
- **ADVN-02**: Inline image support (Kitty protocol)
- **ADVN-03**: SSH connection profiles
- **ADVN-04**: Session restoration
- **ADVN-05**: Broadcast input to multiple panes

## Out of Scope

Explicitly excluded. Documented to prevent scope creep.

| Feature | Reason |
|---------|--------|
| Windows/Linux support | macOS focus enables Metal optimizations, polish |
| Plugin/extension system | Build great defaults first |
| AI integration | This is a terminal, not Warp |
| tmux-like persistence | Use actual tmux |
| Built-in file manager | Use terminal file managers |
| Web terminal mode | Different product |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| RNDR-01 | Phase 2 | Pending |
| RNDR-02 | Phase 3 | Pending |
| RNDR-03 | Phase 3 | Pending |
| RNDR-04 | Phase 3 | Pending |
| RNDR-05 | Phase 3 | Pending |
| RNDR-06 | Phase 3 | Pending |
| RNDR-07 | Phase 3 | Pending |
| RNDR-08 | Phase 2 | Pending |
| TERM-01 | Phase 1 | Pending |
| TERM-02 | Phase 1 | Pending |
| TERM-03 | Phase 1 | Pending |
| TERM-04 | Phase 1 | Pending |
| TERM-05 | Phase 1 | Pending |
| TERM-06 | Phase 1 | Pending |
| TERM-07 | Phase 1 | Pending |
| TERM-08 | Phase 4 | Pending |
| TERM-09 | Phase 1 | Pending |
| PERF-01 | Phase 1 | Pending |
| PERF-02 | Phase 1 | Pending |
| PERF-03 | Phase 2 | Pending |
| PERF-04 | Phase 6 | Pending |
| PERF-05 | Phase 1 | Pending |
| UI-01 | Phase 4 | Pending |
| UI-02 | Phase 4 | Pending |
| UI-03 | Phase 4 | Pending |
| UI-04 | Phase 4 | Pending |
| UI-05 | Phase 1 | Pending |
| UI-06 | Phase 4 | Pending |
| UI-07 | Phase 4 | Pending |
| UI-08 | Phase 4 | Pending |
| INTR-01 | Phase 5 | Pending |
| INTR-02 | Phase 5 | Pending |
| INTR-03 | Phase 5 | Pending |
| INTR-04 | Phase 1 | Pending |
| SHEL-01 | Phase 5 | Pending |
| SHEL-02 | Phase 5 | Pending |
| SHEL-03 | Phase 5 | Pending |
| SHEL-04 | Phase 5 | Pending |
| CONF-01 | Phase 5 | Pending |
| CONF-02 | Phase 5 | Pending |
| CONF-03 | Phase 5 | Pending |
| CONF-04 | Phase 5 | Pending |
| CONF-05 | Phase 5 | Pending |
| CONF-06 | Phase 5 | Pending |
| COMP-01 | Phase 1 | Pending |
| COMP-02 | Phase 1 | Pending |
| COMP-03 | Phase 4 | Pending |
| COMP-04 | Phase 1 | Pending |
| COMP-05 | Phase 1 | Pending |

**Coverage:**
- v1 requirements: 42 total
- Mapped to phases: 42
- Unmapped: 0 ✓

---
*Requirements defined: 2026-01-24*
*Last updated: 2026-01-24 after initial definition*