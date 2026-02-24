use std::io::BufWriter;
use std::path::Path;

/// Width of the temperature section in pixels
const TEMP_SECTION_WIDTH: usize = 24;

/// Render combined tray icon: memory bar | temp text | CPU sparkline.
/// Total width = section_width * 2 + TEMP_SECTION_WIDTH.
pub fn render_tray_icon(
    cpu_history: &[f32],
    mem_fraction: f32,
    package_temp: Option<f32>,
    section_width: u32,
    height: u32,
    path: &Path,
) -> bool {
    let sw = section_width as usize;
    let temp_w = TEMP_SECTION_WIDTH;
    let total_w = sw + temp_w + sw;
    let h = height as usize;
    let gap = 2;

    let mut buf = vec![0u8; total_w * h * 4];

    // --- Left: memory horizontal bar (htop-style) ---
    let mem_frac = mem_fraction.clamp(0.0, 1.0);
    let bar_end = sw.saturating_sub(gap);
    let filled_cols = (mem_frac * bar_end as f32).round() as usize;
    let (mr, mg, mb) = mem_color(mem_frac);

    for y in 0..h {
        for x in 0..bar_end {
            let offset = (y * total_w + x) * 4;
            if y == 0 || y == h - 1 || x == 0 || x == bar_end - 1 {
                buf[offset] = 80;
                buf[offset + 1] = 80;
                buf[offset + 2] = 80;
                buf[offset + 3] = 255;
            } else if x <= filled_cols {
                buf[offset] = mr;
                buf[offset + 1] = mg;
                buf[offset + 2] = mb;
                buf[offset + 3] = 255;
            } else {
                buf[offset] = 30;
                buf[offset + 1] = 30;
                buf[offset + 2] = 35;
                buf[offset + 3] = 255;
            }
        }
    }

    // --- Middle: temperature text ---
    if let Some(temp) = package_temp {
        let temp_i = temp.round() as i32;
        let text = format!("{}°", temp_i);
        let (tr, tg, tb) = temp_color(temp);
        let text_x = sw + 2;
        // Center vertically: 5px font height centered in `h` pixels
        let text_y = (h.saturating_sub(7)) / 2 + 1;
        draw_text(&mut buf, total_w, text_x, text_y, &text, tr, tg, tb);
    }

    // --- Right: CPU sparkline ---
    let spark_start = sw + temp_w;
    if !cpu_history.is_empty() {
        let num_cols = cpu_history.len().min(sw);
        let start = cpu_history.len() - num_cols;
        let x_offset = sw - num_cols;

        for (i, &value) in cpu_history[start..].iter().enumerate() {
            let x = spark_start + x_offset + i;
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

// --- Pixel font (4x7 glyphs for 0-9 and °) ---

fn glyph(ch: char) -> &'static [u8] {
    match ch {
        '0' => &[
            0,1,1,0,
            1,0,0,1,
            1,0,0,1,
            1,0,0,1,
            1,0,0,1,
            1,0,0,1,
            0,1,1,0,
        ],
        '1' => &[
            0,0,1,0,
            0,1,1,0,
            0,0,1,0,
            0,0,1,0,
            0,0,1,0,
            0,0,1,0,
            0,1,1,1,
        ],
        '2' => &[
            0,1,1,0,
            1,0,0,1,
            0,0,0,1,
            0,0,1,0,
            0,1,0,0,
            1,0,0,0,
            1,1,1,1,
        ],
        '3' => &[
            0,1,1,0,
            1,0,0,1,
            0,0,0,1,
            0,0,1,0,
            0,0,0,1,
            1,0,0,1,
            0,1,1,0,
        ],
        '4' => &[
            0,0,1,0,
            0,1,1,0,
            1,0,1,0,
            1,0,1,0,
            1,1,1,1,
            0,0,1,0,
            0,0,1,0,
        ],
        '5' => &[
            1,1,1,1,
            1,0,0,0,
            1,1,1,0,
            0,0,0,1,
            0,0,0,1,
            1,0,0,1,
            0,1,1,0,
        ],
        '6' => &[
            0,1,1,0,
            1,0,0,0,
            1,0,0,0,
            1,1,1,0,
            1,0,0,1,
            1,0,0,1,
            0,1,1,0,
        ],
        '7' => &[
            1,1,1,1,
            0,0,0,1,
            0,0,1,0,
            0,0,1,0,
            0,1,0,0,
            0,1,0,0,
            0,1,0,0,
        ],
        '8' => &[
            0,1,1,0,
            1,0,0,1,
            1,0,0,1,
            0,1,1,0,
            1,0,0,1,
            1,0,0,1,
            0,1,1,0,
        ],
        '9' => &[
            0,1,1,0,
            1,0,0,1,
            1,0,0,1,
            0,1,1,1,
            0,0,0,1,
            0,0,0,1,
            0,1,1,0,
        ],
        '\u{00B0}' => &[ // degree symbol °
            0,1,0,0,
            1,0,1,0,
            0,1,0,0,
            0,0,0,0,
            0,0,0,0,
            0,0,0,0,
            0,0,0,0,
        ],
        _ => &[
            0,0,0,0,
            0,0,0,0,
            0,0,0,0,
            0,0,0,0,
            0,0,0,0,
            0,0,0,0,
            0,0,0,0,
        ],
    }
}

fn draw_text(buf: &mut [u8], stride: usize, x0: usize, y0: usize, text: &str, r: u8, g: u8, b: u8) {
    let mut cx = x0;
    for ch in text.chars() {
        let gly = glyph(ch);
        for row in 0..7 {
            for col in 0..4 {
                if gly[row * 4 + col] == 1 {
                    let px = cx + col;
                    let py = y0 + row;
                    let offset = (py * stride + px) * 4;
                    if offset + 3 < buf.len() {
                        buf[offset] = r;
                        buf[offset + 1] = g;
                        buf[offset + 2] = b;
                        buf[offset + 3] = 255;
                    }
                }
            }
        }
        cx += 5; // 4px glyph + 1px spacing
    }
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

fn cpu_color(frac: f32) -> (u8, u8, u8) {
    if frac < 0.5 {
        let t = frac / 0.5;
        ((t * 255.0) as u8, 255, 0)
    } else {
        let t = (frac - 0.5) / 0.5;
        (255, ((1.0 - t) * 255.0) as u8, 0)
    }
}

fn mem_color(frac: f32) -> (u8, u8, u8) {
    if frac < 0.5 {
        (50, 200, 80)
    } else if frac < 0.8 {
        (220, 200, 30)
    } else {
        (220, 50, 40)
    }
}

/// Temperature color: blue (<40) → green (<60) → yellow (<80) → red (>=80)
fn temp_color(temp: f32) -> (u8, u8, u8) {
    if temp < 40.0 {
        (100, 180, 255)
    } else if temp < 60.0 {
        (50, 200, 80)
    } else if temp < 80.0 {
        (220, 200, 30)
    } else {
        (220, 50, 40)
    }
}
