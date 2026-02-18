use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::DrawingArea;

use crate::shared::UiSnapshot;

pub fn setup_draw(area: &DrawingArea, snapshot_ref: Rc<RefCell<UiSnapshot>>) {
    area.set_content_width(460);
    area.set_content_height(300);

    area.set_draw_func(move |_area, cr, width, height| {
        let w = width as f64;
        let h = height as f64;
        let snap = snapshot_ref.borrow();

        // Dark background
        cr.set_source_rgb(0.12, 0.12, 0.15);
        cr.rectangle(0.0, 0.0, w, h);
        let _ = cr.fill();

        let breakdown = match &snap.latest_process_breakdown {
            Some(b) if !b.categories.is_empty() => b,
            _ => {
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.4);
                cr.set_font_size(12.0);
                cr.move_to(10.0, 20.0);
                let _ = cr.show_text("Collecting process data...");
                return;
            }
        };

        let categories = &breakdown.categories;
        let max_bytes = categories.first().map(|c| c.bytes).unwrap_or(1);

        let label_col_width = 100.0;
        let right_margin = 10.0;
        let stats_width = 110.0;
        let bar_x = label_col_width;
        let bar_max_width = w - label_col_width - right_margin - stats_width;
        let stats_x = bar_x + bar_max_width + 8.0;

        let bar_height = 18.0;
        let row_spacing = 4.0;
        let row_height = bar_height + row_spacing;
        let y_start = 8.0;

        cr.set_font_size(11.0);

        for (i, cat) in categories.iter().enumerate() {
            let y = y_start + i as f64 * row_height;
            if y + bar_height > h {
                break;
            }

            let frac = cat.bytes as f64 / max_bytes as f64;

            // Category label
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.85);
            cr.move_to(5.0, y + bar_height - 4.0);
            let _ = cr.show_text(cat.label);

            // Bar background
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.08);
            cr.rectangle(bar_x, y, bar_max_width, bar_height);
            let _ = cr.fill();

            // Bar fill
            let (r, g, b) = cat.color;
            cr.set_source_rgba(r, g, b, 0.85);
            cr.rectangle(bar_x, y, bar_max_width * frac, bar_height);
            let _ = cr.fill();

            // Stats text: "1.2 GiB (5)"
            let mem_text = format_bytes(cat.bytes);
            let stats = format!("{} ({})", mem_text, cat.process_count);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.7);
            cr.move_to(stats_x, y + bar_height - 4.0);
            let _ = cr.show_text(&stats);
        }
    });
}

fn format_bytes(bytes: u64) -> String {
    let gib = bytes as f64 / (1024.0 * 1024.0 * 1024.0);
    if gib >= 1.0 {
        format!("{:.1} GiB", gib)
    } else {
        let mib = bytes as f64 / (1024.0 * 1024.0);
        format!("{:.0} MiB", mib)
    }
}
