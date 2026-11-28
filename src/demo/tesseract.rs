// SPDX-License-Identifier: MIT
//! A tesseract: a 4D hypercube turning in four dimensions, drawn as a wireframe (16 corners, 32 edges). Cheap: a few
//! hundred multiplications a frame. The idea is from the Karnage demo's tesseract scene; the code is written here.

use crate::color::{hsv, mix, Rgb};
use crate::raster::{line, Surface};
use std::f32::consts::TAU;

/// The 16 corners of the unit hypercube (each coordinate is -1 or 1).
fn corners() -> [[f32; 4]; 16] {
    let mut out = [[0.0; 4]; 16];
    for (i, v) in out.iter_mut().enumerate() {
        for (k, x) in v.iter_mut().enumerate() {
            *x = if i >> k & 1 == 0 { -1.0 } else { 1.0 };
        }
    }
    out
}

/// A rotation in the plane of axes `a` and `b`.
fn rot(v: &mut [f32; 4], a: usize, b: usize, ang: f32) {
    let (s, c) = ang.sin_cos();
    let (x, y) = (v[a], v[b]);
    v[a] = x * c - y * s;
    v[b] = x * s + y * c;
}

/// The corners at time `t`, turned in all six planes of 4D space at different speeds.
pub fn turned(t: f32) -> [[f32; 4]; 16] {
    let mut v = corners();
    for p in v.iter_mut() {
        rot(p, 0, 1, t * 0.50);
        rot(p, 2, 3, t * 0.70);
        rot(p, 0, 3, t * 0.30);
        rot(p, 1, 3, t * 0.40);
        rot(p, 1, 2, t * 0.20);
        rot(p, 0, 2, t * 0.15);
    }
    v
}

/// Projects a 4D point to the screen: from 4D to 3D by perspective along w, then from 3D to 2D. Also returns the
/// depth (0 far, 1 near) for shading.
pub fn project(p: [f32; 4], cx: i32, cy: i32, scale: f32) -> (i32, i32, f32) {
    let k4 = 1.0 / (3.6 - p[3]); // the viewer is 3.6 away along w; corners reach |w| = 2, so this never blows up
    let (x, y, z) = (p[0] * k4 * 1.5, p[1] * k4 * 1.5, p[2] * k4 * 1.5);
    let k3 = 1.0 / (5.2 - z);
    ((cx as f32 + x * k3 * scale * 4.0) as i32, (cy as f32 - y * k3 * scale * 4.0) as i32, ((z / 1.9) * 0.5 + 0.5).clamp(0.0, 1.0) * 0.7 + ((p[3] / 2.0) * 0.5 + 0.5).clamp(0.0, 1.0) * 0.3)
}

/// Draws the tesseract centred on (`cx`, `cy`); `scale` is roughly its size in pixels, `hue` its colour.
pub fn tesseract<S: Surface>(c: &mut S, t: f32, cx: i32, cy: i32, scale: f32, hue: f32) {
    let pts: Vec<(i32, i32, f32)> = turned(t).iter().map(|p| project(*p, cx, cy, scale)).collect();
    for i in 0..16usize {
        for j in (i + 1)..16usize {
            if (i ^ j).count_ones() != 1 {
                continue; // an edge joins corners that differ in exactly one coordinate
            }
            let (a, b) = (pts[i], pts[j]);
            let depth = (a.2 + b.2) / 2.0;
            let col: Rgb = mix(0x2a3a64, hsv(hue + depth * 0.25, 0.55, 1.0), 0.45 + 0.55 * depth);
            line(c, (a.0, a.1), (b.0, b.1), col);
            line(c, (a.0 + 1, a.1), (b.0 + 1, b.1), mix(col, 0x000000, 0.55)); // a soft second pass
        }
    }
    for (x, y, d) in pts {
        let col = mix(0x4a5a88, 0xffffff, d);
        c.fill_rect(x - 1, y - 1, 3, 3, col);
    }
    let _ = TAU;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::Pixels;

    #[test]
    fn sixteen_corners_and_thirty_two_edges() {
        let edges = (0..16usize).flat_map(|i| (i + 1..16).map(move |j| (i, j))).filter(|(i, j)| (i ^ j).count_ones() == 1).count();
        assert_eq!(edges, 32);
        assert_eq!(corners().iter().filter(|v| v.iter().all(|x| x.abs() == 1.0)).count(), 16);
    }

    #[test]
    fn turning_keeps_the_shape() {
        // A rotation does not change distances: every corner stays at distance 2 from the centre.
        for t in [0.0f32, 1.3, 7.9] {
            for v in turned(t) {
                let r = v.iter().map(|x| x * x).sum::<f32>().sqrt();
                assert!((r - 2.0).abs() < 1e-3, "{r}");
            }
        }
    }

    #[test]
    fn it_draws_something_that_moves_and_stays_on_the_screen() {
        let (mut a, mut b) = (Pixels::new(160, 120, 0), Pixels::new(160, 120, 0));
        tesseract(&mut a, 1.0, 80, 60, 40.0, 0.5);
        tesseract(&mut b, 2.2, 80, 60, 40.0, 0.5);
        let lit = |p: &Pixels| p.px.iter().filter(|c| **c != 0).count();
        assert!(lit(&a) > 150 && lit(&b) > 150);
        assert_ne!(a.px, b.px);
        let mut off = Pixels::new(20, 20, 0);
        tesseract(&mut off, 1.0, -500, -500, 300.0, 0.0); // far off screen: no panic
    }
}
