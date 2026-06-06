use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::DrawingArea;

use crate::shared::UiSnapshot;

pub fn setup_draw(area: &DrawingArea, snapshot_ref: Rc<RefCell<UiSnapshot>>) {
    area.set_content_width(460);
    area.set_content_height(250);

    area.set_draw_func(move |_area, cr: &cairo::Context, width, height| {
        let w = width as f64;
        let h = height as f64;
        let snap = snapshot_ref.borrow();

        // Background
        cr.set_source_rgb(0.12, 0.12, 0.15);
        cr.rectangle(0.0, 0.0, w, h);
        let _ = cr.fill();

        let proc_mem = match &snap.latest_process_mem {
            Some(pm) if !pm.groups.is_empty() => pm,
            _ => {
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.4);
                cr.set_font_size(12.0);
                cr.move_to(10.0, h / 2.0);
                let _ = cr.show_text("Waiting for process data...");
                return;
            }
        };

        let total_mem = snap
            .latest_memory
            .as_ref()
            .map(|m| m.total_bytes)
            .unwrap_or(1);

        let label_width = 120.0;
        let size_label_width = 70.0;
        let bar_max_width = w - label_width - size_label_width - 20.0;
        let bar_height = 14.0;
        let row_spacing = 24.0;
        let sub_row_height = 14.0;
        let margin_top = 5.0;

        let mut y = margin_top;

        for group in &proc_mem.groups {
            if y + bar_height > h {
                break;
            }

            let frac = (group.total_pss as f64 / total_mem as f64).clamp(0.0, 1.0);
            let count = group.processes.len();
            let is_claude = group.comm == "claude";

            // Group label
            cr.set_font_size(11.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.8);
            let label = if count > 1 {
                format!("{} ({})", group.comm, count)
            } else {
                group.comm.clone()
            };
            cr.move_to(5.0, y + bar_height - 2.0);
            let _ = cr.show_text(&label);

            // Bar background
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.08);
            cr.rectangle(label_width, y, bar_max_width, bar_height);
            let _ = cr.fill();

            // Bar fill
            let (r, g, b) = if is_claude {
                (0.0, 0.75, 0.78) // Teal accent for claude
            } else {
                bar_color(frac)
            };
            cr.set_source_rgb(r, g, b);
            let bar_w = (bar_max_width * frac).max(if frac > 0.0 { 2.0 } else { 0.0 });
            cr.rectangle(label_width, y, bar_w, bar_height);
            let _ = cr.fill();

            // Size label
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.7);
            let size_text = format_bytes(group.total_pss);
            cr.move_to(label_width + bar_max_width + 8.0, y + bar_height - 2.0);
            let _ = cr.show_text(&size_text);

            y += row_spacing;

            // Sub-process details for groups with multiple processes
            if count > 1 {
                cr.set_font_size(9.0);
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.45);

                // Show individual PIDs on one or more lines
                let mut sub_x = label_width;
                for proc in &group.processes {
                    let sub_text = format!("PID {}: {}  ", proc.pid, format_bytes(proc.pss_bytes));
                    let extents = cr.text_extents(&sub_text).unwrap();

                    if sub_x + extents.width() > label_width + bar_max_width + size_label_width
                        && sub_x > label_width
                    {
                        // Wrap to next line
                        y += sub_row_height;
                        sub_x = label_width;
                        if y > h {
                            break;
                        }
                    }

                    cr.move_to(sub_x, y - 2.0);
                    let _ = cr.show_text(&sub_text);
                    sub_x += extents.width();
                }
                y += sub_row_height - 4.0;
            }
        }
    });
}

fn bar_color(frac: f64) -> (f64, f64, f64) {
    if frac < 0.05 {
        (0.2, 0.8, 0.3) // Green
    } else if frac < 0.15 {
        let t = (frac - 0.05) / 0.10;
        (0.2 + 0.7 * t, 0.8 - 0.02 * t, 0.3 - 0.2 * t)
    } else {
        (0.9, 0.6, 0.1) // Orange-yellow
    }
}

fn format_bytes(bytes: u64) -> String {
    const GIB: u64 = 1024 * 1024 * 1024;
    const MIB: u64 = 1024 * 1024;
    if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else {
        format!("{:.0} MiB", bytes as f64 / MIB as f64)
    }
}
