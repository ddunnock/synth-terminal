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

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(commands::AppState::default());

    // Add liquid glass plugin on macOS
    #[cfg(target_os = "macos")]
    {
        builder = builder.plugin(tauri_plugin_liquid_glass::init());
    }

    builder
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();

            // Open dev tools in debug builds
            #[cfg(debug_assertions)]
            {
                window.open_devtools();
            }

            // Apply liquid glass effect on macOS
            #[cfg(target_os = "macos")]
            {
                use tauri_plugin_liquid_glass::{LiquidGlassExt, LiquidGlassConfig, GlassMaterialVariant};
                use cocoa::base::id;

                // Apply glass effect with custom settings
                let _ = app.liquid_glass().set_effect(&window, LiquidGlassConfig {
                    enabled: true,
                    corner_radius: 10.0,
                    tint_color: Some("#1a112830".into()), // Very transparent dark purple (~19% alpha)
                    variant: GlassMaterialVariant::Clear,
                });

                // Force the visual effect to always be active (not change on focus)
                let ns_window = window.ns_window().unwrap() as id;
                unsafe {
                    force_always_active_vibrancy(ns_window);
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
            commands::stream_terminal_raw,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Force all NSVisualEffectViews to stay active regardless of window focus
#[cfg(target_os = "macos")]
unsafe fn force_always_active_vibrancy(ns_window: cocoa::base::id) {
    use objc::{msg_send, sel, sel_impl};

    unsafe {
        // Get content view
        let content_view: cocoa::base::id = msg_send![ns_window, contentView];
        if content_view == cocoa::base::nil {
            return;
        }

        // Recursively find and set state on all NSVisualEffectViews
        set_active_state_recursive(content_view);
    }
}

#[cfg(target_os = "macos")]
unsafe fn set_active_state_recursive(view: cocoa::base::id) {
    use objc::{msg_send, sel, sel_impl};
    use objc::runtime::Class;

    unsafe {
        // Check if this view is an NSVisualEffectView
        if let Some(visual_effect_class) = Class::get("NSVisualEffectView") {
            let is_visual_effect: bool = msg_send![view, isKindOfClass: visual_effect_class];

            if is_visual_effect {
                // Set state to Active (1) - always show effect regardless of focus
                let _: () = msg_send![view, setState: 1i64];
            }
        }

        // Check subviews
        let subviews: cocoa::base::id = msg_send![view, subviews];
        if subviews != cocoa::base::nil {
            let count: usize = msg_send![subviews, count];
            for i in 0..count {
                let subview: cocoa::base::id = msg_send![subviews, objectAtIndex: i];
                set_active_state_recursive(subview);
            }
        }
    }
}
