mod monitor;
mod process_categories;
mod shared;
mod sparkline;
mod tray;
mod ui;

use std::sync::{mpsc, Arc, Mutex};

use gtk4::glib;
use gtk4::prelude::*;

use shared::SharedState;
use tray::TrayAction;
use ui::popup::PopupWindow;
use ui::settings::SettingsWindow;

fn main() {
    // Initialize GTK (no Application — we're a tray app)
    gtk4::init().expect("Failed to initialize GTK4");

    // Detect cores
    let (physical, logical) = monitor::detect_cores();

    // Create shared state
    let state = Arc::new(Mutex::new(SharedState::new(physical, logical)));

    // Create action channel for tray → GTK communication
    let (action_tx, action_rx) = mpsc::channel::<TrayAction>();

    // Spawn monitor thread
    monitor::spawn_monitor(state.clone());

    // Spawn tray (ksni blocking API — runs D-Bus loop internally)
    let tray_handle = tray::spawn_tray(state.clone(), action_tx);

    // Build UI windows (hidden initially)
    let popup = PopupWindow::new();
    let settings = SettingsWindow::new(&popup.window, state.clone());

    // Clone window references for the action handler
    let popup_window = popup.window.clone();

    // 1-second timer: refresh UI + tray icon
    let state_for_refresh = state.clone();
    glib::timeout_add_local(std::time::Duration::from_secs(1), move || {
        popup.refresh(&state_for_refresh);
        tray_handle.update(|tray| tray.icon_flip = !tray.icon_flip);
        glib::ControlFlow::Continue
    });

    // 100ms timer: drain tray action channel
    let state_for_actions = state.clone();
    let main_loop = glib::MainLoop::new(None, false);
    let main_loop_quit = main_loop.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        while let Ok(action) = action_rx.try_recv() {
            match action {
                TrayAction::ShowMonitor => {
                    popup_window.set_visible(true);
                    popup_window.present();
                }
                TrayAction::ShowSettings => {
                    settings.show(&state_for_actions);
                }
                TrayAction::Quit => {
                    main_loop_quit.quit();
                    return glib::ControlFlow::Break;
                }
            }
        }
        glib::ControlFlow::Continue
    });

    // Run the GLib main loop (blocks until quit)
    main_loop.run();
}
