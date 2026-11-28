// SPDX-License-Identifier: MIT
//! A twist scroller: a strip of text that scrolls along while it twists around its own axis, like a ribbon. The text
//! is drawn once by the caller into a strip (any `Surface`; colour 0 is transparent) and this turns it into the
//! ribbon, column by column. The idea is from the Karnage demo's twist scroller; the code is written here.

use crate::color::{mix, shade, Rgb};
use crate::raster::Surface;

/// Draws `strip` as a twisting ribbon in the band starting at (`x`, `y`), `w` columns wide and as tall as the strip.
///
/// * `scroll` is how many pixels the text has moved (use `t * speed`); it wraps around the strip.
/// * `twist` is the angle added per column in radians (about 0.05 to 0.15 looks right), `spin` how fast the whole
///   ribbon turns, in radians a second, at time `t`.
pub fn twist_scroller<S: Surface, T: Surface>(dst: &mut S, strip: &T, x: i32, y: i32, w: i32, scroll: f32, t: f32, twist: f32, spin: f32) {
    let (sw, sh) = (strip.width(), strip.height());
    if sw <= 0 || sh <= 0 {
        return;
    }
    let mid = y as f32 + sh as f32 / 2.0;
    for dx in 0..w {
        let sx = ((scroll as i32) + dx).rem_euclid(sw);
        let angle = dx as f32 * twist + t * spin;
        let facing = angle.cos();
        let scale = facing.abs().max(0.06); // edge-on: a thin line, never nothing
        let light = 0.35 + 0.65 * scale;
        let half = sh as f32 * scale / 2.0;
        let (top, bottom) = ((mid - half) as i32, (mid + half) as i32);
        for py in top..=bottom {
            let sy = ((py as f32 - mid) / scale + sh as f32 / 2.0) as i32;
            if sy < 0 || sy >= sh {
                continue;
            }
            let Some(p) = strip.get(sx, sy).filter(|p| *p != 0) else { continue };
            let col: Rgb = if facing >= 0.0 { shade(p, light) } else { mix(shade(p, light), 0x3050a0, 0.35) }; // the back is bluer
            dst.set(x + dx, py, col);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::Pixels;

    fn strip() -> Pixels {
        let mut s = Pixels::new(64, 12, 0);
        s.fill_rect(0, 0, 64, 12, 0); // transparent
        for i in 0..8 {
            s.fill_rect(i * 8, 2, 4, 8, 0xffffff); // bars
        }
        s
    }

    fn lit(p: &Pixels) -> usize {
        p.px.iter().filter(|c| **c != 0).count()
    }

    #[test]
    fn it_draws_the_ribbon_inside_its_band_only() {
        let mut d = Pixels::new(100, 40, 0);
        twist_scroller(&mut d, &strip(), 10, 14, 80, 0.0, 0.5, 0.1, 1.0);
        assert!(lit(&d) > 150);
        for y in 0..40 {
            for x in 0..100 {
                if d.get(x, y) != Some(0) {
                    assert!((10..90).contains(&x), "x {x} is outside the band");
                    assert!((14..=26).contains(&y), "y {y} is outside the strip's height");
                }
            }
        }
    }

    #[test]
    fn it_scrolls_wraps_and_twists() {
        let (mut a, mut b, mut c) = (Pixels::new(100, 40, 0), Pixels::new(100, 40, 0), Pixels::new(100, 40, 0));
        twist_scroller(&mut a, &strip(), 10, 14, 80, 0.0, 1.0, 0.1, 1.0);
        twist_scroller(&mut b, &strip(), 10, 14, 80, 3.0, 1.0, 0.1, 1.0);
        twist_scroller(&mut c, &strip(), 10, 14, 80, 64.0, 1.0, 0.1, 1.0); // a whole strip later
        assert_ne!(a.px, b.px, "scrolling moves the text");
        assert_eq!(a.px, c.px, "and it wraps around the strip");
        let (mut flat, mut twisted) = (Pixels::new(100, 40, 0), Pixels::new(100, 40, 0));
        twist_scroller(&mut flat, &strip(), 10, 14, 80, 0.0, 0.0, 0.0, 0.0);
        twist_scroller(&mut twisted, &strip(), 10, 14, 80, 0.0, 0.0, 0.2, 0.0);
        assert!(lit(&twisted) < lit(&flat), "a twisted ribbon is thinner than a flat one");
    }

    #[test]
    fn an_empty_strip_draws_nothing() {
        let mut d = Pixels::new(50, 20, 0);
        twist_scroller(&mut d, &Pixels::new(0, 0, 0), 0, 0, 50, 0.0, 0.0, 0.1, 1.0);
        assert_eq!(lit(&d), 0);
    }
}
