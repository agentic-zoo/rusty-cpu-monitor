/// Render a sparkline icon as ARGB32 pixels in network byte order (A, R, G, B).
/// Returns a Vec<u8> of width*height*4 bytes.
pub fn render(history: &[f32], width: i32, height: i32) -> Vec<u8> {
    let w = width as usize;
    let h = height as usize;
    let mut buf = vec![0u8; w * h * 4];

    if history.is_empty() {
        return buf;
    }

    // Right-align: take the last `width` samples (or fewer)
    let num_cols = history.len().min(w);
    let start = history.len() - num_cols;
    let x_offset = w - num_cols;

    for (i, &value) in history[start..].iter().enumerate() {
        let x = x_offset + i;
        let frac = (value / 100.0).clamp(0.0, 1.0);
        let filled_pixels = (frac * h as f32).round() as usize;

        // Color: green (low) → yellow (mid) → red (high)
        let (r, g, b) = usage_color(frac);

        for row in 0..filled_pixels {
            let y = h - 1 - row; // fill from bottom up
            let offset = (y * w + x) * 4;
            buf[offset] = 255; // A
            buf[offset + 1] = r; // R
            buf[offset + 2] = g; // G
            buf[offset + 3] = b; // B
        }
    }

    buf
}

/// Returns (R, G, B) for a usage fraction 0.0–1.0
fn usage_color(frac: f32) -> (u8, u8, u8) {
    if frac < 0.5 {
        // Green → Yellow
        let t = frac / 0.5;
        let r = (t * 255.0) as u8;
        let g = 255;
        let b = 0;
        (r, g, b)
    } else {
        // Yellow → Red
        let t = (frac - 0.5) / 0.5;
        let r = 255;
        let g = ((1.0 - t) * 255.0) as u8;
        let b = 0;
        (r, g, b)
    }
}
