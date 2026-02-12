use std::cell::RefCell;
use std::rc::Rc;

use gtk4::prelude::*;
use gtk4::DrawingArea;

use crate::shared::UiSnapshot;

pub fn setup_draw(area: &DrawingArea, snapshot_ref: Rc<RefCell<UiSnapshot>>) {
    area.set_content_width(460);
    area.set_content_height(180);

    area.set_draw_func(move |_area, cr: &cairo::Context, width, height| {
        let w = width as f64;
        let h = height as f64;
        let snap = snapshot_ref.borrow();

        // Background
        cr.set_source_rgb(0.12, 0.12, 0.15);
        cr.rectangle(0.0, 0.0, w, h);
        let _ = cr.fill();

        let margin_left = 40.0;
        let margin_right = 10.0;
        let margin_top = 10.0;
        let margin_bottom = 20.0;
        let plot_w = w - margin_left - margin_right;
        let plot_h = h - margin_top - margin_bottom;

        // Grid lines at 25%, 50%, 75%
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.15);
        cr.set_line_width(0.5);
        for pct in &[25.0, 50.0, 75.0] {
            let y = margin_top + plot_h * (1.0 - pct / 100.0);
            cr.move_to(margin_left, y);
            cr.line_to(w - margin_right, y);
            let _ = cr.stroke();
        }

        // Y-axis labels
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.6);
        cr.set_font_size(10.0);
        for pct in &[0.0_f64, 25.0, 50.0, 75.0, 100.0] {
            let y = margin_top + plot_h * (1.0 - pct / 100.0);
            let label = format!("{}%", *pct as i32);
            cr.move_to(2.0, y + 4.0);
            let _ = cr.show_text(&label);
        }

        // Plot area border
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.2);
        cr.set_line_width(1.0);
        cr.rectangle(margin_left, margin_top, plot_w, plot_h);
        let _ = cr.stroke();

        let history = &snap.cpu_history;
        if history.is_empty() {
            return;
        }

        let max_points = snap.history_length;
        let num_points = history.len();

        // Right-aligned: compute x positions
        let x_step = if max_points > 1 {
            plot_w / (max_points - 1) as f64
        } else {
            plot_w
        };

        let x_start_offset = (max_points - num_points) as f64 * x_step;

        // Build path
        let points: Vec<(f64, f64)> = history
            .iter()
            .enumerate()
            .map(|(i, &val)| {
                let x = margin_left + x_start_offset + i as f64 * x_step;
                let frac = (val as f64 / 100.0).clamp(0.0, 1.0);
                let y = margin_top + plot_h * (1.0 - frac);
                (x, y)
            })
            .collect();

        // Filled area
        cr.move_to(points[0].0, margin_top + plot_h);
        for &(x, y) in &points {
            cr.line_to(x, y);
        }
        cr.line_to(points.last().unwrap().0, margin_top + plot_h);
        cr.close_path();
        cr.set_source_rgba(0.2, 0.5, 1.0, 0.25);
        let _ = cr.fill();

        // Line
        cr.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            cr.line_to(x, y);
        }
        cr.set_source_rgba(0.3, 0.6, 1.0, 1.0);
        cr.set_line_width(1.5);
        let _ = cr.stroke();

        // Current value label
        if let Some(&last_val) = history.last() {
            let label = format!("{:.1}%", last_val);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.9);
            cr.set_font_size(13.0);
            let extents = cr.text_extents(&label).unwrap();
            cr.move_to(w - margin_right - extents.width() - 4.0, margin_top + 16.0);
            let _ = cr.show_text(&label);
        }
    });
}
