# Feature Landscape: Modern Terminal Emulators

**Domain:** macOS Terminal Emulator (matching/exceeding iTerm2 + Kitty)
**Researched:** 2026-01-24

---

## Table Stakes

Features users expect from a modern terminal. Missing = product feels incomplete.

| Feature | Complexity | Implementation Notes |
|---------|------------|---------------------|
| Tabs | Medium | Tab bar UI, per-tab PTY, session isolation |
| Split Panes | Medium-High | Pane tree data structure, resize handles |
| Scrollback Buffer | Medium | Ring buffer, configurable depth (1K-100K lines) |
| Search in Terminal | Medium | Regex support, highlight matches, navigation |
| 256-Color Support | Low | Already in vte |
| True Color (24-bit) | Low | Already in vte |
| Alternate Screen Buffer | Medium | CSI ?1049 h/l - critical for vim, less, htop |
| Clickable URLs | Medium | URL regex detection, Cmd+click handling |
| Copy/Paste | Low | Selection tracking, clipboard integration |
| Configurable Keybindings | Medium | Config parsing, action mapping |
| Font Configuration | Low-Medium | Font loading, glyph caching |
| Mouse Support | Medium | Mouse tracking modes, scroll wheel |

---

## Differentiators

Features that set Synthwave Terminal apart.

| Feature | Value Proposition | Complexity |
|---------|-------------------|------------|
| **Neon Glow Effects** | SynthWave aesthetic, no terminal has this | High |
| **Built-in Prompt System** | Eliminates Starship/Oh-My-Zsh dependency | High |
| **Ligatures on Active Line** | iTerm2 can't do this | Medium |
| **Inline Images** | Kitty/iTerm2 protocols | High |
| **Shell Integration** | Command boundaries, output capture | Medium-High |
| **CRT/Glitch Effects** | Aesthetic polish | Medium |
| **Transient Prompts** | Clean history view | Medium |

---

## Anti-Features (Explicitly NOT Building)

| Anti-Feature | Why Avoid |
|--------------|-----------|
| AI command suggestions | Scope creep, Warp territory |
| Built-in file manager | Already excellent TUI options (ranger, nnn) |
| Plugin/extension system v1 | Complexity explosion |
| Windows/Linux v1 | Focus enables polish |
| Session persistence (tmux-style) | Use actual tmux |

---

## Feature Deep Dives

### Built-in Prompt System

**Components (from PROJECT.md):**
- Git info (branch, dirty status, ahead/behind) - use `git2` crate
- Current directory (styled, truncated)
- Command duration
- Exit status indicator
- Python venv indicator
- Time display
- Transient prompt (collapse previous prompts)

**Architecture:**
```
Shell Integration (OSC 133) → Prompt Engine → Renderer
                                    ↓
                        Git2 + Env Detection
```

### Inline Image Protocols

**Implement iTerm2 protocol first** (simpler, good tool support):
```
OSC 1337 ; File=[args] : base64data ST
```

**Add Kitty protocol later** (more capable, growing adoption).

### Shell Integration (OSC Sequences)

| Sequence | Purpose |
|----------|---------|
| OSC 0 | Set window title |
| OSC 7 | Set current directory |
| OSC 133 | FinalTerm shell integration (prompt/command boundaries) |
| OSC 52 | Clipboard operations |

---

## MVP Feature Recommendation

**Must Have for v1:**
1. Scrollback buffer with search
2. Tabs
3. Split panes
4. Clickable URLs
5. Configurable keybindings
6. TOML configuration file
7. Shell integration basics
8. Full ligature support including active line
9. Neon glow effects (core differentiator)

**Defer to Post-v1:**
- Built-in prompt system (high complexity)
- Inline images
- SSH connection management
- Session restoration

---

## Configuration Format

**Recommendation: TOML**
```toml
[appearance]
theme = "synthwave"
font_family = "JetBrains Mono"
font_size = 14.0
font_ligatures = true

[effects]
glow_enabled = true
glow_intensity = 0.8
scanlines = true

[terminal]
scrollback_lines = 10000
cursor_blink = true
```

---

*Feature research: 2026-01-24*