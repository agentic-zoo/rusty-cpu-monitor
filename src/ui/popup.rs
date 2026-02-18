use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::{Box as GtkBox, DrawingArea, Label, Orientation, Separator, Window};

use crate::shared::{SharedStateRef, UiSnapshot};
use crate::ui::{core_bars, cpu_graph, memory_breakdown, memory_gauge};

pub struct PopupWindow {
    pub window: Window,
    pub snapshot: Rc<RefCell<UiSnapshot>>,
    cpu_graph_area: DrawingArea,
    core_bars_area: DrawingArea,
    memory_gauge_area: DrawingArea,
    memory_breakdown_area: DrawingArea,
    header_label: Label,
}

impl PopupWindow {
    pub fn new() -> Self {
        let window = Window::builder()
            .title("CPU Monitor")
            .default_width(500)
            .default_height(920)
            .resizable(true)
            .build();

        let snapshot = Rc::new(RefCell::new(UiSnapshot::empty()));

        let vbox = GtkBox::new(Orientation::Vertical, 8);
        vbox.set_margin_top(12);
        vbox.set_margin_bottom(12);
        vbox.set_margin_start(12);
        vbox.set_margin_end(12);

        // Header
        let header_label = Label::new(Some("CPU Monitor"));
        header_label.add_css_class("title-3");
        vbox.append(&header_label);

        // CPU graph section
        let graph_label = Label::new(Some("CPU Usage"));
        graph_label.set_halign(gtk4::Align::Start);
        graph_label.add_css_class("heading");
        vbox.append(&graph_label);

        let cpu_graph_area = DrawingArea::new();
        cpu_graph_area.set_vexpand(true);
        cpu_graph::setup_draw(&cpu_graph_area, snapshot.clone());
        vbox.append(&cpu_graph_area);

        vbox.append(&Separator::new(Orientation::Horizontal));

        // Per-core bars section
        let cores_label = Label::new(Some("Per-Core Usage"));
        cores_label.set_halign(gtk4::Align::Start);
        cores_label.add_css_class("heading");
        vbox.append(&cores_label);

        let core_bars_area = DrawingArea::new();
        core_bars_area.set_vexpand(true);
        core_bars::setup_draw(&core_bars_area, snapshot.clone());
        vbox.append(&core_bars_area);

        vbox.append(&Separator::new(Orientation::Horizontal));

        // Memory gauge section
        let mem_label = Label::new(Some("Memory"));
        mem_label.set_halign(gtk4::Align::Start);
        mem_label.add_css_class("heading");
        vbox.append(&mem_label);

        let memory_gauge_area = DrawingArea::new();
        memory_gauge::setup_draw(&memory_gauge_area, snapshot.clone());
        vbox.append(&memory_gauge_area);

        vbox.append(&Separator::new(Orientation::Horizontal));

        // Memory by application section
        let breakdown_label = Label::new(Some("Memory by Application"));
        breakdown_label.set_halign(gtk4::Align::Start);
        breakdown_label.add_css_class("heading");
        vbox.append(&breakdown_label);

        let memory_breakdown_area = DrawingArea::new();
        memory_breakdown::setup_draw(&memory_breakdown_area, snapshot.clone());
        vbox.append(&memory_breakdown_area);

        // Wrap in ScrolledWindow for vertical scrolling
        let scrolled = gtk4::ScrolledWindow::new();
        scrolled.set_child(Some(&vbox));
        scrolled.set_vexpand(true);
        scrolled.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        window.set_child(Some(&scrolled));

        // Hide on close instead of destroy
        window.connect_close_request(|win| {
            win.set_visible(false);
            gtk4::glib::Propagation::Stop
        });

        // Dark theme
        if let Some(settings) = gtk4::Settings::default() {
            settings.set_gtk_application_prefer_dark_theme(true);
        }

        Self {
            window,
            snapshot,
            cpu_graph_area,
            core_bars_area,
            memory_gauge_area,
            memory_breakdown_area,
            header_label,
        }
    }

    pub fn refresh(&self, state: &SharedStateRef) {
        if let Ok(locked) = state.lock() {
            let snap = UiSnapshot::from_shared(&locked);
            self.header_label.set_text(&format!(
                "CPU Monitor — {} physical / {} logical cores",
                snap.num_physical_cores, snap.num_logical_cores
            ));
            *self.snapshot.borrow_mut() = snap;
        }
        self.cpu_graph_area.queue_draw();
        self.core_bars_area.queue_draw();
        self.memory_gauge_area.queue_draw();
        self.memory_breakdown_area.queue_draw();
    }
}
