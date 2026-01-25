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
#[derive(Default)]
pub struct AppState {
    terminals: Mutex<HashMap<u32, TerminalInstance>>,
    next_id: Mutex<u32>,
}

/// A single terminal instance (PTY + emulator)
struct TerminalInstance {
    pty: PtyManager,
    terminal: Arc<Mutex<Terminal>>,
}

/// Terminal output for Channel streaming (extends ScreenUpdate with scrollback)
#[derive(Clone, Serialize)]
pub struct TerminalOutput {
    pub dirty_rows: Vec<(usize, Vec<Cell>)>,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub cursor_visible: bool,
    pub bracketed_paste_mode: bool,
    pub new_scrollback: Vec<Vec<Cell>>,
    pub scrollback_len: usize,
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

impl TerminalError {
    fn not_found() -> Self {
        Self {
            message: "Terminal not found".to_string(),
        }
    }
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
    let initial_state = terminal.screen().get_full_state();

    let id = {
        let mut next_id = state.next_id.lock();
        let current = *next_id;
        *next_id += 1;
        current
    };

    state.terminals.lock().insert(
        id,
        TerminalInstance {
            pty,
            terminal: Arc::new(Mutex::new(terminal)),
        },
    );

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
    let instance = terminals.get(&id).ok_or_else(TerminalError::not_found)?;

    instance
        .pty
        .write(data.as_bytes())
        .map_err(TerminalError::from)
}

/// Resize terminal
#[tauri::command]
pub async fn resize_terminal(
    state: State<'_, AppState>,
    id: u32,
    cols: u16,
    rows: u16,
) -> Result<(), TerminalError> {
    let terminals = state.terminals.lock();
    let instance = terminals.get(&id).ok_or_else(TerminalError::not_found)?;

    instance.pty.resize(cols, rows)?;
    instance
        .terminal
        .lock()
        .resize(cols as usize, rows as usize);

    Ok(())
}

/// Get screen updates (called frequently from frontend) - DEPRECATED, use stream_terminal
#[tauri::command]
pub async fn get_screen_update(
    state: State<'_, AppState>,
    id: u32,
) -> Result<Option<ScreenUpdate>, TerminalError> {
    let terminals = state.terminals.lock();
    let instance = terminals.get(&id).ok_or_else(TerminalError::not_found)?;

    // Read and process any available output from PTY
    let output = instance.pty.recv_all();
    let mut term = instance.terminal.lock();

    if !output.is_empty() {
        term.process(&output);
    }

    let dirty_rows = term.screen_mut().take_dirty_rows();
    if dirty_rows.is_empty() {
        return Ok(None);
    }

    let (cursor_x, cursor_y) = term.screen().cursor_position();
    let cursor_visible = term.screen().is_cursor_visible();

    Ok(Some(ScreenUpdate {
        dirty_rows,
        cursor_x,
        cursor_y,
        cursor_visible,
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
    let (receiver, terminal) = {
        let terminals = state.terminals.lock();
        let instance = terminals.get(&id).ok_or_else(TerminalError::not_found)?;
        (instance.pty.output_receiver(), Arc::clone(&instance.terminal))
    };

    tokio::spawn(async move {
        let mut last_scrollback_len: usize = 0;

        while let Ok(data) = receiver.recv() {
            let update = {
                let mut term = terminal.lock();
                term.process(&data);

                let dirty_rows = term.screen_mut().take_dirty_rows();
                let (cursor_x, cursor_y) = term.screen().cursor_position();
                let cursor_visible = term.screen().is_cursor_visible();
                let bracketed_paste_mode = term.is_bracketed_paste_enabled();
                let new_scrollback = term.screen_mut().take_new_scrollback(last_scrollback_len);
                let scrollback_len = term.screen().scrollback_len();
                last_scrollback_len = scrollback_len;

                TerminalOutput {
                    dirty_rows,
                    cursor_x,
                    cursor_y,
                    cursor_visible,
                    bracketed_paste_mode,
                    new_scrollback,
                    scrollback_len,
                }
            };

            let has_updates = !update.dirty_rows.is_empty() || !update.new_scrollback.is_empty();
            if has_updates && output.send(update).is_err() {
                tracing::info!("Terminal {} stream disconnected", id);
                break;
            }
        }

        tracing::info!("Terminal {} PTY closed", id);
    });

    Ok(())
}
