//! The Mirror Key mark: two arrows facing each other on an ink tile.
//! Drawn in code so the app has no external icon dependency.

const INK: [u8; 3] = [0x21, 0x1E, 0x1A];
const ORANGE: [u8; 3] = [0xEC, 0x5A, 0x2A];
const PAPER: [u8; 3] = [0xF4, 0xEF, 0xE4];

fn inside_rounded(x: f32, y: f32, left: f32, top: f32, right: f32, bottom: f32, r: f32) -> bool {
    if x < left || x > right || y < top || y > bottom {
        return false;
    }
    let cx = x.clamp(left + r, right - r);
    let cy = y.clamp(top + r, bottom - r);
    let dx = x - cx;
    let dy = y - cy;
    dx * dx + dy * dy <= r * r
}

fn inside_triangle(x: f32, y: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let d1 = (x - b.0) * (a.1 - b.1) - (a.0 - b.0) * (y - b.1);
    let d2 = (x - c.0) * (b.1 - c.1) - (b.0 - c.0) * (y - c.1);
    let d3 = (x - a.0) * (c.1 - a.1) - (c.0 - a.0) * (y - a.1);
    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(has_neg && has_pos)
}

fn sample(nx: f32, ny: f32) -> [f32; 4] {
    // Rounded ink tile.
    if !inside_rounded(nx, ny, 0.03, 0.03, 0.97, 0.97, 0.21) {
        return [0.0, 0.0, 0.0, 0.0];
    }
    let mut rgb = INK;

    // Thin paper rule through the middle.
    if (nx - 0.5).abs() < 0.012 && ny > 0.22 && ny < 0.78 {
        rgb = PAPER;
    }

    // Left arrow points right, in orange.
    if inside_triangle(nx, ny, (0.17, 0.28), (0.17, 0.72), (0.435, 0.5)) {
        rgb = ORANGE;
    }
    // Right arrow points left, in paper.
    if inside_triangle(nx, ny, (0.83, 0.28), (0.83, 0.72), (0.565, 0.5)) {
        rgb = PAPER;
    }

    [rgb[0] as f32, rgb[1] as f32, rgb[2] as f32, 255.0]
}

/// Straight-alpha RGBA pixels for a square icon of `size` pixels.
pub fn rgba(size: u32) -> Vec<u8> {
    let size = size.max(8) as usize;
    let sub = 4usize;
    let mut out = Vec::with_capacity(size * size * 4);
    for py in 0..size {
        for px in 0..size {
            let mut sum = [0f32; 4];
            for sy in 0..sub {
                for sx in 0..sub {
                    let nx = (px as f32 + (sx as f32 + 0.5) / sub as f32) / size as f32;
                    let ny = (py as f32 + (sy as f32 + 0.5) / sub as f32) / size as f32;
                    let c = sample(nx, ny);
                    // Premultiply for correct edge blending.
                    let a = c[3] / 255.0;
                    sum[0] += c[0] * a;
                    sum[1] += c[1] * a;
                    sum[2] += c[2] * a;
                    sum[3] += c[3];
                }
            }
            let n = (sub * sub) as f32;
            let alpha = sum[3] / n;
            if alpha <= 0.5 {
                out.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let a = alpha / 255.0;
                out.push((sum[0] / n / a).round().clamp(0.0, 255.0) as u8);
                out.push((sum[1] / n / a).round().clamp(0.0, 255.0) as u8);
                out.push((sum[2] / n / a).round().clamp(0.0, 255.0) as u8);
                out.push(alpha.round().clamp(0.0, 255.0) as u8);
            }
        }
    }
    out
}
