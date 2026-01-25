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

use tauri::Manager;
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
        .plugin(tauri_plugin_mcp_bridge::init())
        .manage(commands::AppState::default())
        .setup(|app| {
            // Ensure window is properly configured for transparency
            // The liquid-glass plugin expects these settings but doesn't set them
            #[cfg(target_os = "macos")]
            {
                use cocoa::appkit::NSWindow;
                use cocoa::base::id;

                if let Some(window) = app.get_webview_window("main") {
                    let ns_window = window.ns_window().unwrap() as id;
                    unsafe {
                        // Explicitly set window to non-opaque with clear background
                        // This is required for liquid glass to show through
                        ns_window.setOpaque_(cocoa::base::NO);
                        ns_window.setBackgroundColor_(
                            cocoa::appkit::NSColor::clearColor(cocoa::base::nil)
                        );
                    }
                }
            }
            Ok(())
        })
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
