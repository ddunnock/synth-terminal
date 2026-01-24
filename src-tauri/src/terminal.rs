//! Terminal emulator - VT parser integration
//!
//! Parses ANSI escape sequences and updates the screen buffer.
//! Supports dual screen buffers (primary + alternate) for TUI applications.

use crate::screen::{Color, NamedColor, SavedCursorState, Screen};
use vte::{Params, Perform};

/// Terminal state machine combining PTY, parser, and screen buffers
pub struct Terminal {
    parser: vte::Parser,

    // Dual buffer architecture
    primary_screen: Screen,
    alternate_screen: Screen,
    using_alternate: bool,

    // Per-buffer saved cursor state (for DECSC/DECRC)
    primary_cursor_state: SavedCursorState,
    alternate_cursor_state: SavedCursorState,

    // State for building escape sequences
    intermediate: Vec<u8>,

    // Bracketed paste mode (CSI ?2004h/l)
    bracketed_paste_mode: bool,
}

impl Terminal {
    pub fn new(cols: usize, rows: usize) -> Self {
        Self {
            parser: vte::Parser::new(),
            primary_screen: Screen::new(cols, rows),
            alternate_screen: Screen::new(cols, rows),
            using_alternate: false,
            primary_cursor_state: SavedCursorState::default(),
            alternate_cursor_state: SavedCursorState::default(),
            intermediate: Vec::new(),
            bracketed_paste_mode: false,
        }
    }

    /// Process input bytes from PTY
    pub fn process(&mut self, bytes: &[u8]) {
        // vte 0.15 requires separate performer - use a wrapper
        let mut performer = TerminalPerformer {
            primary_screen: &mut self.primary_screen,
            alternate_screen: &mut self.alternate_screen,
            using_alternate: &mut self.using_alternate,
            primary_cursor_state: &mut self.primary_cursor_state,
            alternate_cursor_state: &mut self.alternate_cursor_state,
            bracketed_paste_mode: &mut self.bracketed_paste_mode,
        };
        self.parser.advance(&mut performer, bytes);
    }

    /// Get reference to active screen
    fn active_screen(&self) -> &Screen {
        if self.using_alternate {
            &self.alternate_screen
        } else {
            &self.primary_screen
        }
    }

    /// Get mutable reference to active screen
    fn active_screen_mut(&mut self) -> &mut Screen {
        if self.using_alternate {
            &mut self.alternate_screen
        } else {
            &mut self.primary_screen
        }
    }

    /// Get mutable reference to screen (public accessor for active screen)
    pub fn screen_mut(&mut self) -> &mut Screen {
        self.active_screen_mut()
    }

    /// Get reference to screen (public accessor for active screen)
    pub fn screen(&self) -> &Screen {
        self.active_screen()
    }

    /// Check if using alternate screen buffer
    pub fn is_using_alternate(&self) -> bool {
        self.using_alternate
    }

    /// Check if bracketed paste mode is enabled
    pub fn is_bracketed_paste_enabled(&self) -> bool {
        self.bracketed_paste_mode
    }

    /// Resize terminal (resizes both screens)
    pub fn resize(&mut self, cols: usize, rows: usize) {
        self.primary_screen.resize(cols, rows);
        self.alternate_screen.resize(cols, rows);
    }
}

/// Separate performer struct to satisfy borrow checker
/// This borrows the screens and state, allowing parser to be borrowed separately
struct TerminalPerformer<'a> {
    primary_screen: &'a mut Screen,
    alternate_screen: &'a mut Screen,
    using_alternate: &'a mut bool,
    primary_cursor_state: &'a mut SavedCursorState,
    alternate_cursor_state: &'a mut SavedCursorState,
    bracketed_paste_mode: &'a mut bool,
}

impl<'a> TerminalPerformer<'a> {
    /// Get reference to active screen
    fn active_screen(&self) -> &Screen {
        if *self.using_alternate {
            self.alternate_screen
        } else {
            self.primary_screen
        }
    }

    /// Get mutable reference to active screen
    fn active_screen_mut(&mut self) -> &mut Screen {
        if *self.using_alternate {
            &mut *self.alternate_screen
        } else {
            &mut *self.primary_screen
        }
    }

    /// Switch to alternate screen buffer (CSI ?1049h)
    fn enter_alternate_screen(&mut self) {
        if !*self.using_alternate {
            // Save cursor position from primary screen
            *self.primary_cursor_state = self.primary_screen.save_cursor();
            // Switch to alternate
            *self.using_alternate = true;
            // Clear alternate screen
            self.alternate_screen.clear();
            // Mark all rows dirty for redraw
            self.alternate_screen.mark_all_dirty();
        }
    }

    /// Switch back to primary screen buffer (CSI ?1049l)
    fn leave_alternate_screen(&mut self) {
        if *self.using_alternate {
            // Switch to primary
            *self.using_alternate = false;
            // Restore cursor position
            self.primary_screen.restore_cursor(self.primary_cursor_state);
            // Mark all rows dirty for redraw
            self.primary_screen.mark_all_dirty();
        }
    }

    /// Save cursor state (DECSC / ESC 7)
    fn save_cursor(&mut self) {
        if *self.using_alternate {
            *self.alternate_cursor_state = self.alternate_screen.save_cursor();
        } else {
            *self.primary_cursor_state = self.primary_screen.save_cursor();
        }
    }

    /// Restore cursor state (DECRC / ESC 8)
    fn restore_cursor(&mut self) {
        if *self.using_alternate {
            self.alternate_screen.restore_cursor(self.alternate_cursor_state);
        } else {
            self.primary_screen.restore_cursor(self.primary_cursor_state);
        }
    }

    /// Process SGR (Select Graphic Rendition) parameters
    fn process_sgr(&mut self, params: &[u16]) {
        let screen = self.active_screen_mut();
        if params.is_empty() {
            screen.reset_style();
            return;
        }

        let mut i = 0;
        while i < params.len() {
            match params[i] {
                0 => screen.reset_style(),
                1 => screen.update_style(|s| s.bold = true),
                2 => screen.update_style(|s| s.dim = true),
                3 => screen.update_style(|s| s.italic = true),
                4 => screen.update_style(|s| s.underline = true),
                5 | 6 => screen.update_style(|s| s.blink = true),
                7 => screen.update_style(|s| s.reverse = true),
                8 => screen.update_style(|s| s.hidden = true),
                9 => screen.update_style(|s| s.strikethrough = true),

                21 => screen.update_style(|s| s.bold = false),
                22 => screen.update_style(|s| {
                    s.bold = false;
                    s.dim = false;
                }),
                23 => screen.update_style(|s| s.italic = false),
                24 => screen.update_style(|s| s.underline = false),
                25 => screen.update_style(|s| s.blink = false),
                27 => screen.update_style(|s| s.reverse = false),
                28 => screen.update_style(|s| s.hidden = false),
                29 => screen.update_style(|s| s.strikethrough = false),

                // Foreground colors
                30 => screen.update_style(|s| s.fg = Color::Named(NamedColor::Black)),
                31 => screen.update_style(|s| s.fg = Color::Named(NamedColor::Red)),
                32 => screen.update_style(|s| s.fg = Color::Named(NamedColor::Green)),
                33 => screen.update_style(|s| s.fg = Color::Named(NamedColor::Yellow)),
                34 => screen.update_style(|s| s.fg = Color::Named(NamedColor::Blue)),
                35 => screen.update_style(|s| s.fg = Color::Named(NamedColor::Magenta)),
                36 => screen.update_style(|s| s.fg = Color::Named(NamedColor::Cyan)),
                37 => screen.update_style(|s| s.fg = Color::Named(NamedColor::White)),

                38 => {
                    if let Some(color) = Self::parse_extended_color(params, &mut i) {
                        screen.update_style(|s| s.fg = color);
                    }
                }

                39 => screen.update_style(|s| s.fg = Color::Named(NamedColor::Foreground)),

                // Background colors
                40 => screen.update_style(|s| s.bg = Color::Named(NamedColor::Black)),
                41 => screen.update_style(|s| s.bg = Color::Named(NamedColor::Red)),
                42 => screen.update_style(|s| s.bg = Color::Named(NamedColor::Green)),
                43 => screen.update_style(|s| s.bg = Color::Named(NamedColor::Yellow)),
                44 => screen.update_style(|s| s.bg = Color::Named(NamedColor::Blue)),
                45 => screen.update_style(|s| s.bg = Color::Named(NamedColor::Magenta)),
                46 => screen.update_style(|s| s.bg = Color::Named(NamedColor::Cyan)),
                47 => screen.update_style(|s| s.bg = Color::Named(NamedColor::White)),

                48 => {
                    if let Some(color) = Self::parse_extended_color(params, &mut i) {
                        screen.update_style(|s| s.bg = color);
                    }
                }

                49 => screen.update_style(|s| s.bg = Color::Named(NamedColor::Background)),

                // Bright foreground colors
                90 => screen.update_style(|s| s.fg = Color::Named(NamedColor::BrightBlack)),
                91 => screen.update_style(|s| s.fg = Color::Named(NamedColor::BrightRed)),
                92 => screen.update_style(|s| s.fg = Color::Named(NamedColor::BrightGreen)),
                93 => screen.update_style(|s| s.fg = Color::Named(NamedColor::BrightYellow)),
                94 => screen.update_style(|s| s.fg = Color::Named(NamedColor::BrightBlue)),
                95 => screen.update_style(|s| s.fg = Color::Named(NamedColor::BrightMagenta)),
                96 => screen.update_style(|s| s.fg = Color::Named(NamedColor::BrightCyan)),
                97 => screen.update_style(|s| s.fg = Color::Named(NamedColor::BrightWhite)),

                // Bright background colors
                100 => screen.update_style(|s| s.bg = Color::Named(NamedColor::BrightBlack)),
                101 => screen.update_style(|s| s.bg = Color::Named(NamedColor::BrightRed)),
                102 => screen.update_style(|s| s.bg = Color::Named(NamedColor::BrightGreen)),
                103 => screen.update_style(|s| s.bg = Color::Named(NamedColor::BrightYellow)),
                104 => screen.update_style(|s| s.bg = Color::Named(NamedColor::BrightBlue)),
                105 => screen.update_style(|s| s.bg = Color::Named(NamedColor::BrightMagenta)),
                106 => screen.update_style(|s| s.bg = Color::Named(NamedColor::BrightCyan)),
                107 => screen.update_style(|s| s.bg = Color::Named(NamedColor::BrightWhite)),

                _ => {}
            }
            i += 1;
        }
    }

    /// Parse extended color (256-color or true color)
    fn parse_extended_color(params: &[u16], i: &mut usize) -> Option<Color> {
        if *i + 1 >= params.len() {
            return None;
        }

        match params[*i + 1] {
            5 => {
                // 256-color mode
                if *i + 2 < params.len() {
                    *i += 2;
                    Some(Color::Indexed(params[*i] as u8))
                } else {
                    None
                }
            }
            2 => {
                // True color (RGB)
                if *i + 4 < params.len() {
                    let r = params[*i + 2] as u8;
                    let g = params[*i + 3] as u8;
                    let b = params[*i + 4] as u8;
                    *i += 4;
                    Some(Color::Rgb(r, g, b))
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

impl Perform for TerminalPerformer<'_> {
    fn print(&mut self, c: char) {
        self.active_screen_mut().write_char(c);
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            0x07 => {} // Bell - ignore for now
            0x08 => self.active_screen_mut().backspace(),
            0x09 => self.active_screen_mut().tab(),
            0x0A | 0x0B | 0x0C => self.active_screen_mut().line_feed(),
            0x0D => self.active_screen_mut().carriage_return(),
            _ => {}
        }
    }

    fn hook(&mut self, _params: &Params, _intermediates: &[u8], _ignore: bool, _action: char) {
        // DCS sequences - not commonly needed
    }

    fn put(&mut self, _byte: u8) {
        // Part of DCS sequence
    }

    fn unhook(&mut self) {
        // End of DCS sequence
    }

    fn osc_dispatch(&mut self, _params: &[&[u8]], _bell_terminated: bool) {
        // Operating System Commands
        if let Some(first) = _params.first() {
            match *first {
                b"0" | b"2" => {
                    // Set window title - we could emit an event here
                }
                _ => {}
            }
        }
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], _ignore: bool, action: char) {
        let params: Vec<u16> = params
            .iter()
            .map(|p| p.first().copied().unwrap_or(0) as u16)
            .collect();

        match (action, intermediates) {
            // Cursor movement
            ('A', []) => {
                // Cursor Up
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.active_screen_mut().cursor_up(n);
            }
            ('B', []) => {
                // Cursor Down
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.active_screen_mut().cursor_down(n);
            }
            ('C', []) => {
                // Cursor Forward
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.active_screen_mut().cursor_forward(n);
            }
            ('D', []) => {
                // Cursor Backward
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.active_screen_mut().cursor_backward(n);
            }
            ('H', []) | ('f', []) => {
                // Cursor Position
                let row = params.first().copied().unwrap_or(1).max(1) as usize;
                let col = params.get(1).copied().unwrap_or(1).max(1) as usize;
                self.active_screen_mut().set_cursor(row, col);
            }
            ('J', []) => {
                // Erase in Display
                match params.first().copied().unwrap_or(0) {
                    0 => self.active_screen_mut().erase_to_eos(),
                    1 => self.active_screen_mut().erase_to_bos(),
                    2 | 3 => self.active_screen_mut().erase_screen(),
                    _ => {}
                }
            }
            ('K', []) => {
                // Erase in Line
                match params.first().copied().unwrap_or(0) {
                    0 => self.active_screen_mut().erase_to_eol(),
                    1 => self.active_screen_mut().erase_to_bol(),
                    2 => self.active_screen_mut().erase_line(),
                    _ => {}
                }
            }
            ('m', []) => {
                // SGR - Select Graphic Rendition
                self.process_sgr(&params);
            }
            ('h', [b'?']) => {
                // DEC Private Mode Set
                for param in &params {
                    match *param {
                        25 => self.active_screen_mut().set_cursor_visible(true),
                        1049 => {
                            // Enable alternate screen buffer
                            self.enter_alternate_screen();
                        }
                        2004 => {
                            // Enable bracketed paste mode
                            *self.bracketed_paste_mode = true;
                        }
                        _ => {}
                    }
                }
            }
            ('l', [b'?']) => {
                // DEC Private Mode Reset
                for param in &params {
                    match *param {
                        25 => self.active_screen_mut().set_cursor_visible(false),
                        1049 => {
                            // Disable alternate screen buffer
                            self.leave_alternate_screen();
                        }
                        2004 => {
                            // Disable bracketed paste mode
                            *self.bracketed_paste_mode = false;
                        }
                        _ => {}
                    }
                }
            }
            ('r', []) => {
                // DECSTBM - Set Scrolling Region
                // CSI Pt ; Pb r - set scroll region from row Pt to Pb (1-indexed)
                let top = params.first().copied().unwrap_or(1).max(1) as usize;
                let bottom = params.get(1).copied().unwrap_or(0) as usize; // 0 = last row
                self.active_screen_mut().set_scroll_region(top, bottom);
            }
            ('S', []) => {
                // SU - Scroll Up
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.active_screen_mut().scroll_up(n);
            }
            ('T', []) => {
                // SD - Scroll Down
                let n = params.first().copied().unwrap_or(1).max(1) as usize;
                self.active_screen_mut().scroll_down(n);
            }
            _ => {
                tracing::trace!("Unhandled CSI: {:?} {:?} {}", params, intermediates, action);
            }
        }
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], _ignore: bool, byte: u8) {
        match (byte, intermediates) {
            (b'c', []) => {
                // RIS - Reset to Initial State
                self.active_screen_mut().erase_screen();
                self.active_screen_mut().set_cursor(1, 1);
                self.active_screen_mut().reset_style();
            }
            (b'7', []) => {
                // DECSC - Save Cursor
                self.save_cursor();
            }
            (b'8', []) => {
                // DECRC - Restore Cursor
                self.restore_cursor();
            }
            (b'D', []) => {
                // IND - Index (move down, scroll if at bottom of scroll region)
                let screen = self.active_screen_mut();
                if screen.cursor_position().1 >= screen.scroll_bottom() {
                    screen.scroll_up(1);
                } else {
                    screen.cursor_down(1);
                }
            }
            (b'M', []) => {
                // RI - Reverse Index (move up, scroll if at top of scroll region)
                let screen = self.active_screen_mut();
                if screen.cursor_position().1 <= screen.scroll_top() {
                    screen.scroll_down(1);
                } else {
                    screen.cursor_up(1);
                }
            }
            _ => {}
        }
    }
}

// Remove the old Perform impl for Terminal since we're now using TerminalPerformer exclusively
