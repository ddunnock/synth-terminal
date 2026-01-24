//! Tauri commands for frontend communication

use crate::pty_manager::PtyManager;
use crate::screen::{Cell, ScreenState, ScreenUpdate};
use crate::terminal::Terminal;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::ipc::Channel;
use tauri::State;

/// Global state holding all terminal instances
pub struct AppState {
    terminals: Mutex<HashMap<u32, TerminalInstance>>,
    next_id: Mutex<u32>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            terminals: Mutex::new(HashMap::new()),
            next_id: Mutex::new(1),
        }
    }
}

/// A single terminal instance (PTY + emulator)
struct TerminalInstance {
    pty: PtyManager,
    terminal: Arc<Mutex<Terminal>>,
}

/// Terminal output for Channel streaming (matches ScreenUpdate format)
#[derive(Clone, Serialize)]
pub struct TerminalOutput {
    pub dirty_rows: Vec<(usize, Vec<Cell>)>,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub cursor_visible: bool,
    pub bracketed_paste_mode: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTerminalResponse {
    pub id: u32,
    pub initial_state: ScreenState,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TerminalError {
    pub message: String,
}

impl From<crate::pty_manager::PtyError> for TerminalError {
    fn from(e: crate::pty_manager::PtyError) -> Self {
        Self {
            message: e.to_string(),
        }
    }
}

/// Create a new terminal instance
#[tauri::command]
pub async fn create_terminal(
    state: State<'_, AppState>,
    cols: u16,
    rows: u16,
) -> Result<CreateTerminalResponse, TerminalError> {
    let pty = PtyManager::new(cols, rows)?;
    let terminal = Terminal::new(cols as usize, rows as usize);

    let id = {
        let mut next_id = state.next_id.lock();
        let id = *next_id;
        *next_id += 1;
        id
    };

    let initial_state = terminal.screen().get_full_state();

    let instance = TerminalInstance {
        pty,
        terminal: Arc::new(Mutex::new(terminal)),
    };
    state.terminals.lock().insert(id, instance);

    Ok(CreateTerminalResponse { id, initial_state })
}

/// Write data to terminal (keyboard input)
#[tauri::command]
pub async fn write_to_terminal(
    state: State<'_, AppState>,
    id: u32,
    data: String,
) -> Result<(), TerminalError> {
    let terminals = state.terminals.lock();
    let instance = terminals.get(&id).ok_or(TerminalError {
        message: "Terminal not found".to_string(),
    })?;

    instance.pty.write(data.as_bytes()).map_err(|e| TerminalError {
        message: e.to_string(),
    })?;

    Ok(())
}

/// Resize terminal
#[tauri::command]
pub async fn resize_terminal(
    state: State<'_, AppState>,
    id: u32,
    cols: u16,
    rows: u16,
) -> Result<(), TerminalError> {
    let mut terminals = state.terminals.lock();
    let instance = terminals.get_mut(&id).ok_or(TerminalError {
        message: "Terminal not found".to_string(),
    })?;

    instance.pty.resize(cols, rows)?;
    instance.terminal.lock().resize(cols as usize, rows as usize);

    Ok(())
}

/// Get screen updates (called frequently from frontend) - DEPRECATED, use stream_terminal
#[tauri::command]
pub async fn get_screen_update(
    state: State<'_, AppState>,
    id: u32,
) -> Result<Option<ScreenUpdate>, TerminalError> {
    let mut terminals = state.terminals.lock();
    let instance = terminals.get_mut(&id).ok_or(TerminalError {
        message: "Terminal not found".to_string(),
    })?;

    // Read any available output from PTY
    let output = instance.pty.recv_all();

    if output.is_empty() {
        // No new data, but still return cursor position
        let (cursor_x, cursor_y) = instance.terminal.lock().screen().cursor_position();
        let dirty_rows = instance.terminal.lock().screen_mut().take_dirty_rows();

        if dirty_rows.is_empty() {
            return Ok(None);
        }

        return Ok(Some(ScreenUpdate {
            dirty_rows,
            cursor_x,
            cursor_y,
            cursor_visible: instance.terminal.lock().screen().is_cursor_visible(),
        }));
    }

    // Process output through terminal emulator
    instance.terminal.lock().process(&output);

    // Get dirty rows
    let dirty_rows = instance.terminal.lock().screen_mut().take_dirty_rows();
    let (cursor_x, cursor_y) = instance.terminal.lock().screen().cursor_position();

    Ok(Some(ScreenUpdate {
        dirty_rows,
        cursor_x,
        cursor_y,
        cursor_visible: instance.terminal.lock().screen().is_cursor_visible(),
    }))
}

/// Close terminal
#[tauri::command]
pub async fn close_terminal(state: State<'_, AppState>, id: u32) -> Result<(), TerminalError> {
    state.terminals.lock().remove(&id);
    Ok(())
}

/// Stream terminal output via Channel API (event-driven, no polling)
#[tauri::command]
pub async fn stream_terminal(
    state: State<'_, AppState>,
    id: u32,
    output: Channel<TerminalOutput>,
) -> Result<(), TerminalError> {
    // Clone the shareable components from the terminal instance
    let (receiver, terminal) = {
        let terminals = state.terminals.lock();
        let instance = terminals.get(&id).ok_or(TerminalError {
            message: "Terminal not found".to_string(),
        })?;
        // Clone the receiver (crossbeam Receiver is Clone)
        // Clone the Arc<Mutex<Terminal>>
        (instance.pty.output_receiver(), Arc::clone(&instance.terminal))
    };

    // Spawn a background task to stream updates
    tokio::spawn(async move {
        loop {
            // Block until data is available from PTY (using recv_timeout for better shutdown)
            match receiver.recv() {
                Ok(data) => {
                    // Process through terminal emulator
                    let update = {
                        let mut term = terminal.lock();
                        term.process(&data);

                        // Get dirty rows and cursor state
                        let dirty_rows = term.screen_mut().take_dirty_rows();
                        let (cursor_x, cursor_y) = term.screen().cursor_position();
                        let cursor_visible = term.screen().is_cursor_visible();
                        let bracketed_paste_mode = term.is_bracketed_paste_enabled();

                        TerminalOutput {
                            dirty_rows,
                            cursor_x,
                            cursor_y,
                            cursor_visible,
                            bracketed_paste_mode,
                        }
                    };

                    // Only send if there are dirty rows
                    if !update.dirty_rows.is_empty() {
                        if output.send(update).is_err() {
                            // Channel closed, frontend disconnected
                            tracing::info!("Terminal {} stream disconnected", id);
                            break;
                        }
                    }
                }
                Err(_) => {
                    // PTY closed
                    tracing::info!("Terminal {} PTY closed", id);
                    break;
                }
            }
        }
    });

    Ok(())
}
