/**
 * Terminal Renderer - Canvas + DOM hybrid for glow effects
 */

import type { Cell, Color, NamedColor, ScreenState, ScreenUpdate } from './main';

// Synthwave color palette
const COLORS: Record<NamedColor, string> = {
  Black: '#261a3c',
  Red: '#ff4678',
  Green: '#75ff87',
  Yellow: '#fff164',
  Blue: '#639bff',
  Magenta: '#ff6ec6',
  Cyan: '#00ffff',
  White: '#f0ebfa',
  BrightBlack: '#614d7a',
  BrightRed: '#ff6e96',
  BrightGreen: '#91ffa3',
  BrightYellow: '#fff896',
  BrightBlue: '#87b8ff',
  BrightMagenta: '#ff91d7',
  BrightCyan: '#66ffff',
  BrightWhite: '#ffffff',
  Foreground: '#f0ebfa',
  Background: 'transparent',
};

// 256-color palette (simplified - first 16 map to named)
function getIndexedColor(index: number): string {
  if (index < 16) {
    const names: NamedColor[] = [
      'Black', 'Red', 'Green', 'Yellow', 'Blue', 'Magenta', 'Cyan', 'White',
      'BrightBlack', 'BrightRed', 'BrightGreen', 'BrightYellow', 
      'BrightBlue', 'BrightMagenta', 'BrightCyan', 'BrightWhite',
    ];
    return COLORS[names[index]];
  }
  
  if (index < 232) {
    // 216-color cube (6x6x6)
    const i = index - 16;
    const r = Math.floor(i / 36) * 51;
    const g = Math.floor((i % 36) / 6) * 51;
    const b = (i % 6) * 51;
    return `rgb(${r}, ${g}, ${b})`;
  }
  
  // Grayscale
  const gray = (index - 232) * 10 + 8;
  return `rgb(${gray}, ${gray}, ${gray})`;
}

function colorToCSS(color: Color): string {
  if ('Named' in color) {
    return COLORS[color.Named];
  }
  if ('Indexed' in color) {
    return getIndexedColor(color.Indexed);
  }
  if ('Rgb' in color) {
    const [r, g, b] = color.Rgb;
    return `rgb(${r}, ${g}, ${b})`;
  }
  return COLORS.Foreground;
}

// Check if a color should have glow effect
function shouldGlow(color: Color): boolean {
  if ('Named' in color) {
    // Glow for neon colors
    return ['Red', 'Green', 'Yellow', 'Blue', 'Magenta', 'Cyan',
            'BrightRed', 'BrightGreen', 'BrightYellow', 'BrightBlue', 
            'BrightMagenta', 'BrightCyan'].includes(color.Named);
  }
  if ('Rgb' in color) {
    // Glow for bright colors
    const [r, g, b] = color.Rgb;
    return Math.max(r, g, b) > 200;
  }
  return false;
}

export class TerminalRenderer {
  private canvas: HTMLCanvasElement;
  private ctx: CanvasRenderingContext2D;
  private overlay: HTMLElement;
  private cols: number;
  private rows: number;
  private charWidth: number;
  private charHeight: number;
  private cells: Cell[][];
  private cursorX: number = 0;
  private cursorY: number = 0;
  private cursorVisible: boolean = true;
  private cursorElement: HTMLElement | null = null;
  
  constructor(canvas: HTMLCanvasElement, overlay: HTMLElement, cols: number, rows: number) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d')!;
    this.overlay = overlay;
    this.cols = cols;
    this.rows = rows;
    
    // Initialize cell grid
    this.cells = this.createEmptyGrid(cols, rows);
    
    // Calculate character dimensions
    this.charWidth = 0;
    this.charHeight = 0;
    this.measureFont();
    
    // Setup canvas size
    this.setupCanvas();
    
    // Create cursor element
    this.createCursor();
  }
  
  private createEmptyGrid(cols: number, rows: number): Cell[][] {
    const grid: Cell[][] = [];
    for (let y = 0; y < rows; y++) {
      const row: Cell[] = [];
      for (let x = 0; x < cols; x++) {
        row.push({
          char: ' ',
          style: {
            fg: { Named: 'Foreground' as NamedColor },
            bg: { Named: 'Background' as NamedColor },
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            dim: false,
            blink: false,
            reverse: false,
            hidden: false,
          },
        });
      }
      grid.push(row);
    }
    return grid;
  }
  
  private measureFont() {
    this.ctx.font = '13px "Maple Mono NF", "MesloLGS NF", monospace';
    const metrics = this.ctx.measureText('M');
    this.charWidth = metrics.width;
    this.charHeight = 18; // Line height
  }
  
  private setupCanvas() {
    const container = this.canvas.parentElement!;
    const rect = container.getBoundingClientRect();
    
    // Set canvas size (accounting for device pixel ratio for crisp text)
    const dpr = window.devicePixelRatio || 1;
    this.canvas.width = (rect.width - 24) * dpr;
    this.canvas.height = (rect.height - 24) * dpr;
    this.canvas.style.width = `${rect.width - 24}px`;
    this.canvas.style.height = `${rect.height - 24}px`;
    
    this.ctx.scale(dpr, dpr);
    this.ctx.font = '13px "Maple Mono NF", "MesloLGS NF", monospace';
    this.ctx.textBaseline = 'top';
  }
  
  private createCursor() {
    this.cursorElement = document.createElement('div');
    this.cursorElement.className = 'cursor';
    this.cursorElement.style.width = `2px`;
    this.cursorElement.style.height = `${this.charHeight}px`;
    this.overlay.appendChild(this.cursorElement);
  }
  
  private updateCursor() {
    if (!this.cursorElement) return;
    
    this.cursorElement.style.left = `${this.cursorX * this.charWidth}px`;
    this.cursorElement.style.top = `${this.cursorY * this.charHeight}px`;
    this.cursorElement.style.display = this.cursorVisible ? 'block' : 'none';
  }
  
  resize(cols: number, rows: number) {
    this.cols = cols;
    this.rows = rows;
    this.cells = this.createEmptyGrid(cols, rows);
    this.setupCanvas();
  }
  
  renderFullScreen(state: ScreenState) {
    this.cols = state.cols;
    this.rows = state.rows;
    this.cells = state.cells;
    this.cursorX = state.cursor_x;
    this.cursorY = state.cursor_y;
    this.cursorVisible = state.cursor_visible;
    
    this.render();
  }
  
  applyUpdate(update: ScreenUpdate) {
    // Apply dirty rows
    for (const [rowIndex, rowCells] of update.dirty_rows) {
      if (rowIndex < this.cells.length) {
        this.cells[rowIndex] = rowCells;
      }
    }
    
    this.cursorX = update.cursor_x;
    this.cursorY = update.cursor_y;
    this.cursorVisible = update.cursor_visible;
    
    this.render();
  }
  
  private render() {
    // Clear canvas
    this.ctx.clearRect(0, 0, this.canvas.width, this.canvas.height);
    
    // Clear overlay
    this.overlay.innerHTML = '';
    this.createCursor();
    
    // Render each cell
    for (let y = 0; y < this.rows && y < this.cells.length; y++) {
      const row = this.cells[y];
      let rowHtml = '';
      
      for (let x = 0; x < this.cols && x < row.length; x++) {
        const cell = row[x];
        const char = cell.char === ' ' ? '\u00A0' : cell.char; // Non-breaking space
        
        if (cell.style.hidden) {
          rowHtml += `<span class="cell">\u00A0</span>`;
          continue;
        }
        
        const fgColor = cell.style.reverse 
          ? colorToCSS(cell.style.bg) 
          : colorToCSS(cell.style.fg);
        const bgColor = cell.style.reverse 
          ? colorToCSS(cell.style.fg) 
          : colorToCSS(cell.style.bg);
        
        // Build class list
        const classes = ['cell'];
        if (cell.style.bold) classes.push('cell-bold');
        if (cell.style.italic) classes.push('cell-italic');
        if (cell.style.underline) classes.push('cell-underline');
        if (cell.style.dim) classes.push('cell-dim');
        
        // Add glow class based on color
        if (shouldGlow(cell.style.fg) && !cell.style.dim) {
          if ('Named' in cell.style.fg) {
            const colorName = cell.style.fg.Named.toLowerCase();
            if (colorName.includes('red') || colorName.includes('magenta')) {
              classes.push('glow-keyword');
            } else if (colorName.includes('cyan') || colorName.includes('blue')) {
              classes.push('glow-function');
            } else if (colorName.includes('green')) {
              classes.push('glow-string');
            } else if (colorName.includes('yellow')) {
              classes.push('glow-number');
            }
          }
        }
        
        // Build inline styles
        let style = `color: ${fgColor};`;
        if (bgColor !== 'transparent') {
          style += ` background: ${bgColor};`;
        }
        if (cell.style.strikethrough) {
          style += ' text-decoration: line-through;';
        }
        
        rowHtml += `<span class="${classes.join(' ')}" style="${style}">${this.escapeHtml(char)}</span>`;
      }
      
      const rowDiv = document.createElement('div');
      rowDiv.style.height = `${this.charHeight}px`;
      rowDiv.style.lineHeight = `${this.charHeight}px`;
      rowDiv.innerHTML = rowHtml;
      this.overlay.appendChild(rowDiv);
    }
    
    // Update cursor position
    this.updateCursor();
  }
  
  private escapeHtml(text: string): string {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
  }
}
