//! Screen buffer management
//!
//! Maintains the terminal grid state with dirty tracking for efficient updates

use serde::{Deserialize, Serialize};
use unicode_width::UnicodeWidthChar;

/// Saved cursor state for DECSC/DECRC (ESC 7/8) and alternate screen switching
#[derive(Default, Clone)]
pub struct SavedCursorState {
    pub x: usize,
    pub y: usize,
    pub style: CellStyle,
    // Future: origin_mode, pending_wrap, character_set
}

/// A single cell in the terminal grid
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub char: char,
    pub style: CellStyle,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            char: ' ',
            style: CellStyle::default(),
        }
    }
}

/// Styling for a cell
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CellStyle {
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub dim: bool,
    pub blink: bool,
    pub reverse: bool,
    pub hidden: bool,
}

impl Default for CellStyle {
    fn default() -> Self {
        Self {
            fg: Color::Named(NamedColor::Foreground),
            bg: Color::Named(NamedColor::Background),
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            dim: false,
            blink: false,
            reverse: false,
            hidden: false,
        }
    }
}

/// Color representation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Color {
    Named(NamedColor),
    Indexed(u8),
    Rgb(u8, u8, u8),
}

/// Named colors (ANSI standard + extras)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum NamedColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    Foreground,
    Background,
}

/// The terminal screen buffer
pub struct Screen {
    cols: usize,
    rows: usize,
    cells: Vec<Vec<Cell>>,
    cursor_x: usize,
    cursor_y: usize,
    cursor_visible: bool,
    current_style: CellStyle,
    dirty_rows: Vec<bool>,

    // Scrollback
    scrollback: Vec<Vec<Cell>>,
    max_scrollback: usize,
    scroll_offset: usize,

    // Per-buffer saved cursor state (for DECSC/DECRC within this buffer)
    saved_cursor: SavedCursorState,

    // Scrolling region (DECSTBM)
    scroll_top: usize,    // Top of scroll region (0-indexed)
    scroll_bottom: usize, // Bottom of scroll region (0-indexed)
}

impl Screen {
    pub fn new(cols: usize, rows: usize) -> Self {
        let cells = vec![vec![Cell::default(); cols]; rows];
        let dirty_rows = vec![true; rows]; // Initially all dirty

        Self {
            cols,
            rows,
            cells,
            cursor_x: 0,
            cursor_y: 0,
            cursor_visible: true,
            current_style: CellStyle::default(),
            dirty_rows,
            scrollback: Vec::new(),
            max_scrollback: 10000,
            scroll_offset: 0,
            saved_cursor: SavedCursorState::default(),
            scroll_top: 0,
            scroll_bottom: rows.saturating_sub(1),
        }
    }
    
    /// Resize the screen
    pub fn resize(&mut self, cols: usize, rows: usize) {
        // Create new grid
        let mut new_cells = vec![vec![Cell::default(); cols]; rows];
        
        // Copy existing content
        for (y, row) in self.cells.iter().enumerate() {
            if y >= rows {
                break;
            }
            for (x, cell) in row.iter().enumerate() {
                if x >= cols {
                    break;
                }
                new_cells[y][x] = cell.clone();
            }
        }
        
        self.cells = new_cells;
        self.cols = cols;
        self.rows = rows;
        self.dirty_rows = vec![true; rows];

        // Clamp cursor
        self.cursor_x = self.cursor_x.min(cols.saturating_sub(1));
        self.cursor_y = self.cursor_y.min(rows.saturating_sub(1));

        // Reset scroll region to full screen
        self.scroll_top = 0;
        self.scroll_bottom = rows.saturating_sub(1);
    }
    
    /// Write a character at current cursor position
    pub fn write_char(&mut self, c: char) {
        if self.cursor_x >= self.cols {
            self.carriage_return();
            self.line_feed();
        }
        
        let width = c.width().unwrap_or(1);
        
        if self.cursor_y < self.rows && self.cursor_x < self.cols {
            self.cells[self.cursor_y][self.cursor_x] = Cell {
                char: c,
                style: self.current_style.clone(),
            };
            self.dirty_rows[self.cursor_y] = true;
            
            // For wide characters, clear the next cell
            if width > 1 && self.cursor_x + 1 < self.cols {
                self.cells[self.cursor_y][self.cursor_x + 1] = Cell::default();
            }
        }
        
        self.cursor_x += width;
    }
    
    /// Move cursor to beginning of line
    pub fn carriage_return(&mut self) {
        self.cursor_x = 0;
    }
    
    /// Move cursor down one line, scrolling if necessary
    pub fn line_feed(&mut self) {
        if self.cursor_y >= self.scroll_bottom {
            // At bottom of scroll region - scroll up
            self.scroll_up(1);
        } else if self.cursor_y + 1 < self.rows {
            self.cursor_y += 1;
        }
    }
    
    /// Scroll up within the scroll region
    pub fn scroll_up(&mut self, n: usize) {
        // Only scroll within the scroll region
        for _ in 0..n {
            // Move top line to scrollback (only if scroll region starts at 0)
            if self.scroll_top == 0 {
                if self.scrollback.len() >= self.max_scrollback {
                    self.scrollback.remove(0);
                }
                self.scrollback.push(self.cells[self.scroll_top].clone());
            }

            // Shift lines up within region
            for y in self.scroll_top..self.scroll_bottom {
                self.cells[y] = self.cells[y + 1].clone();
                self.dirty_rows[y] = true;
            }

            // Clear bottom line of region
            self.cells[self.scroll_bottom] = vec![Cell::default(); self.cols];
            self.dirty_rows[self.scroll_bottom] = true;
        }
    }

    /// Scroll down within the scroll region
    pub fn scroll_down(&mut self, n: usize) {
        for _ in 0..n {
            // Shift lines down within region
            for y in (self.scroll_top + 1..=self.scroll_bottom).rev() {
                self.cells[y] = self.cells[y - 1].clone();
                self.dirty_rows[y] = true;
            }

            // Clear top line of region
            self.cells[self.scroll_top] = vec![Cell::default(); self.cols];
            self.dirty_rows[self.scroll_top] = true;
        }
    }

    /// Set scrolling region (DECSTBM)
    /// top and bottom are 1-indexed (VT convention)
    pub fn set_scroll_region(&mut self, top: usize, bottom: usize) {
        // Convert from 1-indexed to 0-indexed
        let top = top.saturating_sub(1);
        let bottom = if bottom == 0 {
            self.rows.saturating_sub(1)
        } else {
            bottom.saturating_sub(1).min(self.rows.saturating_sub(1))
        };

        // Validate: region must be at least 2 rows
        if bottom > top && bottom < self.rows {
            self.scroll_top = top;
            self.scroll_bottom = bottom;
        }

        // DECSTBM side effect: move cursor to home position
        self.cursor_x = 0;
        self.cursor_y = 0;
    }

    /// Reset scroll region to full screen
    pub fn reset_scroll_region(&mut self) {
        self.scroll_top = 0;
        self.scroll_bottom = self.rows.saturating_sub(1);
    }

    /// Get scroll region top (for terminal use)
    pub fn scroll_top(&self) -> usize {
        self.scroll_top
    }

    /// Get scroll region bottom (for terminal use)
    pub fn scroll_bottom(&self) -> usize {
        self.scroll_bottom
    }
    
    /// Backspace (move cursor left)
    pub fn backspace(&mut self) {
        if self.cursor_x > 0 {
            self.cursor_x -= 1;
        }
    }
    
    /// Tab (move cursor to next tab stop)
    pub fn tab(&mut self) {
        let tab_width = 8;
        self.cursor_x = ((self.cursor_x / tab_width) + 1) * tab_width;
        if self.cursor_x >= self.cols {
            self.cursor_x = self.cols - 1;
        }
    }
    
    /// Set cursor position (1-indexed, like ANSI)
    pub fn set_cursor(&mut self, row: usize, col: usize) {
        self.cursor_y = row.saturating_sub(1).min(self.rows.saturating_sub(1));
        self.cursor_x = col.saturating_sub(1).min(self.cols.saturating_sub(1));
    }
    
    /// Move cursor up
    pub fn cursor_up(&mut self, n: usize) {
        self.cursor_y = self.cursor_y.saturating_sub(n);
    }
    
    /// Move cursor down
    pub fn cursor_down(&mut self, n: usize) {
        self.cursor_y = (self.cursor_y + n).min(self.rows.saturating_sub(1));
    }
    
    /// Move cursor forward (right)
    pub fn cursor_forward(&mut self, n: usize) {
        self.cursor_x = (self.cursor_x + n).min(self.cols.saturating_sub(1));
    }
    
    /// Move cursor backward (left)
    pub fn cursor_backward(&mut self, n: usize) {
        self.cursor_x = self.cursor_x.saturating_sub(n);
    }
    
    /// Erase from cursor to end of line
    pub fn erase_to_eol(&mut self) {
        for x in self.cursor_x..self.cols {
            self.cells[self.cursor_y][x] = Cell::default();
        }
        self.dirty_rows[self.cursor_y] = true;
    }
    
    /// Erase from beginning of line to cursor
    pub fn erase_to_bol(&mut self) {
        for x in 0..=self.cursor_x.min(self.cols - 1) {
            self.cells[self.cursor_y][x] = Cell::default();
        }
        self.dirty_rows[self.cursor_y] = true;
    }
    
    /// Erase entire line
    pub fn erase_line(&mut self) {
        self.cells[self.cursor_y] = vec![Cell::default(); self.cols];
        self.dirty_rows[self.cursor_y] = true;
    }
    
    /// Erase from cursor to end of screen
    pub fn erase_to_eos(&mut self) {
        self.erase_to_eol();
        for y in (self.cursor_y + 1)..self.rows {
            self.cells[y] = vec![Cell::default(); self.cols];
            self.dirty_rows[y] = true;
        }
    }
    
    /// Erase from beginning of screen to cursor
    pub fn erase_to_bos(&mut self) {
        self.erase_to_bol();
        for y in 0..self.cursor_y {
            self.cells[y] = vec![Cell::default(); self.cols];
            self.dirty_rows[y] = true;
        }
    }
    
    /// Erase entire screen
    pub fn erase_screen(&mut self) {
        for y in 0..self.rows {
            self.cells[y] = vec![Cell::default(); self.cols];
            self.dirty_rows[y] = true;
        }
    }
    
    /// Set the current text style
    pub fn set_style(&mut self, style: CellStyle) {
        self.current_style = style;
    }
    
    /// Update a single style attribute
    pub fn update_style<F>(&mut self, f: F)
    where
        F: FnOnce(&mut CellStyle),
    {
        f(&mut self.current_style);
    }
    
    /// Reset style to default
    pub fn reset_style(&mut self) {
        self.current_style = CellStyle::default();
    }
    
    /// Set cursor visibility
    pub fn set_cursor_visible(&mut self, visible: bool) {
        self.cursor_visible = visible;
    }
    
    /// Get dirty rows and clear dirty flags
    pub fn take_dirty_rows(&mut self) -> Vec<(usize, Vec<Cell>)> {
        let mut result = Vec::new();
        
        for (y, dirty) in self.dirty_rows.iter_mut().enumerate() {
            if *dirty {
                result.push((y, self.cells[y].clone()));
                *dirty = false;
            }
        }
        
        result
    }
    
    /// Get full screen state (for initial render)
    pub fn get_full_state(&self) -> ScreenState {
        ScreenState {
            cols: self.cols,
            rows: self.rows,
            cells: self.cells.clone(),
            cursor_x: self.cursor_x,
            cursor_y: self.cursor_y,
            cursor_visible: self.cursor_visible,
        }
    }
    
    /// Get cursor position
    pub fn cursor_position(&self) -> (usize, usize) {
        (self.cursor_x, self.cursor_y)
    }
    
    /// Check if cursor is visible
    pub fn is_cursor_visible(&self) -> bool {
        self.cursor_visible
    }

    /// Save current cursor state (DECSC - for use by Terminal)
    pub fn save_cursor(&self) -> SavedCursorState {
        SavedCursorState {
            x: self.cursor_x,
            y: self.cursor_y,
            style: self.current_style.clone(),
        }
    }

    /// Restore saved cursor state (DECRC - for use by Terminal)
    pub fn restore_cursor(&mut self, state: &SavedCursorState) {
        self.cursor_x = state.x.min(self.cols.saturating_sub(1));
        self.cursor_y = state.y.min(self.rows.saturating_sub(1));
        self.current_style = state.style.clone();
    }

    /// Clear entire screen and reset cursor to top-left (for alternate buffer entry)
    pub fn clear(&mut self) {
        for y in 0..self.rows {
            self.cells[y] = vec![Cell::default(); self.cols];
            self.dirty_rows[y] = true;
        }
        self.cursor_x = 0;
        self.cursor_y = 0;
    }

    /// Mark all rows as dirty (force full redraw)
    pub fn mark_all_dirty(&mut self) {
        for dirty in &mut self.dirty_rows {
            *dirty = true;
        }
    }
}

/// Serializable screen state for sending to frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenState {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Vec<Cell>>,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub cursor_visible: bool,
}

/// Incremental screen update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenUpdate {
    pub dirty_rows: Vec<(usize, Vec<Cell>)>,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub cursor_visible: bool,
}
