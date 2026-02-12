use std::path::PathBuf;
use std::sync::mpsc;

use ksni::blocking::TrayMethods;

use crate::shared::SharedStateRef;
use crate::sparkline;

const ICON_WIDTH: u32 = 66;
const ICON_HEIGHT: u32 = 22;
const ICON_NAME: &str = "cpu-monitor-sparkline";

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
        // Write current sparkline PNG on each call
        let history: Vec<f32> = if let Ok(locked) = self.state.lock() {
            locked.cpu_history.iter().copied().collect()
        } else {
            vec![]
        };

        // Alternate between two filenames to bust the appindicator icon cache
        let suffix = if self.icon_flip { "a" } else { "b" };
        let name = format!("{ICON_NAME}-{suffix}");
        let png_path = self.icon_dir.join(format!("{name}.png"));
        sparkline::render_to_png(&history, ICON_WIDTH, ICON_HEIGHT, &png_path);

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
