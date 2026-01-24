# Architecture Patterns for Terminal Emulators

**Domain:** Terminal Emulator (Tauri 2 + Rust backend + TypeScript frontend)
**Researched:** 2026-01-24

---

## Recommended Architecture

```
+------------------+     +------------------+     +------------------+
|   PTY Process    |     |   Rust Backend   |     |   TS Frontend    |
|   (shell/bash)   |     |                  |     |                  |
|                  |     |  +------------+  |     |  +------------+  |
|   stdin  <-------+-----+--| PTY Writer |  |     |  | Keyboard   |  |
|   stdout --------+-----+->| PTY Reader |  |     |  | Handler    |  |
+------------------+     |  +-----+------+  |     |  +-----+------+  |
                         |        |         |     |        |         |
                         |        v         |     |        v         |
                         |  +------------+  |     |                  |
                         |  | VT Parser  |  | IPC |                  |
                         |  | (vte)      |<------>|                  |
                         |  +-----+------+  |     |                  |
                         |        |         |     |                  |
                         |        v         |     |  +------------+  |
                         |  +------------+  |     |  | Renderer   |  |
                         |  | Screen     |--+---->|  | (WebGL)    |  |
                         |  | Buffer(s)  |  |     |  +------------+  |
                         +------------------+     +------------------+
```

---

## Key Patterns

### Pattern 1: Event-Driven Updates (Not Polling)

**Current Problem:** Frontend polls at 60fps regardless of activity.

**Solution:**
```rust
// Backend emits event when data available
app.emit_all("terminal-update", TerminalUpdateEvent { id, has_data: true });
```

```typescript
// Frontend listens instead of polling
listen("terminal-update", async (event) => {
  const update = await invoke("get_screen_update", { id });
  renderer.applyUpdate(update);
});
```

### Pattern 2: Double Buffer for Alternate Screen

**Critical for vim, less, htop:**
```rust
pub struct Terminal {
    primary_screen: Screen,      // Normal screen with scrollback
    alternate_screen: Screen,    // Alternate screen (no scrollback)
    using_alternate: bool,
}
```

**Escape Sequences:**
- `CSI ?1049h` - Enable alternate screen buffer
- `CSI ?1049l` - Disable alternate screen buffer

### Pattern 3: Dirty Region Tracking

Track which parts of screen changed since last render:
```rust
dirty_rows: Vec<bool>,  // O(1) mark, O(rows) scan
```

Only send changed rows over IPC.

### Pattern 4: Screen Buffer Structure

```rust
struct Screen {
    cells: Vec<Cell>,      // Contiguous memory, cache-friendly
    cols: usize,
    rows: usize,
}

// Ring buffer for scrollback
struct ScrollbackBuffer {
    lines: VecDeque<Vec<Cell>>,
    max_lines: usize,
}
```

### Pattern 5: Input Mode Handling

```rust
struct InputModes {
    cursor_keys_application: bool,  // Arrow keys: ESC O A vs ESC [ A
    keypad_application: bool,       // Numpad modes
    bracketed_paste: bool,          // Wrap pasted text in ESC sequences
    mouse_tracking: MouseMode,
}
```

---

## Anti-Patterns to Avoid

| Anti-Pattern | Why Bad | Instead |
|--------------|---------|---------|
| Continuous polling | Wastes CPU, adds latency | Event-driven updates |
| Full screen serialization | O(rows*cols) on every update | Send only dirty rows |
| DOM per-cell rendering | 1920+ DOM elements for 80x24 | Canvas/WebGL |
| Synchronous IPC | Blocks UI | Async with batching |

---

## Threading Model

**Recommended: Single Reader Thread (Current)**
```
Main Thread         Reader Thread
    |                    |
    |  spawn             |
    +-------------------->
    |                    | loop {
    |                    |   read(pty)
    |                    |   channel.send(data)
    |                    | }
    |                    |
    | channel.recv()     |
    |<-------------------+
    | process(data)      |
```

Upgrade to Reader + Parser threads if profiling shows parser is bottleneck.

---

## Performance Targets

| Metric | Target |
|--------|--------|
| Input latency | < 5ms (keypress to PTY write) |
| Render latency | < 16ms (data to pixels) |
| Throughput | > 100MB/s (`cat large_file`) |
| Memory per terminal | < 10MB (80x24 + 10K scrollback) |
| Startup time | < 100ms |

---

*Architecture research: 2026-01-24*