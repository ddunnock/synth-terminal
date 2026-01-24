# Phase 1: Core Terminal - Research

**Researched:** 2026-01-24
**Domain:** Terminal emulation with Tauri 2, VT/ANSI parsing, PTY management
**Confidence:** HIGH

## Summary

This research addresses the core technical requirements for building a solid terminal emulator foundation in a Tauri 2 application. The current codebase already has the basics (PTY via `portable-pty`, VT parsing via `vte` 0.15), but uses inefficient polling and lacks critical features like alternate screen buffer.

The primary architectural change needed is **event-driven IPC** instead of requestAnimationFrame polling. Tauri 2 provides two mechanisms: the event system (`emit`/`emit_to`) and the Channel API. For terminal output streaming, the **Channel API is recommended** as it's designed for high-throughput ordered data delivery, used internally by Tauri for child process output and WebSocket messages.

The second critical gap is **alternate screen buffer** implementation (DEC Private Mode 1049), which is required for TUI applications like vim, htop, and less to work correctly without corrupting scrollback history.

**Primary recommendation:** Replace polling with Tauri Channel-based streaming, implement alternate screen buffer before any TUI app testing, and add scrolling regions (DECSTBM) for proper cursor movement.

## Standard Stack

The established libraries/tools for this domain:

### Core (Already in Use - Keep)
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `vte` | 0.15.0 | VT/ANSI escape sequence parser | Used by Alacritty, industry standard |
| `portable-pty` | 0.9.0 | Cross-platform PTY abstraction | Used by wezterm, handles macOS/Linux/Windows |
| `crossbeam-channel` | 0.5.x | PTY reader thread communication | Lock-free bounded channels |
| `parking_lot` | 0.12.x | Synchronization primitives | Faster than std Mutex |
| `unicode-width` | 0.2.x | Character width calculation | Handles CJK, emoji properly |

### Supporting (Already in Use - Keep)
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `tokio` | 1.49.x | Async runtime | Tauri async commands |
| `serde` | 1.0.x | Serialization | IPC data structures |
| `thiserror` | 2.0.x | Error handling | Clean error types |
| `tracing` | 0.1.x | Logging | Debug unhandled sequences |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `portable-pty` | `pty-process` | `pty-process` has native async support but less mature |
| Tauri events | Tauri channels | Channels are faster for streaming, use channels |
| Custom VT parser | `vte` | Never hand-roll VT parsing, too many edge cases |

**Installation:** No new dependencies required. Existing Cargo.toml is complete.

## Architecture Patterns

### Recommended Project Structure
```
src-tauri/src/
├── main.rs              # Entry point, setup
├── lib.rs               # Crate root
├── commands.rs          # Tauri commands (IPC boundary)
├── terminal.rs          # Terminal state machine (vte::Perform)
├── screen.rs            # Screen buffer(s) + dirty tracking
├── pty_manager.rs       # PTY lifecycle + reader thread
└── input_modes.rs       # NEW: bracketed paste, cursor keys modes
```

### Pattern 1: Event-Driven IPC with Tauri Channels

**What:** Replace polling with Tauri's Channel API for streaming PTY output to frontend.

**When to use:** Always - this is the recommended approach for streaming data.

**Example:**
```rust
// Source: https://v2.tauri.app/develop/calling-rust/
use tauri::ipc::Channel;

#[derive(Clone, serde::Serialize)]
struct TerminalOutput {
    dirty_rows: Vec<(usize, Vec<Cell>)>,
    cursor_x: usize,
    cursor_y: usize,
    cursor_visible: bool,
}

#[tauri::command]
async fn stream_terminal(
    state: State<'_, AppState>,
    id: u32,
    output: Channel<TerminalOutput>,
) -> Result<(), TerminalError> {
    let rx = state.get_output_receiver(id)?;

    // Spawn task to stream updates
    tauri::async_runtime::spawn(async move {
        while let Ok(data) = rx.recv() {
            // Process through terminal emulator
            let update = process_and_get_dirty(data);
            if output.send(update).is_err() {
                break; // Frontend disconnected
            }
        }
    });

    Ok(())
}
```

```typescript
// Frontend: src/main.ts
import { invoke, Channel } from '@tauri-apps/api/core';

const channel = new Channel<ScreenUpdate>();
channel.onmessage = (update) => {
    renderer.applyUpdate(update);
};

await invoke('stream_terminal', { id: terminalId, output: channel });
```

### Pattern 2: Dual Screen Buffer Architecture

**What:** Maintain separate primary and alternate screen buffers.

**When to use:** Required for TUI apps (vim, htop, less).

**Example:**
```rust
// Source: VT100/xterm specification
pub struct Terminal {
    parser: vte::Parser,
    primary_screen: Screen,      // Has scrollback
    alternate_screen: Screen,    // No scrollback, exact viewport size
    using_alternate: bool,

    // Cursor state is per-screen (saved separately)
    primary_cursor_state: SavedCursorState,
    alternate_cursor_state: SavedCursorState,
}

impl Terminal {
    fn switch_to_alternate(&mut self) {
        // Save primary cursor state
        self.primary_cursor_state = self.primary_screen.save_cursor();
        self.using_alternate = true;
        // Clear alternate screen on entry
        self.alternate_screen.clear();
    }

    fn switch_to_primary(&mut self) {
        self.using_alternate = false;
        // Restore primary cursor state
        self.primary_screen.restore_cursor(&self.primary_cursor_state);
    }

    fn active_screen(&self) -> &Screen {
        if self.using_alternate { &self.alternate_screen } else { &self.primary_screen }
    }

    fn active_screen_mut(&mut self) -> &mut Screen {
        if self.using_alternate { &mut self.alternate_screen } else { &mut self.primary_screen }
    }
}
```

### Pattern 3: Dirty Row Tracking with Vec<bool>

**What:** Track which rows changed since last render, send only dirty rows over IPC.

**When to use:** Always - fundamental optimization for IPC performance.

**Example:**
```rust
// Already implemented in screen.rs, but verify it's used correctly
pub struct Screen {
    cells: Vec<Vec<Cell>>,
    dirty_rows: Vec<bool>,  // O(1) mark, O(rows) scan
    // ...
}

impl Screen {
    fn write_char(&mut self, c: char) {
        // ... write to cells ...
        self.dirty_rows[self.cursor_y] = true;  // Mark dirty
    }

    fn take_dirty_rows(&mut self) -> Vec<(usize, Vec<Cell>)> {
        let mut result = Vec::new();
        for (y, dirty) in self.dirty_rows.iter_mut().enumerate() {
            if *dirty {
                result.push((y, self.cells[y].clone()));
                *dirty = false;
            }
        }
        result
    }
}
```

### Pattern 4: Scrolling Region Implementation (DECSTBM)

**What:** Implement CSI Ps ; Ps r for scrolling regions.

**When to use:** Required for vim, less, and many TUI apps.

**Example:**
```rust
// Source: https://ghostty.org/docs/vt/csi/decstbm
pub struct Screen {
    scroll_top: usize,     // Default: 0
    scroll_bottom: usize,  // Default: rows - 1
    // ...
}

impl Screen {
    /// Set scrolling region (DECSTBM)
    /// CSI t ; b r - set scroll region from row t to row b (1-indexed)
    fn set_scroll_region(&mut self, top: usize, bottom: usize) {
        // Convert from 1-indexed to 0-indexed
        let top = top.saturating_sub(1);
        let bottom = if bottom == 0 { self.rows - 1 } else { bottom.saturating_sub(1) };

        // Validate: must be at least 2 rows
        if bottom > top && bottom < self.rows {
            self.scroll_top = top;
            self.scroll_bottom = bottom;
        }

        // Side effect: move cursor to top-left
        self.cursor_x = 0;
        self.cursor_y = self.scroll_top;  // Or 0 if origin mode disabled
    }

    fn scroll_up(&mut self, n: usize) {
        // Only scroll within the scroll region
        for _ in 0..n {
            // Move line at scroll_top to scrollback (if primary screen)
            // Shift lines up within region
            // Clear line at scroll_bottom
        }
    }
}
```

### Anti-Patterns to Avoid

- **Polling for updates:** Frontend should never poll. Backend pushes via Channel.
- **Full screen serialization:** Never serialize entire screen. Only dirty rows.
- **Single screen buffer:** Always have primary + alternate buffers.
- **Synchronous IPC for streaming:** Use async commands with channels.
- **Blocking PTY reads on main thread:** Always use dedicated reader thread.

## Don't Hand-Roll

Problems that look simple but have existing solutions:

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| VT/ANSI parsing | Custom state machine | `vte` crate | 100s of edge cases, years of fixes |
| PTY management | Raw libc/WinAPI | `portable-pty` | Cross-platform is hard |
| Unicode width | Simple char count | `unicode-width` | CJK, emoji, combining marks |
| Channel sync | Custom mutex/condvar | `crossbeam-channel` | Lock-free, bounded backpressure |
| Color conversion | Manual 256->RGB | Lookup table | 256-color palette is standard |

**Key insight:** Terminal emulation has decades of accumulated edge cases. Every hand-rolled solution will miss something that breaks a real application. Use established crates.

## Common Pitfalls

### Pitfall 1: Polling Instead of Event-Driven Updates

**What goes wrong:** Frontend polls at 60fps regardless of PTY activity, wasting CPU and adding latency.

**Why it happens:** Easy to implement with requestAnimationFrame, familiar pattern.

**How to avoid:** Use Tauri Channel API. Backend pushes when data arrives.

**Warning signs:** High CPU usage when terminal is idle, > 5ms input latency.

### Pitfall 2: Missing Alternate Screen Buffer

**What goes wrong:** vim, less, htop corrupt terminal scrollback. After exiting vim, history is gone.

**Why it happens:** Seems optional, not tested with TUI apps early.

**How to avoid:** Implement CSI ?1049h/l before testing any TUI application.

**Warning signs:** "vim exits cleanly" test fails, scrollback lost after running htop.

### Pitfall 3: Incorrect Scrolling Region Behavior

**What goes wrong:** Cursor movement wraps incorrectly, vim status line bleeds into content.

**Why it happens:** DECSTBM has subtle side effects (cursor reset, per-buffer state).

**How to avoid:**
- Scrolling regions are per-buffer (primary vs alternate have separate regions)
- DECSTBM resets cursor position
- scroll_up/scroll_down only affect region, not whole screen

**Warning signs:** vim status bar corrupted, less pagination broken.

### Pitfall 4: Cursor Save/Restore Not Per-Buffer

**What goes wrong:** Cursor position lost when switching between primary and alternate screens.

**Why it happens:** Single saved cursor state shared between buffers.

**How to avoid:** Each screen buffer has its own saved cursor state.

**Warning signs:** After exiting vim, cursor is in wrong position.

### Pitfall 5: Input Latency from Async Chain

**What goes wrong:** Keypress to echo takes > 20ms, feels sluggish.

**Why it happens:** Each async hop adds latency: JS -> IPC -> Rust -> PTY -> back.

**How to avoid:**
- Write to PTY immediately (don't batch)
- Use non-blocking channel send
- Measure end-to-end with Typometer

**Warning signs:** Typing feels laggy, especially with fast typing.

### Pitfall 6: Bracketed Paste Mode Not Implemented

**What goes wrong:** Pasting multi-line text into vim causes indentation cascade.

**Why it happens:** Terminal doesn't wrap paste with ESC[200~ and ESC[201~.

**How to avoid:** Implement CSI ?2004h/l and wrap paste events.

**Warning signs:** Pasted code gets progressively more indented.

## Code Examples

Verified patterns from official sources:

### CSI ?1049h/l - Alternate Screen Buffer Switch
```rust
// Source: xterm ctlseqs, https://invisible-island.net/xterm/ctlseqs/ctlseqs.html
// In csi_dispatch match:
('h', [b'?']) => {
    for param in &params {
        match param {
            1049 => {
                // Enter alternate screen: save cursor, switch, clear
                self.primary_cursor_state = self.primary_screen.save_cursor();
                self.using_alternate = true;
                self.alternate_screen.clear();
            }
            25 => self.active_screen_mut().set_cursor_visible(true),
            2004 => self.bracketed_paste_mode = true,
            // ... other modes
            _ => {}
        }
    }
}
('l', [b'?']) => {
    for param in &params {
        match param {
            1049 => {
                // Exit alternate screen: switch, restore cursor
                self.using_alternate = false;
                self.primary_screen.restore_cursor(&self.primary_cursor_state);
            }
            25 => self.active_screen_mut().set_cursor_visible(false),
            2004 => self.bracketed_paste_mode = false,
            _ => {}
        }
    }
}
```

### DECSC/DECRC - Cursor Save/Restore
```rust
// Source: https://ghostty.org/docs/vt/esc/decsc
// ESC 7 = save cursor, ESC 8 = restore cursor

#[derive(Default, Clone)]
struct SavedCursorState {
    x: usize,
    y: usize,
    style: CellStyle,
    // Also: character sets, origin mode, pending wrap state
}

// In esc_dispatch:
(b'7', []) => {
    // DECSC - Save Cursor
    let state = SavedCursorState {
        x: self.active_screen().cursor_x,
        y: self.active_screen().cursor_y,
        style: self.active_screen().current_style.clone(),
    };
    if self.using_alternate {
        self.alternate_cursor_state = state;
    } else {
        self.primary_cursor_state = state;
    }
}
(b'8', []) => {
    // DECRC - Restore Cursor
    let state = if self.using_alternate {
        &self.alternate_cursor_state
    } else {
        &self.primary_cursor_state
    };
    let screen = self.active_screen_mut();
    screen.cursor_x = state.x;
    screen.cursor_y = state.y;
    screen.current_style = state.style.clone();
}
```

### Frontend Channel Listener
```typescript
// Source: https://v2.tauri.app/develop/calling-rust/
import { invoke, Channel } from '@tauri-apps/api/core';

interface TerminalOutput {
    dirty_rows: [number, Cell[]][];
    cursor_x: number;
    cursor_y: number;
    cursor_visible: boolean;
}

async function startTerminalStream(terminalId: number) {
    const channel = new Channel<TerminalOutput>();

    channel.onmessage = (update: TerminalOutput) => {
        renderer.applyUpdate(update);
    };

    // Start streaming - this call returns immediately
    await invoke('stream_terminal', {
        id: terminalId,
        output: channel
    });
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| requestAnimationFrame polling | Tauri Channel streaming | Tauri 2.0 (2024) | Lower latency, lower CPU |
| emit_all() for events | emit() / emit_to() | Tauri 2.0 (2024) | API change, check code |
| Single screen buffer | Primary + Alternate | Always required | TUI apps work correctly |
| Fixed scroll region | DECSTBM (CSI r) | VT100 (1978) | Required for vim/less |

**Deprecated/outdated:**
- Tauri v1 `emit_all()`: Use Tauri v2 `emit()` or channels instead
- Synchronous IPC: Use async commands with channels for streaming

## Open Questions

Things that couldn't be fully resolved:

1. **Optimal batch size for dirty row updates**
   - What we know: Sending individual rows has IPC overhead, but batching adds latency
   - What's unclear: Optimal batch threshold (1 row? 5 rows? time-based?)
   - Recommendation: Start with no batching (send immediately), measure latency

2. **Scrollback compression for memory efficiency**
   - What we know: 10K lines at 200 cols = ~8MB uncompressed (current implementation)
   - What's unclear: Best compression approach (RLE? LZ4? only compress old lines?)
   - Recommendation: Defer to Phase 5 unless memory becomes issue

3. **Input latency measurement tooling**
   - What we know: Typometer can measure end-to-end latency
   - What's unclear: How to integrate automated latency testing into CI
   - Recommendation: Manual Typometer testing initially, document baseline

## Sources

### Primary (HIGH confidence)
- [Tauri 2 Calling Frontend](https://v2.tauri.app/develop/calling-frontend/) - Event emission API
- [Tauri 2 Calling Rust](https://v2.tauri.app/develop/calling-rust/) - Channel API for streaming
- [vte crate docs](https://docs.rs/vte/0.15.0/vte/) - Perform trait, csi_dispatch
- [portable-pty docs](https://docs.rs/portable-pty/latest/portable_pty/) - PTY API
- [Ghostty DECSTBM](https://ghostty.org/docs/vt/csi/decstbm) - Scrolling region specification
- [Ghostty DECSC](https://ghostty.org/docs/vt/esc/decsc) - Cursor save specification
- [XTerm ctlseqs](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) - Canonical VT reference

### Secondary (MEDIUM confidence)
- [Long-running tasks in Tauri v2](https://sneakycrow.dev/blog/2024-05-12-running-async-tasks-in-tauri-v2) - AppHandle pattern
- [Terminal Latency Analysis](https://danluu.com/term-latency/) - Latency measurement methodology
- [Alacritty GitHub](https://github.com/alacritty/alacritty) - Reference implementation architecture
- [Bracketed Paste Mode](https://cirw.in/blog/bracketed-paste) - Implementation details

### Tertiary (LOW confidence)
- xterm.js issues on alternate screen buffer behavior - community discussion

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH - Using same crates as Alacritty/wezterm
- Architecture (event-driven IPC): HIGH - Official Tauri 2 documentation
- Architecture (alternate screen): HIGH - VT100 spec, multiple sources
- Pitfalls: MEDIUM - Based on research and codebase analysis
- Code examples: MEDIUM - Adapted from official docs, not tested

**Research date:** 2026-01-24
**Valid until:** 60 days (stable domain, infrequent changes)
