/**
 * Terminal Renderer - Pure Canvas with shadowBlur glow effects
 *
 * Uses multi-pass canvas rendering for neon glow:
 * 1. Outer glow (diffuse, low alpha)
 * 2. Middle glow (concentrated)
 * 3. Inner glow (hot center)
 * 4. Sharp text on top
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

// Glow colors for different color categories
const GLOW_COLORS: Record<string, string> = {
  red: '#ff4678',
  magenta: '#ff6ec6',
  cyan: '#00ffff',
  blue: '#639bff',
  green: '#75ff87',
  yellow: '#fff164',
  white: '#a8c8ff', // Subtle blue tint for white
};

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
    const i = index - 16;
    const r = Math.floor(i / 36) * 51;
    const g = Math.floor((i % 36) / 6) * 51;
    const b = (i % 6) * 51;
    return `rgb(${r}, ${g}, ${b})`;
  }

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

// Get glow color category for a color
function getGlowColor(color: Color): string {
  if ('Named' in color) {
    const name = color.Named.toLowerCase();
    if (name.includes('red')) return GLOW_COLORS.red;
    if (name.includes('magenta')) return GLOW_COLORS.magenta;
    if (name.includes('cyan')) return GLOW_COLORS.cyan;
    if (name.includes('blue')) return GLOW_COLORS.blue;
    if (name.includes('green')) return GLOW_COLORS.green;
    if (name.includes('yellow')) return GLOW_COLORS.yellow;
    if (name.includes('white') || name === 'foreground') return GLOW_COLORS.white;
  }
  if ('Indexed' in color) {
    const idx = color.Indexed;
    if (idx === 7 || idx === 15 || idx >= 240) return GLOW_COLORS.white;
  }
  if ('Rgb' in color) {
    const [r, g, b] = color.Rgb;
    // Whitish colors
    if (Math.min(r, g, b) > 180) return GLOW_COLORS.white;
    // Determine dominant color
    if (r > g && r > b) return GLOW_COLORS.red;
    if (g > r && g > b) return GLOW_COLORS.green;
    if (b > r && b > g) return GLOW_COLORS.blue;
  }
  return GLOW_COLORS.white;
}

// Check if color should have reduced glow (dim, black, etc)
function shouldReduceGlow(color: Color, dim: boolean): boolean {
  if (dim) return true;
  if ('Named' in color) {
    return color.Named === 'Black' || color.Named === 'BrightBlack';
  }
  if ('Indexed' in color) {
    return color.Indexed === 0 || color.Indexed === 8;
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
  private dpr: number;
  private font: string;
  private padding: number = 20; // Internal padding for glow overflow
  private glowPhase: number = 0;
  private flickerOff: boolean = false;
  private animationId: number | null = null;
  private lastRenderTime: number = 0;

  // Scrollback and viewport state
  private scrollback: Cell[][] = [];
  private maxScrollback: number = 10000;
  private scrollOffset: number = 0; // 0 = at bottom (live view), >0 = scrolled up

  constructor(canvas: HTMLCanvasElement, overlay: HTMLElement, cols: number, rows: number) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d', { alpha: true })!;
    this.overlay = overlay;
    this.cols = cols;
    this.rows = rows;
    this.dpr = window.devicePixelRatio || 1;
    this.font = '13px "Maple Mono NF", "MesloLGS NF", "Fira Code", monospace';

    // Initialize cell grid
    this.cells = this.createEmptyGrid(cols, rows);

    // Calculate character dimensions
    this.charWidth = 0;
    this.charHeight = 0;
    this.measureFont();

    // Setup canvas size
    this.setupCanvas();

    // Create cursor element (DOM for blinking animation)
    this.createCursor();

    // Setup scroll event handling
    this.setupScrollHandler();

    // Start glow pulsation animation loop
    this.startGlowAnimation();
  }

  private setupScrollHandler() {
    this.canvas.parentElement?.addEventListener(
      'wheel',
      (event) => {
        event.preventDefault();

        // Calculate lines to scroll (roughly 3 lines per wheel tick)
        const lines = Math.sign(event.deltaY) * -3;
        this.scroll(lines);
      },
      { passive: false }
    );
  }

  private startGlowAnimation() {
    const animate = (timestamp: number) => {
      // Update glow phase (2 second cycle like the original CSS)
      this.glowPhase = (timestamp % 2000) / 2000;

      // Flicker effect - completely cut glow at pseudo-random points
      // Uses a 4 second cycle with specific off-points to feel random but infrequent
      const flickerPhase = (timestamp % 4000) / 4000; // 0-1 over 4 seconds
      // Flicker off at ~18%, ~22%, ~65% of cycle (brief ~32ms moments)
      const flickerWidth = 0.008;
      this.flickerOff = [0.18, 0.22, 0.65].some(
        (point) => flickerPhase > point && flickerPhase < point + flickerWidth
      );

      // Only re-render if enough time has passed (throttle to ~60fps for smooth flicker)
      if (timestamp - this.lastRenderTime > 16) {
        this.lastRenderTime = timestamp;
        this.render();
      }

      this.animationId = requestAnimationFrame(animate);
    };

    this.animationId = requestAnimationFrame(animate);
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
    this.ctx.font = this.font;
    const metrics = this.ctx.measureText('M');
    this.charWidth = metrics.width;
    this.charHeight = 18;

    if (this.charWidth <= 0 || !Number.isFinite(this.charWidth)) {
      console.warn('[renderer] Font measurement failed, using fallback');
      this.charWidth = 8;
    }
    console.log('[renderer] Font measured:', this.charWidth, 'x', this.charHeight);
  }

  private setupCanvas() {
    const container = this.canvas.parentElement!;
    const rect = container.getBoundingClientRect();

    // Set canvas size with DPR for crisp rendering
    this.canvas.width = (rect.width - 24) * this.dpr;
    this.canvas.height = (rect.height - 24) * this.dpr;
    this.canvas.style.width = `${rect.width - 24}px`;
    this.canvas.style.height = `${rect.height - 24}px`;

    // Reset and scale context
    this.ctx.setTransform(1, 0, 0, 1, 0, 0);
    this.ctx.scale(this.dpr, this.dpr);
    this.ctx.font = this.font;
    this.ctx.textBaseline = 'top';
  }

  private createCursor() {
    // Clear existing cursor if any
    if (this.cursorElement) {
      this.cursorElement.remove();
    }

    this.cursorElement = document.createElement('div');
    this.cursorElement.className = 'cursor';
    this.cursorElement.style.width = '2px';
    this.cursorElement.style.height = `${this.charHeight}px`;
    this.overlay.appendChild(this.cursorElement);
  }

  private updateCursor() {
    if (!this.cursorElement) return;

    const left = this.cursorX * this.charWidth + this.padding;
    const top = this.cursorY * this.charHeight + this.padding;

    this.cursorElement.style.left = `${left}px`;
    this.cursorElement.style.top = `${top}px`;
    // Hide cursor when scrolled up into history
    const showCursor = this.cursorVisible && this.scrollOffset === 0;
    this.cursorElement.style.display = showCursor ? 'block' : 'none';
  }

  /**
   * Draw text with neon glow effect
   * Uses shadow-only approach to keep text crisp
   */
  private drawGlowText(
    text: string,
    x: number,
    y: number,
    textColor: string,
    glowColor: string,
    bold: boolean,
    italic: boolean,
    reduceGlow: boolean
  ) {
    const ctx = this.ctx;

    // Build font string with explicit weight
    const style = italic ? 'italic' : 'normal';
    const weight = bold ? 'bold' : '300';
    ctx.font = `${style} ${weight} ${this.font}`;

    ctx.shadowOffsetX = 0;
    ctx.shadowOffsetY = 0;

    if (reduceGlow || this.flickerOff) {
      // No glow for dim/dark text OR during flicker-off moments
      ctx.shadowBlur = 0;
      ctx.shadowColor = 'transparent';
      ctx.fillStyle = textColor;
      ctx.fillText(text, x, y);
      return;
    }

    // Calculate pulsating glow intensity
    // Full sine wave oscillates -1 → 0 → 1 → 0 → -1, spending equal time at all levels
    const pulse = Math.sin(this.glowPhase * 2 * Math.PI); // -1 to 1, centered at 0

    // 1. Far outer colored glow (spreads wide) - base 10, range ±4 (6-14)
    ctx.fillStyle = glowColor;
    ctx.shadowColor = glowColor;
    ctx.shadowBlur = 10 + pulse * 4;
    ctx.fillText(text, x, y);

    // 2. Mid colored glow - base 5, range ±2 (3-7)
    ctx.shadowBlur = 5 + pulse * 2;
    ctx.fillText(text, x, y);

    // 3. Inner white glow (hot center) - base 2, range ±1 (1-3)
    ctx.fillStyle = '#ffffff';
    ctx.shadowColor = '#ffffff';
    ctx.shadowBlur = 2 + pulse * 1;
    ctx.fillText(text, x, y);

    // 4. Crisp text on top (no blur)
    ctx.shadowBlur = 0;
    ctx.shadowColor = 'transparent';
    ctx.fillStyle = textColor;
    ctx.fillText(text, x, y);
  }

  resize(cols: number, rows: number) {
    this.cols = cols;
    this.rows = rows;
    this.cells = this.createEmptyGrid(cols, rows);
    this.setupCanvas();
    this.measureFont();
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

  /**
   * Add new scrollback lines (called when lines scroll off the top)
   */
  addScrollback(lines: Cell[][]) {
    this.scrollback.push(...lines);

    // Trim to max scrollback
    if (this.scrollback.length > this.maxScrollback) {
      const excess = this.scrollback.length - this.maxScrollback;
      this.scrollback.splice(0, excess);
      // Adjust scroll offset if we trimmed lines we were viewing
      this.scrollOffset = Math.max(0, this.scrollOffset - excess);
    }
  }

  /**
   * Scroll the viewport by a number of lines (positive = up into history)
   */
  scroll(lines: number) {
    const maxScroll = this.scrollback.length;
    this.scrollOffset = Math.max(0, Math.min(maxScroll, this.scrollOffset + lines));
    this.render();
  }

  /**
   * Check if viewport is scrolled (not at live position)
   */
  isScrolled(): boolean {
    return this.scrollOffset > 0;
  }

  /**
   * Scroll to bottom (return to live view)
   */
  scrollToBottom() {
    this.scrollOffset = 0;
    this.render();
  }

  /**
   * Get the row of cells to display at a given viewport position.
   * Handles both live view (scrollOffset=0) and scrolled history.
   */
  private getRowAtViewportPosition(screenY: number): Cell[] | undefined {
    if (this.scrollOffset === 0) {
      return this.cells[screenY];
    }

    const totalHistory = this.scrollback.length;
    const virtualRow = screenY + (totalHistory - this.scrollOffset);

    if (virtualRow < totalHistory) {
      return this.scrollback[virtualRow];
    }

    return this.cells[virtualRow - totalHistory];
  }

  private render() {
    const ctx = this.ctx;

    // Clear canvas
    ctx.clearRect(0, 0, this.canvas.width / this.dpr, this.canvas.height / this.dpr);

    // Render each visible row
    // scrollOffset = 0 means live view, scrollOffset > 0 means scrolled into history
    for (let screenY = 0; screenY < this.rows; screenY++) {
      const yPos = screenY * this.charHeight + this.padding;
      const row = this.getRowAtViewportPosition(screenY);
      if (!row) continue;

      for (let x = 0; x < this.cols && x < row.length; x++) {
        const cell = row[x];
        const xPos = x * this.charWidth + this.padding;

        if (cell.style.hidden || cell.char === ' ') {
          continue;
        }

        // Handle reverse video
        const fgColor = cell.style.reverse
          ? colorToCSS(cell.style.bg)
          : colorToCSS(cell.style.fg);
        const bgColor = cell.style.reverse
          ? colorToCSS(cell.style.fg)
          : colorToCSS(cell.style.bg);

        // Draw background if not transparent
        if (bgColor !== 'transparent') {
          ctx.fillStyle = bgColor;
          ctx.fillRect(xPos, yPos, this.charWidth, this.charHeight);
        }

        // Get glow color based on foreground
        const effectiveFg = cell.style.reverse ? cell.style.bg : cell.style.fg;
        const glowColor = getGlowColor(effectiveFg);
        const reduceGlow = shouldReduceGlow(effectiveFg, cell.style.dim);

        // Draw text with glow
        this.drawGlowText(
          cell.char,
          xPos,
          yPos,
          fgColor,
          glowColor,
          cell.style.bold,
          cell.style.italic,
          reduceGlow
        );

        // Draw underline
        if (cell.style.underline) {
          ctx.strokeStyle = fgColor;
          ctx.lineWidth = 1;
          ctx.beginPath();
          ctx.moveTo(xPos, yPos + this.charHeight - 2);
          ctx.lineTo(xPos + this.charWidth, yPos + this.charHeight - 2);
          ctx.stroke();
        }

        // Draw strikethrough
        if (cell.style.strikethrough) {
          ctx.strokeStyle = fgColor;
          ctx.lineWidth = 1;
          ctx.beginPath();
          ctx.moveTo(xPos, yPos + this.charHeight / 2);
          ctx.lineTo(xPos + this.charWidth, yPos + this.charHeight / 2);
          ctx.stroke();
        }
      }
    }

    // Update cursor position (only show if in live view)
    this.updateCursor();
  }

  destroy() {
    if (this.animationId !== null) {
      cancelAnimationFrame(this.animationId);
      this.animationId = null;
    }
    if (this.cursorElement) {
      this.cursorElement.remove();
      this.cursorElement = null;
    }
  }
}