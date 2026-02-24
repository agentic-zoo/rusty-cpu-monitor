use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::DrawingArea;

use crate::shared::UiSnapshot;

pub fn setup_draw(area: &DrawingArea, snapshot_ref: Rc<RefCell<UiSnapshot>>) {
    area.set_content_width(460);
    area.set_content_height(200);

    area.set_draw_func(move |_area, cr: &cairo::Context, width, height| {
        let w = width as f64;
        let h = height as f64;
        let snap = snapshot_ref.borrow();

        // Background
        cr.set_source_rgb(0.12, 0.12, 0.15);
        cr.rectangle(0.0, 0.0, w, h);
        let _ = cr.fill();

        let per_core = match &snap.latest_cpu {
            Some(reading) => &reading.per_core_usage,
            None => return,
        };

        let num_cores = per_core.len();
        if num_cores == 0 {
            return;
        }

        let core_temps = snap.latest_temps.as_ref().map(|t| &t.core_temps);
        let has_temps = core_temps.map_or(false, |t| !t.is_empty());

        let label_width = 55.0;
        let temp_width = if has_temps { 45.0 } else { 0.0 };
        let pct_label_width = 50.0;
        let bar_max_width = w - label_width - pct_label_width - temp_width - 20.0;
        let bar_height = 16.0;
        let spacing = if num_cores > 1 {
            ((h - 10.0) / num_cores as f64).min(24.0)
        } else {
            24.0
        };
        let y_start = (h - num_cores as f64 * spacing) / 2.0;

        cr.set_font_size(11.0);

        for (i, &usage) in per_core.iter().enumerate() {
            let y = y_start + i as f64 * spacing;
            let frac = (usage as f64 / 100.0).clamp(0.0, 1.0);

            // Label
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.7);
            let label = format!("Core {}:", i);
            cr.move_to(5.0, y + bar_height - 3.0);
            let _ = cr.show_text(&label);

            // Bar background
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.1);
            cr.rectangle(label_width, y, bar_max_width, bar_height);
            let _ = cr.fill();

            // Bar fill
            let (r, g, b) = bar_color(frac);
            cr.set_source_rgb(r, g, b);
            cr.rectangle(label_width, y, bar_max_width * frac, bar_height);
            let _ = cr.fill();

            // Percentage text
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.8);
            let pct_text = format!("{:.1}%", usage);
            cr.move_to(label_width + bar_max_width + 5.0, y + bar_height - 3.0);
            let _ = cr.show_text(&pct_text);

            // Temperature (per physical core — map logical to physical)
            if let Some(temps) = core_temps {
                // Logical cores map to physical: core i/2 for HT
                let phys_idx = i / 2;
                if let Some(&temp) = temps.get(phys_idx) {
                    let (tr, tg, tb) = temp_color(temp as f64);
                    cr.set_source_rgb(tr, tg, tb);
                    let temp_text = format!("{:.0}°C", temp);
                    cr.move_to(label_width + bar_max_width + pct_label_width + 5.0, y + bar_height - 3.0);
                    let _ = cr.show_text(&temp_text);
                }
            }
        }

        // Package temp in top-right
        if let Some(temps) = &snap.latest_temps {
            if let Some(pkg) = temps.package_temp {
                let (tr, tg, tb) = temp_color(pkg as f64);
                cr.set_source_rgb(tr, tg, tb);
                cr.set_font_size(12.0);
                let text = format!("Pkg: {:.0}°C", pkg);
                let extents = cr.text_extents(&text).unwrap();
                cr.move_to(w - extents.width() - 8.0, 14.0);
                let _ = cr.show_text(&text);
            }
        }
    });
}

fn bar_color(frac: f64) -> (f64, f64, f64) {
    if frac < 0.5 {
        let t = frac / 0.5;
        (t, 0.85, 0.1)
    } else {
        let t = (frac - 0.5) / 0.5;
        (0.9, 0.85 * (1.0 - t), 0.1 * (1.0 - t))
    }
}

fn temp_color(temp: f64) -> (f64, f64, f64) {
    if temp < 40.0 {
        (0.4, 0.7, 1.0)
    } else if temp < 60.0 {
        (0.2, 0.8, 0.3)
    } else if temp < 80.0 {
        (0.86, 0.78, 0.12)
    } else {
        (0.86, 0.2, 0.15)
    }
}
