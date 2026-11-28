// SPDX-License-Identifier: MIT
//! Demo effects that need no font: the backdrop, copper bars, a panel, and the layout of a wavy scroller.

use crate::color::{hsv, mix, Rgb};
use crate::raster::{line, Surface};


/// The classic backdrop of a demo: a vertical gradient tinted by `hue`, stars flying at the viewer and a perspective
/// grid floor that scrolls; `kick` (0 to 1, the beat) brightens the grid. Tuned for a 320x170 screen.
pub fn background<S: Surface>(c: &mut S, t: f32, hue: f32, kick: f32) {
    // Vertical gradient, deep blue to a tinted horizon.
    let (top, bottom) = (0x070914, mix(0x140a2a, hsv(hue, 0.7, 0.35), 0.6));
    for y in 0..c.height() {
        c.fill_rect(0, y, c.width(), 1, mix(top, bottom, y as f32 / c.height() as f32));
    }
    // Stars flying towards the viewer.
    for i in 0..56u32 {
        let h = i.wrapping_mul(2654435761);
        let (sx, sy) = (((h >> 3) & 1023) as f32 / 511.5 - 1.0, ((h >> 13) & 1023) as f32 / 511.5 - 1.0);
        let d = ((h >> 22) as f32 / 1024.0 + t * 0.18).fract();
        let (x, y) = (160.0 + sx * d * 230.0, 70.0 + sy * d * 120.0);
        let k = (d * 255.0) as u32;
        let col = (k << 16) | (k << 8) | k.max(120);
        c.set(x as i32, y as i32, col);
        if d > 0.7 {
            c.set(x as i32 + 1, y as i32, col);
        }
    }
    // The grid floor.
    let horizon = 104;
    let glow = mix(hsv(hue, 0.8, 0.55), 0xffffff, kick * 0.45);
    for k in 0..9 {
        let u = (k as f32 + (t * 0.9).fract()) / 9.0;
        let y = horizon + ((c.height() - horizon) as f32 * u * u) as i32;
        let r = mix(0x120a26, glow, 0.25 + u * 0.75);
        c.fill_rect(0, y, c.width(), 1, r);
    }
    for i in -8..=8 {
        let bx = 160 + i * 52;
        line(c, (160 + i * 6, horizon), (bx, c.height()), mix(0x120a26, glow, 0.55));
    }
}

/// Copper bars: three coloured bars bouncing in a band across the whole width.
pub fn copper<S: Surface>(c: &mut S, y: i32, h: i32, t: f32) {
    let w = c.width();
    copper_span(c, 0, w, y, h, t);
}

/// Copper bars in part of the width.
pub fn copper_span<S: Surface>(c: &mut S, x: i32, w: i32, y: i32, h: i32, t: f32) {
    const BARS: [Rgb; 3] = [0xff2a6d, 0xffa020, 0x3de8ff];
    for dy in 0..h {
        let mut col: Rgb = 0x10061a;
        for (k, b) in BARS.iter().enumerate() {
            let centre = h as f32 / 2.0 + (t * 2.3 + k as f32 * 2.1).sin() * (h as f32 / 2.0 - 2.0);
            let d = (dy as f32 + 0.5 - centre).abs();
            col = mix(col, *b, (1.0 - d / 3.5).max(0.0));
        }
        c.fill_rect(x, y + dy, w, 1, col);
    }
}

/// A translucent dark panel with a one-pixel border in `accent`.
pub fn panel<S: Surface>(c: &mut S, x: i32, y: i32, w: i32, h: i32, accent: Rgb) {
    for yy in y..y + h {
        for xx in x..x + w {
            if let Some(p) = c.get(xx, yy) {
                c.set(xx, yy, mix(p, 0x05060c, 0.72));
            }
        }
    }
    c.fill_rect(x, y, w, 1, accent);
    c.fill_rect(x, y + h - 1, w, 1, accent);
    c.fill_rect(x, y, 1, h, accent);
    c.fill_rect(x + w - 1, y, 1, h, accent);
}

/// One letter of a wavy text, placed.
#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    /// The letter, as a string (what a text renderer takes).
    pub ch: String,
    pub x: i32,
    /// Already shifted by the wave.
    pub y: i32,
    pub color: Rgb,
}

/// The layout of a text whose letters ride a sine wave and cycle through the rainbow. `advance` gives the width of a
/// letter in the caller's font; the layout returns each letter's place and the total width. Draw each glyph twice
/// (black one pixel down and right, then its colour) for the classic look.
pub fn wave_glyphs(text: &str, x: i32, y: i32, t: f32, amp: f32, hue0: f32, advance: impl Fn(&str) -> i32) -> (Vec<Glyph>, i32) {
    let mut cx = x;
    let mut out = Vec::with_capacity(text.chars().count());
    for (i, ch) in text.chars().enumerate() {
        let s = ch.to_string();
        let dy = (t * 4.0 + i as f32 * 0.55).sin() * amp;
        let color = hsv(hue0 + i as f32 * 0.045 + t * 0.15, 0.55, 1.0);
        let w = advance(&s);
        out.push(Glyph { ch: s, x: cx, y: y + dy as i32, color });
        cx += w + 1;
    }
    (out, cx - x)
}

// ---- transitions ------------------------------------------------------------------------------------------

/// Fades the whole picture toward `color`: 0 leaves it as it is, 1 is all `color`.
pub fn fade<S: Surface>(c: &mut S, amount: f32, color: Rgb) {
    let k = amount.clamp(0.0, 1.0);
    if k <= 0.0 {
        return;
    }
    for y in 0..c.height() {
        for x in 0..c.width() {
            if let Some(p) = c.get(x, y) {
                c.set(x, y, mix(p, color, k));
            }
        }
    }
}

/// Bars of `color` drop from the top, one after the other from left to right: 0 shows the picture, 1 covers it.
pub fn wipe<S: Surface>(c: &mut S, progress: f32, color: Rgb) {
    let (w, h) = (c.width(), c.height());
    let bar = 16;
    let bars = (w + bar - 1) / bar;
    let p = progress.clamp(0.0, 1.0);
    for b in 0..bars {
        // Bar b starts late by its place in the row; every bar is done when progress reaches 1.
        let local = ((p * 1.6 - b as f32 / bars as f32 * 0.6) / 1.0).clamp(0.0, 1.0);
        c.fill_rect(b * bar, 0, bar, (h as f32 * local) as i32, color);
    }
}

/// A circle closes on the centre: 0 shows the picture, 1 covers it with `color`.
pub fn iris<S: Surface>(c: &mut S, progress: f32, color: Rgb) {
    let (w, h) = (c.width(), c.height());
    let reach = ((w * w + h * h) as f32).sqrt() / 2.0;
    let radius = reach * (1.0 - progress.clamp(0.0, 1.0));
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            if dx * dx + dy * dy > radius * radius {
                c.set(x, y, color);
            }
        }
    }
}

/// `a` turns into `b`: 0 is all `a`, 1 is all `b`. All three surfaces have the same size.
pub fn crossfade<S: Surface, A: Surface, B: Surface>(dst: &mut S, a: &A, b: &B, k: f32) {
    let k = k.clamp(0.0, 1.0);
    for y in 0..dst.height() {
        for x in 0..dst.width() {
            let (pa, pb) = (a.get(x, y).unwrap_or(0), b.get(x, y).unwrap_or(0));
            dst.set(x, y, mix(pa, pb, k));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::Pixels;

    #[test]
    fn the_backdrop_covers_the_screen_and_moves() {
        let (mut a, mut b) = (Pixels::new(320, 170, 0), Pixels::new(320, 170, 0));
        background(&mut a, 1.0, 0.6, 0.0);
        background(&mut b, 1.4, 0.6, 0.0);
        assert!(a.px.iter().all(|p| *p != 0), "every pixel is painted");
        assert_ne!(a.px, b.px, "stars and grid move with time");
    }

    #[test]
    fn copper_bars_stay_in_their_band() {
        let mut c = Pixels::new(100, 50, 0x123456);
        copper_span(&mut c, 10, 40, 20, 12, 1.0);
        assert_eq!(c.get(5, 25), Some(0x123456), "left of the band");
        assert_eq!(c.get(60, 25), Some(0x123456), "right of the band");
        assert_eq!(c.get(30, 5), Some(0x123456), "above the band");
        assert_ne!(c.get(30, 25), Some(0x123456), "inside the band");
    }

    #[test]
    fn a_wavy_text_lays_out_one_glyph_per_letter_and_reports_its_width() {
        let (g, w) = wave_glyphs("ABC", 10, 50, 1.0, 4.0, 0.0, |_| 8);
        assert_eq!(g.len(), 3);
        assert_eq!((g[0].x, g[1].x, g[2].x), (10, 19, 28));
        assert_eq!(w, 27);
        assert!(g.iter().all(|p| (p.y - 50).abs() <= 4));
        assert_ne!(g[0].color, g[1].color, "the rainbow moves along the text");
    }

    #[test]
    fn a_panel_darkens_and_gets_a_border() {
        let mut c = Pixels::new(40, 30, 0xffffff);
        panel(&mut c, 5, 5, 20, 10, 0x3d9bff);
        assert_eq!(c.get(5, 5), Some(0x3d9bff));
        assert_eq!(c.get(24, 14), Some(0x3d9bff));
        assert!(c.get(12, 9).unwrap() < 0xffffff, "the inside is darkened");
        assert_eq!(c.get(30, 20), Some(0xffffff), "outside is untouched");
    }

    #[test]
    fn transitions_go_from_the_picture_to_the_colour() {
        let base = || Pixels::new(64, 40, 0x336699);
        let mut f = base();
        fade(&mut f, 0.0, 0xff0000);
        assert_eq!(f.px, base().px, "0 changes nothing");
        fade(&mut f, 1.0, 0xff0000);
        assert!(f.px.iter().all(|p| *p == 0xff0000), "1 is all the colour");

        let (mut w0, mut w1) = (base(), base());
        wipe(&mut w0, 0.0, 0x000000);
        wipe(&mut w1, 1.0, 0x000000);
        assert_eq!(w0.px, base().px);
        assert!(w1.px.iter().all(|p| *p == 0), "a finished wipe covers everything");
        let mut mid = base();
        wipe(&mut mid, 0.5, 0x000000);
        let covered = mid.px.iter().filter(|p| **p == 0).count();
        assert!(covered > 100 && covered < 64 * 40 - 100, "halfway covers part of it");

        let (mut i0, mut i1) = (base(), base());
        iris(&mut i0, 0.0, 0x000000);
        iris(&mut i1, 1.0, 0x000000);
        assert_eq!(i0.px, base().px, "an open iris shows everything");
        assert!(i1.px.iter().filter(|p| **p != 0).count() < 8, "a closed iris leaves at most the centre");
    }

    #[test]
    fn a_crossfade_blends_two_pictures() {
        let (a, b) = (Pixels::new(8, 8, 0x000000), Pixels::new(8, 8, 0xffffff));
        let mut d = Pixels::new(8, 8, 7);
        crossfade(&mut d, &a, &b, 0.0);
        assert!(d.px.iter().all(|p| *p == 0));
        crossfade(&mut d, &a, &b, 1.0);
        assert!(d.px.iter().all(|p| *p == 0xffffff));
        crossfade(&mut d, &a, &b, 0.5);
        assert_eq!(d.get(3, 3), Some(0x7f7f7f));
    }
}
