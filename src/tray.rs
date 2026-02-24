use std::path::PathBuf;
use std::sync::mpsc;

use ksni::blocking::TrayMethods;

use crate::shared::SharedStateRef;
use crate::sparkline;

const SECTION_WIDTH: u32 = 66;
const ICON_HEIGHT: u32 = 22;
const ICON_NAME: &str = "cpu-monitor-tray";

#[derive(Debug, Clone)]
pub enum TrayAction {
    ShowMonitor,
    ShowSettings,
    Quit,
}

pub struct CpuTray {
    state: SharedStateRef,
    action_tx: mpsc::Sender<TrayAction>,
    icon_dir: PathBuf,
    pub icon_flip: bool,
}

impl CpuTray {
    pub fn new(state: SharedStateRef, action_tx: mpsc::Sender<TrayAction>, icon_dir: PathBuf) -> Self {
        Self { state, action_tx, icon_dir, icon_flip: false }
    }
}

impl ksni::Tray for CpuTray {
    fn id(&self) -> String {
        "cpu-monitor".into()
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::SystemServices
    }

    fn title(&self) -> String {
        "CPU Monitor".into()
    }

    fn icon_theme_path(&self) -> String {
        self.icon_dir.to_string_lossy().into_owned()
    }

    fn icon_name(&self) -> String {
        let (history, mem_frac, pkg_temp) = if let Ok(locked) = self.state.lock() {
            let hist: Vec<f32> = locked.cpu_history.iter().copied().collect();
            let mf = locked.latest_memory.as_ref()
                .map(|m| m.usage_fraction() as f32)
                .unwrap_or(0.0);
            let pt = locked.latest_temps.as_ref()
                .and_then(|t| t.package_temp);
            (hist, mf, pt)
        } else {
            (vec![], 0.0, None)
        };

        let suffix = if self.icon_flip { "a" } else { "b" };
        let name = format!("{ICON_NAME}-{suffix}");
        let png_path = self.icon_dir.join(format!("{name}.png"));
        sparkline::render_tray_icon(&history, mem_frac, pkg_temp, SECTION_WIDTH, ICON_HEIGHT, &png_path);

        name
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            StandardItem {
                label: "Show Monitor".into(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.action_tx.send(TrayAction::ShowMonitor);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Settings".into(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.action_tx.send(TrayAction::ShowSettings);
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.action_tx.send(TrayAction::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.action_tx.send(TrayAction::ShowMonitor);
    }
}

/// Spawn the ksni tray in a background thread, returning the Handle for icon updates.
pub fn spawn_tray(
    state: SharedStateRef,
    action_tx: mpsc::Sender<TrayAction>,
) -> ksni::blocking::Handle<CpuTray> {
    // Create temp dir for icon PNGs
    let icon_dir = std::env::temp_dir().join("cpu-monitor-icons");
    let _ = std::fs::create_dir_all(&icon_dir);

    let tray = CpuTray::new(state, action_tx, icon_dir);
    tray.spawn().expect("Failed to spawn tray icon")
}
