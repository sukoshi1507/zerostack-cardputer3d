// SPDX-License-Identifier: MIT
//! Rings: a flight down a corridor of glowing rings with a turning gate in each, ray-marched on the CPU at a low
//! resolution and coloured by how many steps each ray needed, like the fractal. The idea is from the Karnage demo's
//! ring scene; the code is written here.

use crate::color::{hsv, mix};
use crate::math::{v3, V3};
use crate::raster::Surface;

const SPACING: f32 = 2.4;

/// Distance to the nearest ring or gate: the corridor repeats every `SPACING` along z, and each gate turns.
pub fn rings_sdf(p: V3, t: f32) -> f32 {
    let k = (p.z / SPACING).floor();
    let z = p.z - (k + 0.5) * SPACING;
    let r = (p.x * p.x + p.y * p.y).sqrt();
    // The ring: a torus about the z axis.
    let ring = ((r - 1.25).powi(2) + z * z).sqrt() - 0.10;
    // The gate: a bar through the middle that turns from one ring to the next and over time.
    let (s, c) = (k * 0.55 + t * 0.6).sin_cos();
    let (gx, gy) = (p.x * c - p.y * s, p.x * s + p.y * c);
    let dx = gx.abs() - 1.15;
    let dy = gy.abs() - 0.07;
    let dz = z.abs() - 0.07;
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2) + dz.max(0.0).powi(2)).sqrt();
    let bar = outside + dx.max(dy.max(dz)).min(0.0);
    ring.min(bar)
}

/// Fills the surface with the corridor at time `t`: `cell` pixels a ray, tinted by `hue`; `kick` (0 to 1) brightens it.
pub fn rings<S: Surface>(c: &mut S, t: f32, hue: f32, kick: f32, cell: i32) {
    const STEPS: u32 = 22;
    let cell = cell.max(1);
    let (w, h) = (c.width(), c.height());
    let origin = v3((t * 0.45).sin() * 0.30, (t * 0.33).cos() * 0.22, t * 2.4);
    for gy in 0..(h + cell - 1) / cell {
        for gx in 0..(w + cell - 1) / cell {
            let u = ((gx * cell + cell / 2) as f32 - w as f32 / 2.0) / (h as f32 * 0.9);
            let v = -((gy * cell + cell / 2) as f32 - h as f32 / 2.0) / (h as f32 * 0.9);
            let n = (u * u + v * v + 1.0).sqrt();
            let dir = v3(u / n, v / n, 1.0 / n);
            let (mut dist, mut steps, mut hit) = (0.0f32, 0u32, false);
            while steps < STEPS {
                let d = rings_sdf(v3(origin.x + dir.x * dist, origin.y + dir.y * dist, origin.z + dir.z * dist), t);
                if d < 0.004 * dist.max(1.0) {
                    hit = true;
                    break;
                }
                dist += d;
                steps += 1;
                if dist > 18.0 {
                    break;
                }
            }
            let col = if hit {
                let ring = ((origin.z + dir.z * dist) / SPACING).floor();
                let glow = 0.30 + 0.70 * (steps as f32 / STEPS as f32).powf(0.5);
                hsv(hue + ring * 0.035, 0.6, glow * (1.0 - dist / 22.0).clamp(0.15, 1.0))
            } else {
                0x05060c
            };
            c.fill_rect(gx * cell, gy * cell, cell, cell, mix(0x05060c, col, 0.85 + kick * 0.15));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::Pixels;

    #[test]
    fn a_ring_is_where_it_should_be() {
        // On the ring's circle (radius 1.25) in its plane the distance is the tube's -0.10 (inside it).
        let z = SPACING / 2.0;
        assert!(rings_sdf(v3(1.25, 0.0, z), 0.0) < 0.0 + 1e-3);
        assert!(rings_sdf(v3(0.0, 0.0, z + 1.2), 0.0) > 0.5, "empty space between two rings");
        assert!(rings_sdf(v3(0.0, 0.0, z), 0.0) < 0.1, "the gate crosses the middle");
        for t in [0.0f32, 3.1] {
            for z in [0.0f32, 0.9, 2.4, 7.7] {
                assert!(rings_sdf(v3(0.3, -0.2, z), t).is_finite());
            }
        }
    }

    #[test]
    fn the_corridor_shows_rings_and_empty_depth_and_flies_forward() {
        let (mut a, mut b) = (Pixels::new(320, 170, 0), Pixels::new(320, 170, 0));
        rings(&mut a, 1.0, 0.6, 0.0, 5);
        rings(&mut b, 1.5, 0.6, 0.0, 5);
        let lum = |p: u32| ((p >> 16) & 0xFF) + ((p >> 8) & 0xFF) + (p & 0xFF);
        let bright = a.px.iter().filter(|p| lum(**p) > 150).count();
        let dark = a.px.iter().filter(|p| lum(**p) < 40).count();
        assert!(bright > 800, "rings are visible ({bright})");
        assert!(dark > 1500, "and there is depth between them ({dark})");
        assert_ne!(a.px, b.px, "the camera moves");
    }
}
