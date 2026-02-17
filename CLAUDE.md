# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Run

```bash
# Prerequisites (Ubuntu/Debian)
sudo apt install libgtk-4-dev libdbus-1-dev

# Build and run
cargo build --release
cargo run --release
```

No test suite exists. The project has no linter or formatter configuration beyond default `cargo clippy` and `cargo fmt`.

## Architecture

Rusty CPU Monitor is a Linux system tray CPU/memory monitor (~800 lines of Rust). It uses a **three-thread architecture**:

1. **Monitor thread** (`monitor.rs`) — samples CPU and memory via `sysinfo` every second, writes to shared state
2. **GTK main thread** (`main.rs` + `ui/`) — drives the popup dashboard window, renders charts with Cairo
3. **Tray thread** (`tray.rs`) — runs the `ksni` D-Bus event loop for the system tray icon

**Thread communication:** `Arc<Mutex<SharedState>>` holds live metrics. The UI thread copies it into a non-mutex `UiSnapshot` before rendering. Tray-to-GTK actions (show window, open settings, quit) flow through an `mpsc` channel with a `TrayAction` enum.

**Tray icon rendering** (`sparkline.rs`) generates a 132x22px PNG with a memory bar (left half) and CPU sparkline (right half). Icon filenames alternate between `-a` and `-b` suffixes to force desktop environment cache invalidation.

**UI windows** (`ui/`) hide rather than destroy on close for instant reopen. The popup contains three Cairo-drawn panels: CPU history graph, per-core bars, and a circular memory gauge. All use a dark theme (RGB 0.12, 0.12, 0.15) with green→yellow→red color coding by load level.

## Key Dependencies

- `ksni` — system tray via StatusNotifierItem/D-Bus (Linux only)
- `gtk4` — popup window and widget layout
- `sysinfo` — cross-platform system metrics
- `cairo-rs` — custom 2D drawing for charts/gauges
- `png` — encoding dynamic tray icons
