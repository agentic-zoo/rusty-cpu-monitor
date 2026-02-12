use std::io::BufWriter;
use std::path::Path;

/// Render combined tray icon: memory bar (left) + CPU sparkline (right).
/// Total width = section_width * 2, height = height.
pub fn render_tray_icon(
    cpu_history: &[f32],
    mem_fraction: f32,
    section_width: u32,
    height: u32,
    path: &Path,
) -> bool {
    let sw = section_width as usize;
    let total_w = sw * 2;
    let h = height as usize;
    let gap = 2; // 2px gap between sections

    let mut buf = vec![0u8; total_w * h * 4];

    // --- Left half: memory horizontal bar (htop-style) ---
    let mem_frac = mem_fraction.clamp(0.0, 1.0);
    let bar_end = sw.saturating_sub(gap); // leave gap on right edge
    let filled_cols = (mem_frac * bar_end as f32).round() as usize;
    let (mr, mg, mb) = mem_color(mem_frac);

    // Draw a 1px dark border around the bar area
    for y in 0..h {
        for x in 0..bar_end {
            let offset = (y * total_w + x) * 4;
            if y == 0 || y == h - 1 || x == 0 || x == bar_end - 1 {
                // Border
                buf[offset] = 80;
                buf[offset + 1] = 80;
                buf[offset + 2] = 80;
                buf[offset + 3] = 255;
            } else if x <= filled_cols {
                // Filled portion
                buf[offset] = mr;
                buf[offset + 1] = mg;
                buf[offset + 2] = mb;
                buf[offset + 3] = 255;
            } else {
                // Empty portion - dark background
                buf[offset] = 30;
                buf[offset + 1] = 30;
                buf[offset + 2] = 35;
                buf[offset + 3] = 255;
            }
        }
    }

    // --- Right half: CPU sparkline (vertical bars) ---
    if !cpu_history.is_empty() {
        let spark_start_x = sw; // right half starts here
        let spark_w = sw;
        let num_cols = cpu_history.len().min(spark_w);
        let start = cpu_history.len() - num_cols;
        let x_offset = spark_w - num_cols;

        for (i, &value) in cpu_history[start..].iter().enumerate() {
            let x = spark_start_x + x_offset + i;
            let frac = (value / 100.0).clamp(0.0, 1.0);
            let filled_pixels = (frac * h as f32).round() as usize;
            let (r, g, b) = cpu_color(frac);

            for row in 0..filled_pixels {
                let y = h - 1 - row;
                let offset = (y * total_w + x) * 4;
                buf[offset] = r;
                buf[offset + 1] = g;
                buf[offset + 2] = b;
                buf[offset + 3] = 255;
            }
        }
    }

    write_png(&buf, total_w as u32, height, path)
}

fn write_png(buf: &[u8], width: u32, height: u32, path: &Path) -> bool {
    let file = match std::fs::File::create(path) {
        Ok(f) => f,
        Err(_) => return false,
    };
    let writer = BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut png_writer = match encoder.write_header() {
        Ok(w) => w,
        Err(_) => return false,
    };
    png_writer.write_image_data(buf).is_ok()
}

/// CPU sparkline color: green → yellow → red
fn cpu_color(frac: f32) -> (u8, u8, u8) {
    if frac < 0.5 {
        let t = frac / 0.5;
        ((t * 255.0) as u8, 255, 0)
    } else {
        let t = (frac - 0.5) / 0.5;
        (255, ((1.0 - t) * 255.0) as u8, 0)
    }
}

/// Memory bar color: green (<50%), yellow (50-80%), red (>80%)
fn mem_color(frac: f32) -> (u8, u8, u8) {
    if frac < 0.5 {
        (50, 200, 80)
    } else if frac < 0.8 {
        (220, 200, 30)
    } else {
        (220, 50, 40)
    }
}
