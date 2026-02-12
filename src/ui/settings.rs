use gtk4::prelude::*;
use gtk4::{Adjustment, Box as GtkBox, Button, Label, Orientation, SpinButton, Window};

use crate::shared::SharedStateRef;

pub struct SettingsWindow {
    pub window: Window,
}

impl SettingsWindow {
    pub fn new(parent: &Window, state: SharedStateRef) -> Self {
        let window = Window::builder()
            .title("CPU Monitor — Settings")
            .default_width(350)
            .default_height(150)
            .transient_for(parent)
            .modal(true)
            .resizable(false)
            .build();

        let vbox = GtkBox::new(Orientation::Vertical, 12);
        vbox.set_margin_top(20);
        vbox.set_margin_bottom(20);
        vbox.set_margin_start(20);
        vbox.set_margin_end(20);

        let hbox = GtkBox::new(Orientation::Horizontal, 10);
        let label = Label::new(Some("History length (seconds):"));
        let adjustment = Adjustment::new(60.0, 10.0, 600.0, 1.0, 10.0, 0.0);
        let spinner = SpinButton::new(Some(&adjustment), 1.0, 0);
        spinner.set_hexpand(true);

        // Read current value
        if let Ok(locked) = state.lock() {
            spinner.set_value(locked.history_length as f64);
        }

        hbox.append(&label);
        hbox.append(&spinner);
        vbox.append(&hbox);

        let apply_btn = Button::with_label("Apply");
        apply_btn.add_css_class("suggested-action");

        let state_clone = state.clone();
        let window_clone = window.clone();
        apply_btn.connect_clicked(move |_| {
            let new_len = spinner.value() as usize;
            if let Ok(mut locked) = state_clone.lock() {
                locked.set_history_length(new_len);
            }
            window_clone.set_visible(false);
        });

        vbox.append(&apply_btn);
        window.set_child(Some(&vbox));

        // Hide on close instead of destroy
        window.connect_close_request(|win| {
            win.set_visible(false);
            gtk4::glib::Propagation::Stop
        });

        Self { window }
    }

    pub fn show(&self, state: &SharedStateRef) {
        // Refresh spinner value when showing
        if let Some(child) = self.window.child() {
            if let Some(vbox) = child.downcast_ref::<GtkBox>() {
                if let Some(first) = vbox.first_child() {
                    if let Some(hbox) = first.downcast_ref::<GtkBox>() {
                        // Get the spinner (second child of hbox)
                        if let Some(label_widget) = hbox.first_child() {
                            if let Some(spinner_widget) = label_widget.next_sibling() {
                                if let Some(spinner) = spinner_widget.downcast_ref::<SpinButton>() {
                                    if let Ok(locked) = state.lock() {
                                        spinner.set_value(locked.history_length as f64);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        self.window.set_visible(true);
    }
}
