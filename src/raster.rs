// SPDX-License-Identifier: MIT
//! Where the pictures go, and the two primitives: a line and a flat triangle.

use crate::color::Rgb;

/// Anything that can be painted pixel by pixel. Drawing outside it must be ignored, not an error.
pub trait Surface {
    fn width(&self) -> i32;
    fn height(&self) -> i32;
    fn set(&mut self, x: i32, y: i32, c: Rgb);
    fn get(&self, x: i32, y: i32) -> Option<Rgb>;
    /// A filled rectangle, clipped. The default goes pixel by pixel: override it when the surface can do better.
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y.max(0)..(y + h).min(self.height()) {
            for xx in x.max(0)..(x + w).min(self.width()) {
                self.set(xx, yy, c);
            }
        }
    }
}

/// A plain pixel buffer, for examples, tests and previews.
#[derive(Clone, Debug)]
pub struct Pixels {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgb>,
}

impl Pixels {
    pub fn new(w: i32, h: i32, bg: Rgb) -> Self {
        Pixels { w, h, px: vec![bg; (w * h) as usize] }
    }
    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| self.px[(y * self.w + x) as usize])
    }
    /// A binary PPM (P6) of the buffer.
    pub fn to_ppm(&self) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.w, self.h).into_bytes();
        for p in &self.px {
            out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
        out
    }
}

impl Surface for Pixels {
    fn width(&self) -> i32 {
        self.w
    }
    fn height(&self) -> i32 {
        self.h
    }
    fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }
    fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        Pixels::get(self, x, y)
    }
}

/// A line from one point to another (Bresenham).
pub fn line<S: Surface>(c: &mut S, (x0, y0): (i32, i32), (x1, y1): (i32, i32), col: Rgb) {
    let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
    let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
    let (mut x, mut y, mut err) = (x0, y0, dx + dy);
    for _ in 0..(dx.max(-dy) + 2) {
        c.set(x, y, col);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// A flat triangle, whichever way it winds.
pub fn fill_tri<S: Surface>(c: &mut S, p: [(i32, i32); 3], col: Rgb) {
    let (min_x, max_x) = (p.iter().map(|q| q.0).min().unwrap().max(0), p.iter().map(|q| q.0).max().unwrap().min(c.width() - 1));
    let (min_y, max_y) = (p.iter().map(|q| q.1).min().unwrap().max(0), p.iter().map(|q| q.1).max().unwrap().min(c.height() - 1));
    let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[1].1 - p[0].1) * (p[2].0 - p[0].0);
    if area == 0 {
        return;
    }
    let edge = |a: (i32, i32), b: (i32, i32), x: i32, y: i32| (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let (w0, w1, w2) = (edge(p[1], p[2], x, y), edge(p[2], p[0], x, y), edge(p[0], p[1], x, y));
            let inside = if area > 0 { w0 >= 0 && w1 >= 0 && w2 >= 0 } else { w0 <= 0 && w1 <= 0 && w2 <= 0 };
            if inside {
                c.set(x, y, col);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_triangle_is_filled_and_clipped() {
        let mut c = Pixels::new(20, 20, 0);
        fill_tri(&mut c, [(2, 2), (12, 2), (2, 12)], 0xff0000);
        assert_eq!(c.get(4, 4), Some(0xff0000));
        assert_eq!(c.get(15, 15), Some(0));
        fill_tri(&mut c, [(-50, -50), (100, -50), (-50, 100)], 0x00ff00); // off screen: no panic
        fill_tri(&mut c, [(1, 1), (2, 2), (3, 3)], 0x0000ff); // flat: nothing
    }

    #[test]
    fn a_line_joins_its_ends_and_the_default_fill_rect_clips() {
        let mut l = Pixels::new(10, 10, 0);
        line(&mut l, (0, 0), (9, 9), 0xffffff);
        assert_eq!((l.get(0, 0), l.get(5, 5), l.get(9, 9)), (Some(0xffffff), Some(0xffffff), Some(0xffffff)));
        let mut f = Pixels::new(4, 4, 0);
        f.fill_rect(-2, -2, 4, 4, 7);
        assert_eq!((f.get(0, 0), f.get(1, 1), f.get(2, 2)), (Some(7), Some(7), Some(0)));
    }

    #[test]
    fn the_ppm_has_a_header_and_three_bytes_a_pixel() {
        let c = Pixels::new(3, 2, 0x102030);
        let p = c.to_ppm();
        assert!(p.starts_with(b"P6\n3 2\n255\n"));
        assert_eq!(p.len(), 11 + 3 * 2 * 3);
        assert_eq!(&p[11..14], &[0x10, 0x20, 0x30]);
    }
}
