/**
 * Synthwave Terminal - xterm.js Integration
 */

import { invoke, Channel } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { WebglAddon } from '@xterm/addon-webgl';
import '@xterm/xterm/css/xterm.css';

// Raw terminal output from Rust (base64 encoded)
interface RawTerminalOutput {
  data: string; // base64 encoded bytes
}

interface CreateTerminalResponse {
  id: number;
  initial_state: unknown; // We don't use this with xterm.js
}

// Synthwave color palette for xterm.js
const SYNTHWAVE_THEME = {
  background: 'transparent', // Let the glass effect show through
  foreground: '#f0ebfa',
  cursor: '#ff2975',
  cursorAccent: '#261a3c',
  selectionBackground: 'rgba(176, 38, 255, 0.4)',
  selectionForeground: '#ffffff',

  // ANSI colors
  black: '#261a3c',
  red: '#ff4678',
  green: '#75ff87',
  yellow: '#fff164',
  blue: '#639bff',
  magenta: '#ff6ec6',
  cyan: '#00ffff',
  white: '#f0ebfa',

  // Bright ANSI colors
  brightBlack: '#614d7a',
  brightRed: '#ff6e96',
  brightGreen: '#91ffa3',
  brightYellow: '#fff896',
  brightBlue: '#87b8ff',
  brightMagenta: '#ff91d7',
  brightCyan: '#66ffff',
  brightWhite: '#ffffff',
};

// Global state
let terminalId: number | null = null;
let terminal: Terminal | null = null;
let fitAddon: FitAddon | null = null;
let streamChannel: Channel<RawTerminalOutput> | null = null;

// Debug logging
function debugLog(...args: unknown[]) {
  const msg = args.map(a => typeof a === 'object' ? JSON.stringify(a) : String(a)).join(' ');
  console.log('[synthwave]', msg);
}

// Initialize terminal
async function initTerminal() {
  const container = document.getElementById('terminal-container');
  if (!container) {
    debugLog('Terminal container not found');
    return;
  }

  // Create xterm.js terminal with synthwave theme
  terminal = new Terminal({
    theme: SYNTHWAVE_THEME,
    fontFamily: '"Maple Mono NF", "MesloLGS NF", "Fira Code", monospace',
    fontSize: 13,
    lineHeight: 1.4,
    cursorStyle: 'bar',
    cursorBlink: true,
    allowTransparency: true,
    scrollback: 10000,
  });

  // Create fit addon for auto-sizing
  fitAddon = new FitAddon();
  terminal.loadAddon(fitAddon);

  // Open terminal in container
  terminal.open(container);

  // Try to load WebGL addon for better performance
  try {
    const webglAddon = new WebglAddon();
    terminal.loadAddon(webglAddon);
    debugLog('WebGL renderer loaded');
  } catch (e) {
    debugLog('WebGL not available, using canvas renderer');
  }

  // Fit terminal to container
  fitAddon.fit();
  const dims = { cols: terminal.cols, rows: terminal.rows };
  debugLog('Terminal dimensions:', dims.cols, 'x', dims.rows);

  try {
    // Create PTY in Rust backend
    const response = await invoke<CreateTerminalResponse>('create_terminal', {
      cols: dims.cols,
      rows: dims.rows,
    });
    terminalId = response.id;
    debugLog('Terminal created with id:', terminalId);

    // Start raw PTY streaming
    await startRawStream();

    // Handle keyboard input - send to PTY
    terminal.onData((data: string) => {
      if (terminalId !== null) {
        invoke('write_to_terminal', { id: terminalId, data });
      }
    });

    // Handle binary data (for special keys)
    terminal.onBinary((data: string) => {
      if (terminalId !== null) {
        invoke('write_to_terminal', { id: terminalId, data });
      }
    });

    debugLog('Terminal fully initialized');
  } catch (error) {
    debugLog('Failed to create terminal:', error);
    terminal.write(`\r\n\x1b[31mTerminal initialization failed: ${error}\x1b[0m\r\n`);
  }
}

// Start raw PTY output streaming
async function startRawStream() {
  if (terminalId === null || terminal === null) return;

  streamChannel = new Channel<RawTerminalOutput>();

  streamChannel.onmessage = (output: RawTerminalOutput) => {
    if (terminal) {
      // Decode base64 to bytes and write to xterm
      const bytes = Uint8Array.from(atob(output.data), c => c.charCodeAt(0));
      terminal.write(bytes);
    }
  };

  try {
    await invoke('stream_terminal_raw', { id: terminalId, output: streamChannel });
    debugLog('Raw stream started');
  } catch (error) {
    debugLog('Failed to start raw stream:', error);
  }
}

// Handle window resize
async function handleResize() {
  if (terminalId === null || terminal === null || fitAddon === null) return;

  fitAddon.fit();
  const dims = { cols: terminal.cols, rows: terminal.rows };

  try {
    await invoke('resize_terminal', { id: terminalId, cols: dims.cols, rows: dims.rows });
    debugLog('Resized to:', dims.cols, 'x', dims.rows);
  } catch (error) {
    debugLog('Resize error:', error);
  }
}

// Setup window controls
function setupWindowControls() {
  const appWindow = getCurrentWindow();

  document.querySelector('.titlebar-btn.close')?.addEventListener('click', () => {
    appWindow.close();
  });

  document.querySelector('.titlebar-btn.minimize')?.addEventListener('click', () => {
    appWindow.minimize();
  });

  document.querySelector('.titlebar-btn.maximize')?.addEventListener('click', async () => {
    if (await appWindow.isMaximized()) {
      appWindow.unmaximize();
    } else {
      appWindow.maximize();
    }
  });
}

// Main initialization
document.addEventListener('DOMContentLoaded', async () => {
  setupWindowControls();
  await initTerminal();

  // Handle resize with debouncing
  let resizeTimeout: number | null = null;
  window.addEventListener('resize', () => {
    if (resizeTimeout) clearTimeout(resizeTimeout);
    resizeTimeout = window.setTimeout(handleResize, 100);
  });
});

// Cleanup on unload
window.addEventListener('beforeunload', async () => {
  streamChannel = null;
  if (terminalId !== null) {
    await invoke('close_terminal', { id: terminalId });
  }
});