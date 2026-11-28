// SPDX-License-Identifier: MIT
//! A tunnel: the classic texture tunnel, a checkerboard that rushes toward the viewer. The angle and distance of every
//! cell are worked out once, so a frame is only a lookup and a little arithmetic.

use crate::color::{hsv, mix};
use crate::raster::Surface;
use std::f32::consts::TAU;

/// The precomputed tables for a surface of a given size.
#[derive(Clone, Debug)]
pub struct Tunnel {
    w: i32,
    h: i32,
    cell: i32,
    /// For each cell: the angle as a fraction of a turn, the inverse of the distance from the centre, and the
    /// distance itself.
    table: Vec<(f32, f32, f32)>,
}

impl Tunnel {
    /// Tables for a `w` x `h` surface, drawn in squares of `cell` pixels (3 or 4 is fine for 320x170).
    pub fn new(w: i32, h: i32, cell: i32) -> Self {
        let cell = cell.max(1);
        let (cols, rows) = ((w + cell - 1) / cell, (h + cell - 1) / cell);
        let mut table = Vec::with_capacity((cols * rows) as usize);
        for gy in 0..rows {
            for gx in 0..cols {
                let dx = (gx * cell + cell / 2 - w / 2) as f32;
                let dy = (gy * cell + cell / 2 - h / 2) as f32;
                let r = (dx * dx + dy * dy).sqrt().max(1.0);
                table.push((dy.atan2(dx) / TAU + 0.5, 1.0 / r, r));
            }
        }
        Tunnel { w, h, cell, table }
    }

    /// Draws the tunnel at time `t`, tinted by `hue`; it spins slowly and rushes at the viewer.
    pub fn draw<S: Surface>(&self, c: &mut S, t: f32, hue: f32) {
        let cols = (self.w + self.cell - 1) / self.cell;
        let far = (self.w.max(self.h) as f32) * 0.5;
        for (i, (u, inv_r, r)) in self.table.iter().enumerate() {
            let (gx, gy) = (i as i32 % cols, i as i32 / cols);
            let ring = 70.0 * inv_r + t * 3.0; // distance down the tunnel
            let side = u * 12.0 + t * 0.4; // angle around it, slowly turning
            let check = (ring.floor() as i32 + side.floor() as i32) & 1;
            let light = (r / far).clamp(0.0, 1.0).powf(0.7); // dark in the distance (the centre)
            let band = ((ring * 0.25).floor() as i32 & 3) as f32 * 0.04;
            let col = if check == 0 { hsv(hue + band, 0.7, 0.85) } else { hsv(hue + 0.5 + band, 0.5, 0.35) };
            c.fill_rect(gx * self.cell, gy * self.cell, self.cell, self.cell, mix(0x05060c, col, light));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::Pixels;

    #[test]
    fn it_covers_the_surface_and_rushes_forward() {
        let tun = Tunnel::new(160, 90, 3);
        let (mut a, mut b) = (Pixels::new(160, 90, 0), Pixels::new(160, 90, 0));
        tun.draw(&mut a, 1.0, 0.6);
        tun.draw(&mut b, 1.2, 0.6);
        assert!(a.px.iter().all(|p| *p != 0), "every pixel is painted");
        assert_ne!(a.px, b.px);
    }

    #[test]
    fn the_far_end_is_darker_than_the_walls_nearby() {
        let tun = Tunnel::new(160, 90, 2);
        let mut c = Pixels::new(160, 90, 0);
        tun.draw(&mut c, 0.5, 0.3);
        let lum = |p: u32| ((p >> 16) & 0xFF) + ((p >> 8) & 0xFF) + (p & 0xFF);
        let centre = lum(c.get(80, 45).unwrap());
        let edge: u32 = (0..90).map(|y| lum(c.get(2, y).unwrap())).sum::<u32>() / 90;
        assert!(centre < edge, "centre {centre} vs edge {edge}");
    }

    #[test]
    fn odd_sizes_and_a_cell_of_one_work() {
        let tun = Tunnel::new(37, 23, 1);
        let mut c = Pixels::new(37, 23, 0);
        tun.draw(&mut c, 0.0, 0.0);
        assert!(c.px.iter().all(|p| *p != 0));
    }
}
