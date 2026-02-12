use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::DrawingArea;

use crate::shared::UiSnapshot;

pub fn setup_draw(area: &DrawingArea, snapshot_ref: Rc<RefCell<UiSnapshot>>) {
    area.set_content_width(200);
    area.set_content_height(200);

    area.set_draw_func(move |_area, cr: &cairo::Context, width, height| {
        let w = width as f64;
        let h = height as f64;
        let snap = snapshot_ref.borrow();

        // Background
        cr.set_source_rgb(0.12, 0.12, 0.15);
        cr.rectangle(0.0, 0.0, w, h);
        let _ = cr.fill();

        let mem = match &snap.latest_memory {
            Some(m) => m,
            None => return,
        };

        let frac = mem.usage_fraction();
        let cx = w / 2.0;
        let cy = h / 2.0 + 5.0;
        let radius = (w.min(h) / 2.0) - 20.0;
        let line_width = 12.0;

        // 270 degrees: from 135° (7 o'clock) to 405° (5 o'clock)
        let start_angle = 135.0 * PI / 180.0;
        let end_angle = 405.0 * PI / 180.0;
        let sweep = end_angle - start_angle; // 270 degrees

        // Track background
        cr.set_line_width(line_width);
        cr.set_line_cap(cairo::LineCap::Round);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.12);
        cr.arc(cx, cy, radius, start_angle, end_angle);
        let _ = cr.stroke();

        // Fill arc
        let (r, g, b) = gauge_color(frac);
        cr.set_source_rgb(r, g, b);
        let fill_angle = start_angle + sweep * frac;
        cr.arc(cx, cy, radius, start_angle, fill_angle);
        let _ = cr.stroke();

        // Center percentage text
        let pct_text = format!("{:.0}%", frac * 100.0);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.95);
        cr.set_font_size(24.0);
        let extents = cr.text_extents(&pct_text).unwrap();
        cr.move_to(cx - extents.width() / 2.0, cy + 4.0);
        let _ = cr.show_text(&pct_text);

        // Detail text: "X.X / Y.Y GiB"
        let used_gib = mem.used_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        let total_gib = mem.total_bytes as f64 / (1024.0 * 1024.0 * 1024.0);
        let detail = format!("{:.1} / {:.1} GiB", used_gib, total_gib);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.6);
        cr.set_font_size(11.0);
        let extents = cr.text_extents(&detail).unwrap();
        cr.move_to(cx - extents.width() / 2.0, cy + 22.0);
        let _ = cr.show_text(&detail);
    });
}

fn gauge_color(frac: f64) -> (f64, f64, f64) {
    if frac < 0.5 {
        (0.2, 0.8, 0.3) // Green
    } else if frac < 0.8 {
        (0.9, 0.8, 0.1) // Yellow
    } else {
        (0.9, 0.2, 0.15) // Red
    }
}
