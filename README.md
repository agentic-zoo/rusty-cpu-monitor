# Rusty CPU Monitor

A lightweight system tray application for real-time CPU and memory monitoring on Linux desktops. Built in Rust with GTK4 and Cairo, it provides at-a-glance performance metrics directly in your system tray alongside a detailed popup dashboard.

![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange)
![GTK4](https://img.shields.io/badge/GTK-4-blue)
![Platform](https://img.shields.io/badge/Platform-Linux-green)

## Features

### System Tray Icon

A compact, auto-updating tray icon packs two visualizations side-by-side:

- **Memory Bar** (left) — An htop-style horizontal bar showing current RAM usage. Color-coded green/yellow/red based on utilization thresholds (<50% / 50-80% / >80%).
- **CPU Sparkline** (right) — A miniature bar chart of recent CPU history with a smooth green-to-yellow-to-red color gradient that shifts as load increases.

The icon updates every second and uses a cache-busting mechanism to ensure the desktop environment always displays the latest reading.

### Popup Dashboard

Click the tray icon (or select "Show Monitor" from the menu) to open a detailed monitoring window with three panels:

- **CPU History Graph** — A line chart plotting global CPU usage over a configurable time window (default 60 seconds). Includes grid lines at 25% intervals, a filled area under the curve, and a live percentage readout.
- **Per-Core Bars** — Horizontal progress bars for every logical core, each labeled and color-coded by load. Adapts its layout dynamically to the number of cores detected.
- **Memory Gauge** — A circular arc gauge showing RAM consumption as a percentage, with used/total figures displayed in GiB.

The popup hides (rather than destroying) on close, so reopening it is instant.

### Settings

A simple settings dialog lets you adjust the **history length** — the number of seconds of CPU data to retain and display — from 10 to 600 seconds. Changes take effect immediately.

### Tray Menu

Right-click the tray icon for quick access to:

- **Show Monitor** — Open/raise the popup dashboard
- **Settings** — Adjust history length
- **Quit** — Exit the application

## Architecture

```
┌──────────────┐    Arc<Mutex<SharedState>>    ┌──────────────────┐
│   Monitor    │ ──────────────────────────────>│   GTK4 Main      │
│   Thread     │   writes CPU/memory data       │   Thread          │
│  (1s loop)   │                                │  - Popup window   │
└──────────────┘                                │  - Cairo drawing  │
                                                │  - Settings       │
┌──────────────┐                                └──────────────────┘
│   Tray       │                                        │
│   Thread     │<── reads snapshots ────────────────────┘
│  (ksni)      │    renders PNG icons
└──────────────┘
```

Three threads cooperate through a shared, mutex-protected state:

1. **Monitor thread** — Samples CPU (global + per-core) and memory usage every second using the `sysinfo` crate, maintaining a rolling history buffer.
2. **GTK main thread** — Drives the popup UI, redraws graphs with Cairo, and dispatches tray menu actions.
3. **Tray thread** — Runs the ksni (StatusNotifierItem/D-Bus) event loop and renders the tray icon as a dynamically generated PNG.

## Dependencies

| Crate | Purpose |
|-------|---------|
| [ksni](https://crates.io/crates/ksni) | System tray integration via the StatusNotifierItem D-Bus protocol |
| [gtk4](https://crates.io/crates/gtk4) | Toolkit for the popup window and settings dialog |
| [cairo-rs](https://crates.io/crates/cairo-rs) | Custom drawing for graphs, bars, and gauges |
| [sysinfo](https://crates.io/crates/sysinfo) | Cross-platform system information (CPU, memory, core topology) |
| [png](https://crates.io/crates/png) | Encoding tray icon images |

## Building

### Prerequisites

- Rust toolchain (stable, 2021 edition)
- GTK4 development libraries
- D-Bus (for ksni tray protocol)

On Ubuntu/Debian:

```bash
sudo apt install libgtk-4-dev libdbus-1-dev
```

### Compile and Run

```bash
cargo build --release
./target/release/rusty-cpu-monitor
```

Or run directly:

```bash
cargo run --release
```

The application will appear as a tray icon. Click it to open the dashboard.

## Project Structure

```
src/
├── main.rs           Entry point — initializes GTK, spawns threads, runs event loop
├── monitor.rs        Background system monitor (CPU + memory sampling)
├── shared.rs         Thread-safe shared state and data structures
├── sparkline.rs      Tray icon renderer (PNG generation with memory bar + sparkline)
├── tray.rs           System tray integration (ksni menus, actions, icon management)
└── ui/
    ├── mod.rs        UI module exports
    ├── popup.rs      Main popup window container
    ├── cpu_graph.rs  CPU usage history line chart (Cairo)
    ├── core_bars.rs  Per-core horizontal bar visualization (Cairo)
    ├── memory_gauge.rs  Circular memory usage gauge (Cairo)
    └── settings.rs   History length configuration dialog
```

## Platform Support

Designed for Linux desktops that support the StatusNotifierItem (SNI) tray protocol, including:

- GNOME (with AppIndicator/SNI extension)
- KDE Plasma
- Ubuntu (default desktop)

Wayland and X11 are both supported through GTK4 and the D-Bus-based tray protocol.

## License

This project is provided as-is for personal and educational use.
