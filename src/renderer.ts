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

// Check if a color is white/light gray (for default glow)
function isWhitish(color: Color): boolean {
  if ('Named' in color) {
    return ['White', 'BrightWhite', 'Foreground'].includes(color.Named);
  }
  if ('Indexed' in color) {
    const idx = color.Indexed;
    // Standard white (7) or bright white (15)
    if (idx === 7 || idx === 15) return true;
    // Grayscale range (232-255), pick lighter ones (>240)
    if (idx >= 240 && idx <= 255) return true;
    return false;
  }
  if ('Rgb' in color) {
    const [r, g, b] = color.Rgb;
    // All channels high and similar = whitish
    const min = Math.min(r, g, b);
    const max = Math.max(r, g, b);
    return min > 180 && (max - min) < 40;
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

    // Fallback if font measurement fails
    if (this.charWidth <= 0 || !Number.isFinite(this.charWidth)) {
      console.warn('[renderer] Font measurement failed, using fallback width of 8px');
      this.charWidth = 8;
    }
    console.log('[renderer] Font measured:', this.charWidth, 'x', this.charHeight);
  }
  
  private setupCanvas() {
    const container = this.canvas.parentElement!;
    const rect = container.getBoundingClientRect();
    console.log('[renderer] Container rect:', rect.width, 'x', rect.height);

    // Set canvas size (accounting for device pixel ratio for crisp text)
    const dpr = window.devicePixelRatio || 1;
    this.canvas.width = (rect.width - 24) * dpr;
    this.canvas.height = (rect.height - 24) * dpr;
    this.canvas.style.width = `${rect.width - 24}px`;
    this.canvas.style.height = `${rect.height - 24}px`;
    console.log('[renderer] Canvas size:', this.canvas.width, 'x', this.canvas.height, 'at dpr', dpr);

    // Reset transform before scaling (prevents cumulative scaling on resize)
    this.ctx.setTransform(1, 0, 0, 1, 0, 0);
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

    const left = this.cursorX * this.charWidth;
    const top = this.cursorY * this.charHeight;
    console.log(`[renderer] cursor position: (${this.cursorX}, ${this.cursorY}) -> (${left}px, ${top}px), visible: ${this.cursorVisible}`);

    this.cursorElement.style.left = `${left}px`;
    this.cursorElement.style.top = `${top}px`;
    this.cursorElement.style.display = this.cursorVisible ? 'block' : 'none';
  }
  
  resize(cols: number, rows: number) {
    this.cols = cols;
    this.rows = rows;
    this.cells = this.createEmptyGrid(cols, rows);
    this.setupCanvas();
  }
  
  renderFullScreen(state: ScreenState) {
    console.log('[renderer] renderFullScreen:', state.cols, 'x', state.rows, 'cursor at', state.cursor_x, state.cursor_y);
    this.cols = state.cols;
    this.rows = state.rows;
    this.cells = state.cells;
    this.cursorX = state.cursor_x;
    this.cursorY = state.cursor_y;
    this.cursorVisible = state.cursor_visible;

    this.render();
  }

  applyUpdate(update: ScreenUpdate) {
    console.log('[renderer] applyUpdate:', update.dirty_rows.length, 'dirty rows, cursor at', update.cursor_x, update.cursor_y);
    // Apply dirty rows
    for (const [rowIndex, rowCells] of update.dirty_rows) {
      if (rowIndex < this.cells.length) {
        this.cells[rowIndex] = rowCells;
        // Log first non-empty cell in this row
        const nonEmpty = rowCells.find(c => c.char !== ' ');
        if (nonEmpty) {
          console.log('[renderer] Row', rowIndex, 'has content, first char:', nonEmpty.char);
        }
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

    // Clear overlay (use removeChild to avoid innerHTML)
    while (this.overlay.firstChild) {
      this.overlay.removeChild(this.overlay.firstChild);
    }
    this.createCursor();

    console.log('[renderer] render() called, charWidth:', this.charWidth, 'charHeight:', this.charHeight, 'cells:', this.cells.length, 'x', this.cells[0]?.length);

    // Render each cell
    for (let y = 0; y < this.rows && y < this.cells.length; y++) {
      const row = this.cells[y];
      let rowHtml = '';
      
      for (let x = 0; x < this.cols && x < row.length; x++) {
        const cell = row[x];
        const char = cell.char === ' ' ? '\u00A0' : cell.char; // Non-breaking space
        
        if (cell.style.hidden) {
          rowHtml += `<span class="cell" style="width: ${this.charWidth}px;">\u00A0</span>`;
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
        if (!cell.style.dim) {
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
            } else if (isWhitish(cell.style.fg)) {
              classes.push('glow-default');
            }
          } else if (isWhitish(cell.style.fg)) {
            // Indexed or RGB white-ish colors get default glow
            classes.push('glow-default');
          } else if (shouldGlow(cell.style.fg)) {
            // Other bright RGB colors get default glow
            classes.push('glow-default');
          }
        }
        
        // Build inline styles - width is critical for monospace alignment
        let style = `color: ${fgColor}; width: ${this.charWidth}px;`;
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
