use std::io::BufWriter;
use std::path::Path;

/// Render a sparkline as a PNG file. Returns true on success.
pub fn render_to_png(history: &[f32], width: u32, height: u32, path: &Path) -> bool {
    let w = width as usize;
    let h = height as usize;

    // RGBA buffer
    let mut buf = vec![0u8; w * h * 4];

    if !history.is_empty() {
        let num_cols = history.len().min(w);
        let start = history.len() - num_cols;
        let x_offset = w - num_cols;

        for (i, &value) in history[start..].iter().enumerate() {
            let x = x_offset + i;
            let frac = (value / 100.0).clamp(0.0, 1.0);
            let filled_pixels = (frac * h as f32).round() as usize;

            let (r, g, b) = usage_color(frac);

            for row in 0..filled_pixels {
                let y = h - 1 - row;
                let offset = (y * w + x) * 4;
                buf[offset] = r;
                buf[offset + 1] = g;
                buf[offset + 2] = b;
                buf[offset + 3] = 255;
            }
        }
    }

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
    png_writer.write_image_data(&buf).is_ok()
}

/// Returns (R, G, B) for a usage fraction 0.0–1.0
fn usage_color(frac: f32) -> (u8, u8, u8) {
    if frac < 0.5 {
        let t = frac / 0.5;
        let r = (t * 255.0) as u8;
        let g = 255;
        let b = 0;
        (r, g, b)
    } else {
        let t = (frac - 0.5) / 0.5;
        let r = 255;
        let g = ((1.0 - t) * 255.0) as u8;
        let b = 0;
        (r, g, b)
    }
}
