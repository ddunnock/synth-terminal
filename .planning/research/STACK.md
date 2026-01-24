# Technology Stack Best Practices

**Project:** Synthwave Terminal
**Domain:** macOS Terminal Emulator with GPU-Accelerated Glow Effects
**Researched:** 2026-01-24

---

## Executive Summary

This research analyzes stack best practices for building a high-performance macOS terminal emulator with SynthWave aesthetic effects. The existing codebase uses Tauri 2 + Rust + TypeScript with `vte` and `portable-pty` crates, which is a solid foundation.

**Key Recommendations:**
1. **Rendering**: Migrate from DOM-heavy rendering to WebGL for GPU-accelerated glow effects
2. **IPC**: Switch from polling to event-based updates for lower latency
3. **Fonts**: Add HarfBuzz for proper ligature shaping

---

## Current Stack Analysis

### What's Already Good

| Component | Technology | Assessment |
|-----------|------------|------------|
| Framework | Tauri 2 | Excellent - Rust performance + native webview |
| VT Parser | `vte` 0.13 | Industry standard (Alacritty uses it) |
| PTY | `portable-pty` 0.8 | Solid cross-platform abstraction |
| Async | tokio + crossbeam | Correct approach for PTY I/O |
| Serialization | serde + MessagePack | Good binary IPC choice |

### What Needs Improvement

| Area | Current | Problem | Recommendation |
|------|---------|---------|----------------|
| Rendering | DOM + Canvas hybrid | Full DOM rebuild each frame | WebGL renderer |
| IPC | Polling at 60fps | Wasted CPU, latency | Event-based push |
| Font rendering | Basic Canvas | No ligature support | HarfBuzz + glyph atlas |
| Glow effects | CSS text-shadow | Limited, no bloom | WebGL shaders |

---

## Recommended Stack Additions

### Rendering: WebGL for Terminal + Effects

**Why WebGL over current approach:**
- **Performance**: GPU batches character draws; DOM creates thousands of elements
- **Glow effects**: Fragment shaders can do real bloom/glow; CSS limited to text-shadow
- **Font atlas**: Pre-render glyphs to texture atlas; GPU draws from atlas
- **Consistent latency**: No DOM reflow, predictable frame times

**Implementation approach:**
- Custom WebGL renderer (recommended for full control over glow effects)
- Two-pass bloom: render terminal, extract bright pixels, blur, composite

### Font Rendering: Glyph Atlas with HarfBuzz

**Why HarfBuzz:**
- Proper ligature support (fi, fl, ->, =>, etc.)
- Complex script support
- Used by Chrome, Firefox, FreeType

**Options:**
- Browser canvas for glyph rasterization (simplest)
- Rust-side with `fontdue`/`ab_glyph` (highest quality)
- HarfBuzz WASM for shaping (recommended balance)

### Tauri 2 Best Practices

**IPC Optimization - Event-based instead of polling:**
```rust
// Backend pushes when data available:
app_handle.emit("terminal-output", ScreenUpdate { ... })?;
```

```typescript
// Frontend listens:
listen("terminal-output", (event) => {
  renderer.applyUpdate(event.payload);
});
```

---

## Migration Path

### Phase 1: Event-Based IPC (Quick Win)
- Add Tauri event emission when PTY has data
- Frontend listens instead of polls
- Keep existing renderer for now

### Phase 2: WebGL Renderer Foundation
- Create WebGL context in canvas
- Implement glyph atlas (browser canvas -> texture)
- Basic character rendering with instancing

### Phase 3: Bloom/Glow Effects
- Multi-pass FBO setup
- Bright pixel extraction + blur
- Composite with glow

### Phase 4: Font Ligatures
- Integrate HarfBuzz
- Shape text before rendering
- Update glyph atlas with ligature glyphs

---

## Recommended Dependencies

### Rust
```toml
# Keep existing + add:
toml = "0.8"        # Configuration
directories = "5"   # XDG/app directories
fontdue = "0.8"     # Font rasterization (optional)
```

### Frontend
```json
{
  "dependencies": {
    "@tauri-apps/api": "^2.0.0"
    // WebGL is native browser API
  }
}
```

---

*Stack research: 2026-01-24*