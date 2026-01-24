# Domain Pitfalls: Terminal Emulator Development

**Domain:** Terminal emulator with Tauri 2, high performance, visual effects
**Researched:** 2026-01-24

---

## Critical Pitfalls

Mistakes that cause rewrites, major performance issues, or fundamental breakage.

### Pitfall 1: Continuous Polling Instead of Event-Driven

**What goes wrong:** Frontend polls backend at 60fps regardless of output.

**Current state:** Active issue - `src/main.ts` uses `requestAnimationFrame` loop.

**Prevention:**
- Use Tauri events for backend-to-frontend notifications
- Backend emits event only when data arrives
- Keep polling as fallback but throttle when idle

### Pitfall 2: Full DOM Rebuild on Every Frame

**What goes wrong:** Renderer clears `innerHTML` and rebuilds all DOM elements.

**Current state:** Active issue - `src/renderer.ts` clears overlay every render.

**Prevention:**
- Maintain persistent DOM elements
- Only update elements whose content changed
- Use Canvas/WebGL instead of DOM

### Pitfall 3: Missing Alternate Screen Buffer

**What goes wrong:** vim, less, htop corrupt terminal history.

**Current state:** Not implemented - ignores CSI ?1049.

**Prevention:**
- Implement early - table stakes feature
- Maintain two Screen structs
- Test with vim, less, htop before releasing

### Pitfall 4: Unicode Width Calculation Errors

**What goes wrong:** Wide characters (CJK, emoji) cause cursor misalignment.

**Prevention:**
- Use `unicode_width` crate consistently
- Handle combining characters (zero-width)
- Test with Japanese, emoji, Arabic

### Pitfall 5: Scrollback Memory Explosion

**What goes wrong:** 10K lines at 200 cols can use hundreds of MB.

**Current state:** Stores `Vec<Vec<Cell>>` without compression.

**Prevention:**
- Compress old scrollback
- Make limit configurable
- Consider disk storage for very old history

### Pitfall 6: Input Latency from Async Chain

**What goes wrong:** Keypress → JS → IPC → Rust → PTY accumulates latency.

**Prevention:**
- Measure end-to-end latency
- Buffer input before sending
- Target <5ms keypress-to-echo

---

## Moderate Pitfalls

### Pitfall 7: Glow Effects Causing Overhead

**Prevention:**
- Limit glow to specific syntax categories
- Profile with many glowing characters
- Consider pre-rendered glow textures

### Pitfall 8: Shell Compatibility Differences

**Prevention:**
- Test with bash, zsh, fish minimum
- Verify prompts, history, completion
- Test with oh-my-zsh/Starship

### Pitfall 9: Missing Bracketed Paste Mode

**What goes wrong:** Pasted text with newlines executes immediately.

**Prevention:**
- Implement CSI ?2004 h/l
- Wrap paste with escape sequences

### Pitfall 10: Font Fallback Issues

**Prevention:**
- Provide clear font installation instructions
- Implement proper fallback chain
- Test with powerline symbols, box-drawing

---

## Phase-Specific Warnings

| Phase | Likely Pitfall | Mitigation |
|-------|----------------|------------|
| Core rendering | DOM rebuild overhead | Incremental updates from start |
| Input handling | Async latency | Measure latency early |
| VT parsing | Alternate screen buffer | Implement before TUI app testing |
| Glow effects | Rendering overhead | Profile early |
| Scrollback | Memory explosion | Set limits early |

---

*Pitfalls analysis: 2026-01-24*