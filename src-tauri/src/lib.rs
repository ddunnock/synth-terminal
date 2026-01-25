//! Synthwave Terminal - A beautiful terminal emulator with glow effects
//!
//! Architecture:
//! - PTY management in Rust (fast)
//! - Terminal parsing via vte crate
//! - Screen buffer with dirty tracking
//! - WebView rendering with CSS glow effects

mod pty_manager;
mod terminal;
mod screen;
mod commands;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub use pty_manager::PtyManager;
pub use terminal::Terminal;
pub use screen::{Screen, Cell, CellStyle};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_liquid_glass::init())
        .manage(commands::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::create_terminal,
            commands::write_to_terminal,
            commands::resize_terminal,
            commands::get_screen_update,
            commands::close_terminal,
            commands::stream_terminal,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
