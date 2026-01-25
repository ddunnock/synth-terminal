<div align="center">
  <img src="SYNTHTerminal-Logo.png" width="1024" />
</div>

# SYNTH Terminal 🌆

A beautiful, fast terminal emulator with neon glow effects, built with Tauri and Rust.

## Features

- ✨ **Neon Glow Effects** - CSS text-shadow based glow on syntax elements
- 🪟 **macOS Glass Effect** - Native vibrancy/blur behind the terminal
- 🚀 **Fast** - Rust backend with efficient diff-based rendering
- 🎨 **Synthwave '84 Theme** - Matching your VS Code aesthetic
- ⌨️ **Full Terminal Emulation** - VT100/xterm escape sequences
- 🔤 **Ligature Support** - Works with Maple Mono, Fira Code, etc.

## Architecture

```
┌─────────────────────────────────────────────────┐
│           WebView (Tauri/WebKit)                │
│  - DOM-based text rendering with CSS glow       │
│  - Canvas for performance-critical parts        │
│  - Transparent background for glass effect      │
└─────────────────────┬───────────────────────────┘
                      │ IPC (Tauri Commands)
┌─────────────────────▼───────────────────────────┐
│                   Rust Backend                  │
│  ┌─────────────┐ ┌─────────────┐ ┌───────────┐  │
│  │ PTY Manager │ │ VT Parser   │ │  Screen   │  │
│  │ (portable-  │ │ (vte crate) │ │  Buffer   │  │
│  │  pty)       │ │             │ │           │  │
│  └─────────────┘ └─────────────┘ └───────────┘  │
└─────────────────────────────────────────────────┘
```

## Prerequisites

- [Rust](https://rustup.rs/) (1.70+)
- [Node.js](https://nodejs.org/) (18+)
- [pnpm](https://pnpm.io/) (recommended) or npm
- macOS 10.15+ (for glass effect)

## Getting Started

### 1. Install Dependencies

```bash
cd synth-terminal

# Install JS dependencies
pnpm install

# Rust dependencies are handled by Cargo automatically
```

### 2. Development Mode

```bash
# Run in dev mode with hot reload
pnpm tauri dev
```

### 3. Build for Production

```bash
# Build optimized release
pnpm tauri build
```

The built app will be in `src-tauri/target/release/bundle/`.

## Configuration

### Fonts

The terminal uses these fonts in order of preference:
1. Maple Mono NF
2. MesloLGS NF
3. Fira Code
4. System monospace

Install your preferred Nerd Font for best icon support.

### Colors

Colors are defined in `src/styles.css` and `src/renderer.ts`. The default Synthwave palette:

| Color      | Hex       | Usage               |
|------------|-----------|---------------------|
| Background | `#261a3c` | Terminal background |
| Foreground | `#f0ebfa` | Default text        |
| Pink       | `#ff2975` | Keywords, errors    |
| Cyan       | `#00ffff` | Functions, commands |
| Green      | `#75ff87` | Strings, success    |
| Yellow     | `#fff164` | Numbers, warnings   |
| Purple     | `#b026ff` | Prompt elements     |
| Orange     | `#ff6ec6` | Special elements    |

### Glow Effects

Glow is applied via CSS classes in `src/styles.css`:

```css
.glow-keyword {
  color: var(--neon-pink);
  text-shadow: 
    0 0 2px var(--neon-pink),
    0 0 5px var(--neon-pink),
    0 0 10px var(--neon-pink);
}
```

## Project Structure

```
synth-terminal/
├── src/                    # Frontend (TypeScript)
│   ├── main.ts            # Entry point, Tauri integration
│   ├── renderer.ts        # Terminal rendering with glow
│   ├── keyboard.ts        # Keyboard input handling
│   └── styles.css         # Synthwave styles + glow effects
├── src-tauri/             # Backend (Rust)
│   ├── src/
│   │   ├── lib.rs         # Tauri app setup, vibrancy
│   │   ├── main.rs        # Entry point
│   │   ├── pty_manager.rs # PTY handling
│   │   ├── terminal.rs    # VT parser integration
│   │   ├── screen.rs      # Screen buffer
│   │   └── commands.rs    # Tauri commands
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
├── index.html             # HTML entry point
├── package.json           # JS dependencies
└── README.md              # This file
```

## Keyboard Shortcuts

| Shortcut  | Action                    |
|-----------|---------------------------|
| `Cmd+V`   | Paste                     |
| `Cmd+C`   | Copy (when text selected) |
| `Ctrl+C`  | Send SIGINT               |
| `Ctrl+D`  | Send EOF                  |
| `Ctrl+L`  | Clear screen              |
| `Ctrl+A`  | Beginning of line         |
| `Ctrl+E`  | End of line               |

## Performance Tips

1. **Diff-based updates**: Only changed rows are sent to the frontend
2. **RequestAnimationFrame**: Updates synced to display refresh
3. **Binary IPC**: Consider switching to MessagePack for high-throughput scenarios
4. **Canvas fallback**: For extreme performance needs, switch to pure Canvas rendering (loses glow)

## TODO / Roadmap

- [ ] Tabs support
- [ ] Split panes
- [ ] Search in scrollback
- [ ] Configurable keybindings
- [ ] Settings UI
- [ ] Themes (more than Synthwave)
- [ ] Shell integration (semantic prompts)
- [ ] Clickable URLs
- [ ] Image support (iTerm2 protocol)

## Troubleshooting

### Glass effect not working

Make sure you're on macOS 10.15+ and have transparency enabled in System Preferences.

### Font not rendering correctly

Install a Nerd Font and update the font-family in `styles.css`.

### Slow performance

1. Try reducing the glow effect intensity in CSS
2. Increase the polling interval in `main.ts`
3. Consider disabling the DOM overlay and using pure Canvas

## License

GPL-3.0 - See [LICENSE](LICENSE) for details.

## Credits

- [Tauri](https://tauri.app/) - App framework
- [vte](https://github.com/alacritty/vte) - Terminal parser (from Alacritty)
- [portable-pty](https://github.com/AquariusPower/portable-pty) - Cross-platform PTY
- [SynthWave '84](https://github.com/robb0wen/synthwave-vscode) - Color inspiration
