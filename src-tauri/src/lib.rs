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
        .manage(commands::AppState::default())
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            
            // Apply macOS vibrancy/glass effect
            #[cfg(target_os = "macos")]
            {
                use cocoa::appkit::NSWindow;
                use cocoa::base::id;
                
                let ns_window = window.ns_window().unwrap() as id;
                unsafe {
                    // Enable full transparency
                    ns_window.setOpaque_(cocoa::base::NO);
                    ns_window.setBackgroundColor_(cocoa::appkit::NSColor::clearColor(cocoa::base::nil));
                    
                    // Apply vibrancy effect (glass blur)
                    apply_vibrancy(ns_window);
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

/// Apply macOS vibrancy (glass blur effect)
#[cfg(target_os = "macos")]
unsafe fn apply_vibrancy(ns_window: cocoa::base::id) {
    use cocoa::base::nil;
    use objc::{class, msg_send, sel, sel_impl};
    
    // Create visual effect view
    let visual_effect_view: cocoa::base::id = msg_send![class!(NSVisualEffectView), alloc];
    let visual_effect_view: cocoa::base::id = msg_send![visual_effect_view, init];
    
    // Set material to dark (for synthwave aesthetic)
    // NSVisualEffectMaterialDark = 4
    // NSVisualEffectMaterialUltraDark = 9
    let _: () = msg_send![visual_effect_view, setMaterial: 9i64];
    
    // Set blending mode to behindWindow
    // NSVisualEffectBlendingModeBehindWindow = 0
    let _: () = msg_send![visual_effect_view, setBlendingMode: 0i64];
    
    // Set state to active
    // NSVisualEffectStateActive = 1
    let _: () = msg_send![visual_effect_view, setState: 1i64];
    
    // Get content view and add visual effect view
    let content_view: cocoa::base::id = msg_send![ns_window, contentView];
    let _: () = msg_send![content_view, addSubview: visual_effect_view positioned: 1i64 relativeTo: nil]; // NSWindowBelow = 1
    
    // Make visual effect view fill the window
    let _: () = msg_send![visual_effect_view, setAutoresizingMask: 18u64]; // NSViewWidthSizable | NSViewHeightSizable
    let bounds: cocoa::foundation::NSRect = msg_send![content_view, bounds];
    let _: () = msg_send![visual_effect_view, setFrame: bounds];
}
