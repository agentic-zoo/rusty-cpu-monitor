use std::sync::mpsc;

use ksni::blocking::TrayMethods;

use crate::shared::SharedStateRef;
use crate::sparkline;

#[derive(Debug, Clone)]
pub enum TrayAction {
    ShowMonitor,
    ShowSettings,
    Quit,
}

pub struct CpuTray {
    state: SharedStateRef,
    action_tx: mpsc::Sender<TrayAction>,
}

impl CpuTray {
    pub fn new(state: SharedStateRef, action_tx: mpsc::Sender<TrayAction>) -> Self {
        Self { state, action_tx }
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

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let size = 22;
        let history: Vec<f32> = if let Ok(locked) = self.state.lock() {
            locked.cpu_history.iter().copied().collect()
        } else {
            vec![]
        };

        let data = sparkline::render(&history, size, size);

        vec![ksni::Icon {
            width: size,
            height: size,
            data,
        }]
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
    let tray = CpuTray::new(state, action_tx);
    tray.spawn().expect("Failed to spawn tray icon")
}
