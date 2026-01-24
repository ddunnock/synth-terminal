# Research Summary: Synthwave Terminal

**Project:** macOS Terminal Emulator with SynthWave Aesthetic
**Researched:** 2026-01-24

---

## Key Findings

### Stack (STACK.md)
- **Current foundation is solid:** Tauri 2 + vte + portable-pty
- **Critical change:** Switch from DOM polling to event-based WebGL rendering
- **For glow effects:** WebGL shaders with two-pass bloom
- **For ligatures:** HarfBuzz integration

### Features (FEATURES.md)
- **Table stakes:** Tabs, splits, scrollback, search, alternate screen buffer
- **Differentiators:** Neon glow, built-in prompt, ligatures on active line
- **Defer:** Inline images, SSH management, session persistence
- **Config format:** TOML recommended

### Architecture (ARCHITECTURE.md)
- **Event-driven updates** instead of 60fps polling
- **Double buffer** for alternate screen (vim, less, htop)
- **Dirty region tracking** for efficient IPC
- **Performance targets:** <5ms input latency, >100MB/s throughput

### Pitfalls (PITFALLS.md)
- **Critical:** Polling waste, DOM rebuild overhead, missing alternate screen
- **Moderate:** Glow rendering cost, shell compatibility, font fallback
- **Phase warnings:** Implement alternate screen before TUI testing

---

## Architecture Decision

**WebGL Renderer over DOM:**
- GPU-accelerated glow effects (bloom shaders)
- Predictable frame times
- Single canvas vs thousands of DOM elements

---

## MVP Scope Recommendation

**Must Have (v1):**
1. WebGL renderer with glow effects
2. Event-driven IPC
3. Alternate screen buffer
4. Tabs and split panes
5. Scrollback with search
6. Ligature support everywhere
7. TOML configuration
8. Shell integration basics

**Defer:**
- Built-in prompt system (complex, validate core first)
- Inline image protocols
- SSH connection profiles

---

## Risk Flags

| Risk | Mitigation |
|------|------------|
| WebGL complexity | Start with basic text, add effects incrementally |
| Input latency | Measure from day 1, optimize hot path |
| Memory growth | Configurable scrollback limits |
| Shell compat | Test bash/zsh/fish throughout |

---

*Research synthesis: 2026-01-24*