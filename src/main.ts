/**
 * Synthwave Terminal - Main Entry Point
 */

import './styles.css';
import { invoke, Channel } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { setLiquidGlassEffect } from 'tauri-plugin-liquid-glass-api';
import { TerminalRenderer } from './renderer';
import { setupKeyboardHandler, setBracketedPasteMode } from './keyboard';

// Types matching Rust structs
interface Cell {
  char: string;
  style: CellStyle;
}

interface CellStyle {
  fg: Color;
  bg: Color;
  bold: boolean;
  italic: boolean;
  underline: boolean;
  strikethrough: boolean;
  dim: boolean;
  blink: boolean;
  reverse: boolean;
  hidden: boolean;
}

type Color = 
  | { Named: NamedColor }
  | { Indexed: number }
  | { Rgb: [number, number, number] };

type NamedColor = 
  | 'Black' | 'Red' | 'Green' | 'Yellow' | 'Blue' | 'Magenta' | 'Cyan' | 'White'
  | 'BrightBlack' | 'BrightRed' | 'BrightGreen' | 'BrightYellow' | 'BrightBlue' 
  | 'BrightMagenta' | 'BrightCyan' | 'BrightWhite' | 'Foreground' | 'Background';

interface ScreenState {
  cols: number;
  rows: number;
  cells: Cell[][];
  cursor_x: number;
  cursor_y: number;
  cursor_visible: boolean;
}

interface ScreenUpdate {
  dirty_rows: [number, Cell[]][];
  cursor_x: number;
  cursor_y: number;
  cursor_visible: boolean;
}

// TerminalOutput matches Rust TerminalOutput struct (same as ScreenUpdate + scrollback)
interface TerminalOutput {
  dirty_rows: [number, Cell[]][];
  cursor_x: number;
  cursor_y: number;
  cursor_visible: boolean;
  bracketed_paste_mode: boolean;
  new_scrollback: Cell[][];
  scrollback_len: number;
}

interface CreateTerminalResponse {
  id: number;
  initial_state: ScreenState;
}

// Global state
let terminalId: number | null = null;
let renderer: TerminalRenderer | null = null;
let streamChannel: Channel<TerminalOutput> | null = null;

// Terminal dimension constants (must match renderer)
const CHAR_WIDTH = 8; // 13px font = ~8px wide
const CHAR_HEIGHT = 18; // 18px line height
const CONTAINER_PADDING = 24;
const GLOW_PADDING = 40; // 20px each side

function calculateDimensions(): { cols: number; rows: number } {
  const container = document.getElementById('terminal-container')!;
  const rect = container.getBoundingClientRect();

  const cols = Math.floor((rect.width - CONTAINER_PADDING - GLOW_PADDING) / CHAR_WIDTH);
  const rows = Math.floor((rect.height - CONTAINER_PADDING - GLOW_PADDING) / CHAR_HEIGHT);

  return { cols: Math.max(cols, 80), rows: Math.max(rows, 24) };
}

async function initTerminal(): Promise<void> {
  const { cols, rows } = calculateDimensions();
  
  try {
    const response = await invoke<CreateTerminalResponse>('create_terminal', { cols, rows });
    terminalId = response.id;
    
    // Initialize renderer
    const canvas = document.getElementById('terminal-canvas') as HTMLCanvasElement;
    const overlay = document.getElementById('terminal-overlay')!;
    renderer = new TerminalRenderer(canvas, overlay, cols, rows);
    
    // Render initial state
    renderer.renderFullScreen(response.initial_state);
    
    // Start streaming terminal updates via Channel API
    startTerminalStream();
    
    // Setup keyboard input
    setupKeyboardHandler(async (data: string) => {
      if (terminalId !== null) {
        await invoke('write_to_terminal', { id: terminalId, data });
      }
    });
    
    console.log('Terminal initialized:', terminalId);
  } catch (error) {
    console.error('Failed to create terminal:', error);
  }
}

function handleTerminalUpdate(update: TerminalOutput): void {
  if (!renderer) return;

  if (update.new_scrollback.length > 0) {
    renderer.addScrollback(update.new_scrollback);
  }

  renderer.applyUpdate({
    dirty_rows: update.dirty_rows,
    cursor_x: update.cursor_x,
    cursor_y: update.cursor_y,
    cursor_visible: update.cursor_visible,
  });

  setBracketedPasteMode(update.bracketed_paste_mode);
}

async function startTerminalStream(): Promise<void> {
  if (terminalId === null || renderer === null) return;

  streamChannel = new Channel<TerminalOutput>();
  streamChannel.onmessage = handleTerminalUpdate;

  try {
    await invoke('stream_terminal', { id: terminalId, output: streamChannel });
    console.log('Terminal streaming started');
  } catch (error) {
    console.error('Failed to start terminal stream:', error);
  }
}

async function handleResize(): Promise<void> {
  if (terminalId === null || renderer === null) return;
  
  const { cols, rows } = calculateDimensions();
  
  try {
    await invoke('resize_terminal', { id: terminalId, cols, rows });
    renderer.resize(cols, rows);
  } catch (error) {
    console.error('Resize error:', error);
  }
}

function setupWindowControls(): void {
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
  // Apply liquid glass effect (most transparent variant)
  // Note: macOS dims vibrancy when window loses focus - this is expected behavior
  try {
    await setLiquidGlassEffect({
      tintColor: '#1a112830', // Dark purple tint at 19% opacity
      cornerRadius: 10,
      // Note: No variant = Regular (0), which may have less frost than Clear
    });
    console.log('Liquid glass effect applied with default variant');
  } catch (error) {
    console.warn('Liquid glass not available:', error);
  }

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
  // Channel cleanup is automatic when the invoke returns or connection closes
  streamChannel = null;

  if (terminalId !== null) {
    await invoke('close_terminal', { id: terminalId });
  }
});

// Export types for other modules
export type { Cell, CellStyle, Color, NamedColor, ScreenState, ScreenUpdate };
