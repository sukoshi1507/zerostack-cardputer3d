// SPDX-License-Identifier: MIT
//! Colours (0xRRGGBB) and small helpers.

/// A colour as 0xRRGGBB.
pub type Rgb = u32;

/// `a` to `b`, `t` from 0 to 1.
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        (((x + (y - x) * t) as u32).min(255)) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// `c` scaled by `k`.
pub fn shade(c: Rgb, k: f32) -> Rgb {
    let ch = |s: u32| ((((c >> s) & 0xFF) as f32 * k) as u32).min(255) << s;
    ch(16) | ch(8) | ch(0)
}

/// Hue, saturation and value, all from 0 to 1 (the hue wraps).
pub fn hsv(h: f32, s: f32, v: f32) -> Rgb {
    let h = h.rem_euclid(1.0) * 6.0;
    let (i, f) = (h.floor() as i32, h.fract());
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match i % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    (((r * 255.0) as u32) << 16) | (((g * 255.0) as u32) << 8) | (b * 255.0) as u32
}

/// 0 below `a`, 1 above `b`, a smooth ramp between.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
