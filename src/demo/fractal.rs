// SPDX-License-Identifier: MIT
//! A Menger sponge ray-marched on the CPU at a low resolution (after the idea of lnqs/intrusion).
//!

//! Each ray is coloured by how many steps it needed (no lighting, no normals: the step count is what makes the edges
//! glow), seen from a camera that follows key points. Code written for ZeroStack; only the idea comes from that 4k
//! intro (a ray-marched fractal flown through on a key-framed path, coloured by the distance-estimation count). A
//! mandelbox was tried first and dropped: its estimate is too rough at the few iterations a small CPU allows.

use crate::color::{hsv, mix, smooth};
use crate::math::{v3, V3};
use crate::raster::Surface;

/// Signed distance to a Menger sponge filling the cube [-1, 1]^3, three levels deep.
pub fn sponge(p: V3) -> f32 {
    let q = v3(p.x.abs() - 1.0, p.y.abs() - 1.0, p.z.abs() - 1.0);
    let outside = v3(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0));
    let mut d = outside.dot(outside).sqrt() + q.x.max(q.y.max(q.z)).min(0.0);
    let mut s = 1.0f32;
    for _ in 0..3 {
        let a = v3((p.x * s).rem_euclid(2.0) - 1.0, (p.y * s).rem_euclid(2.0) - 1.0, (p.z * s).rem_euclid(2.0) - 1.0);
        s *= 3.0;
        let r = v3((1.0 - 3.0 * a.x.abs()).abs(), (1.0 - 3.0 * a.y.abs()).abs(), (1.0 - 3.0 * a.z.abs()).abs());
        let cross = (r.x.max(r.y)).min(r.y.max(r.z)).min(r.z.max(r.x));
        d = d.max((cross - 1.0) / s);
    }
    d
}

/// Camera key points: (time in seconds, orbit radius, height). Between them the values glide smoothly, and the
/// camera keeps looking at the middle of the fractal.
pub const KEYS: [(f32, f32, f32); 5] = [(0.0, 3.6, 0.9), (6.4, 2.6, 0.5), (12.8, 2.1, 0.2), (19.2, 3.0, 0.7), (25.6, 3.6, 0.9)];

pub fn keypoint(t: f32) -> (f32, f32) {
    let t = t.rem_euclid(25.6);
    let i = KEYS.iter().rposition(|k| k.0 <= t).unwrap_or(0).min(KEYS.len() - 2);
    let (a, b) = (KEYS[i], KEYS[i + 1]);
    let u = smooth(a.0, b.0, t);
    (a.1 + (b.1 - a.1) * u, a.2 + (b.2 - a.2) * u)
}

/// Fills the screen with the fractal, `cell` pixels per ray, tinted by `hue`, darkened to `dim` so text stays legible.
pub fn fractal<S: Surface>(c: &mut S, t: f32, hue: f32, kick: f32, cell: i32, dim: f32) {
    const STEPS: u32 = 26;
    let (radius, height) = keypoint(t);
    let a = t * 0.35;
    let pos = v3(a.cos() * radius, height, a.sin() * radius);
    let fwd = v3(0.0, 0.0, 0.0).sub(pos).norm();
    let right = v3(0.0, 1.0, 0.0).cross(fwd).norm();
    let up = fwd.cross(right);
    for gy in 0..(c.height() + cell - 1) / cell {
        for gx in 0..(c.width() + cell - 1) / cell {
            let u = ((gx * cell + cell / 2) as f32 - 160.0) / 190.0;
            let w = -((gy * cell + cell / 2) as f32 - 85.0) / 190.0;
            let rd = fwd.add(right.scale(u)).add(up.scale(w)).norm();
            let (mut d_total, mut near, mut steps, mut hit) = (0.0f32, 1e9f32, 0u32, false);
            while steps < STEPS {
                let d = sponge(pos.add(rd.scale(d_total)));
                near = near.min(d / d_total.max(0.4));
                if d < 0.0025 * d_total.max(1.0) {
                    hit = true;
                    break;
                }
                d_total += d;
                steps += 1;
                if d_total > 9.0 {
                    break;
                }
            }
            let col = if hit {
                // Few steps: a face seen head-on; many: a grazing edge, which glows.
                let n = steps as f32 / STEPS as f32;
                let glow = 0.25 + 0.75 * n.powf(0.6);
                hsv(hue + 0.22 * n, 0.55 + 0.35 * n, glow * (1.0 - d_total / 12.0).clamp(0.25, 1.0))
            } else {
                hsv(hue + 0.1, 0.8, (-near * 30.0).exp() * 0.30)
            };
            let col = mix(0x05060c, col, dim * (1.0 + kick * 0.25));
            c.fill_rect(gx * cell, gy * cell, cell, cell, col);
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::Pixels;

    #[test]
    fn the_sponge_distance_is_sane_and_the_camera_path_is_smooth() {
        assert!(sponge(v3(0.0, 0.0, 0.0)) > 0.0, "the middle of the sponge is a hole");
        let d = sponge(v3(3.0, 0.0, 0.0));
        assert!(d > 1.9 && d < 2.1, "about 2 away from a face at x=1, got {d}");
        for (x, y, z) in [(0.3, 0.2, 0.9), (-1.2, 0.4, 0.1), (2.0, 2.0, 2.0)] {
            assert!(sponge(v3(x, y, z)).is_finite());
        }
        let mut last = keypoint(0.0);
        for i in 1..=512 {
            let k = keypoint(i as f32 * 0.05);
            assert!((k.0 - last.0).abs() < 0.2 && (k.1 - last.1).abs() < 0.2, "the camera jumps at t={}", i as f32 * 0.05);
            last = k;
        }
        assert_eq!(keypoint(0.0), keypoint(25.6), "the path loops");
        assert!(KEYS.iter().all(|k| k.1 > 2.0), "the camera never goes inside the cube");
    }

    #[test]
    fn the_fractal_shows_a_shape_and_empty_space() {
        let mut c = Pixels::new(320, 170, 0);
        fractal(&mut c, 3.0, 0.6, 0.0, 5, 1.0);
        let lum = |p: u32| ((p >> 16) & 0xFF) + ((p >> 8) & 0xFF) + (p & 0xFF);
        let bright = c.px.iter().filter(|p| lum(**p) > 200).count();
        let dark = c.px.iter().filter(|p| lum(**p) < 60).count();
        assert!(bright > 1500, "the fractal is visible ({bright} bright pixels)");
        assert!(dark > 1500, "and there is dark space around it ({dark})");
    }
}
