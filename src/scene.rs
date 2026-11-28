// SPDX-License-Identifier: MIT
//! A scene of flat-shaded boxes, painted far to near (no depth buffer: fast, and enough for a few dozen boxes).

use crate::color::{mix, shade, Rgb};
use crate::math::{v3, Camera, Xf, V3};
use crate::raster::{fill_tri, line, Surface};

struct Face {
    v: [V3; 4],
    c: Rgb,
    depth: f32,
}

/// Collects boxes in view space, then paints them far to near.
pub struct Scene {
    pub cam: Camera,
    faces: Vec<Face>,
    light: V3,
    /// Subtracted from the depth of the faces added next, so details stuck on a big face are painted after it.
    pub bias: f32,
}

const CORNERS: [[usize; 4]; 6] = [[0, 2, 6, 4], [1, 3, 7, 5], [0, 1, 5, 4], [2, 3, 7, 6], [0, 1, 3, 2], [4, 5, 7, 6]];

impl Scene {
    pub fn new(cam: Camera) -> Scene {
        Scene { cam, faces: Vec::with_capacity(96), light: v3(-0.5, 0.7, -0.6).norm(), bias: 0.0 }
    }

    /// A box of `size` centred on `center` (model space), moved by the model transform.
    pub fn cuboid(&mut self, center: V3, size: V3, col: Rgb, model: &Xf) {
        let h = size.scale(0.5);
        let mut corner = [V3::default(); 8];
        for (i, p) in corner.iter_mut().enumerate() {
            let local = v3(center.x + if i & 1 == 0 { -h.x } else { h.x }, center.y + if i & 2 == 0 { -h.y } else { h.y }, center.z + if i & 4 == 0 { -h.z } else { h.z });
            *p = self.cam.view(model.apply(local));
        }
        let centre = self.cam.view(model.apply(center));
        for idx in CORNERS {
            let v = [corner[idx[0]], corner[idx[1]], corner[idx[2]], corner[idx[3]]];
            let mid = v[0].add(v[1]).add(v[2]).add(v[3]).scale(0.25);
            let mut n = v[1].sub(v[0]).cross(v[3].sub(v[0])).norm();
            if n.dot(mid.sub(centre)) < 0.0 {
                n = n.scale(-1.0);
            }
            if n.dot(mid) >= 0.0 || v.iter().any(|p| p.z < 0.2) {
                continue; // facing away, or too close to the camera
            }
            let lit = 0.30 + 0.70 * n.dot(self.light).max(0.0);
            self.faces.push(Face { v, c: shade(col, lit), depth: mid.z - self.bias });
        }
    }

    pub fn paint<S: Surface>(&mut self, canvas: &mut S) {
        self.faces.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal));
        for f in &self.faces {
            let p: Vec<(i32, i32)> = f.v.iter().map(|v| self.cam.project(*v)).collect();
            fill_tri(canvas, [p[0], p[1], p[2]], f.c);
            fill_tri(canvas, [p[0], p[2], p[3]], f.c);
            let edge = mix(f.c, 0xffffff, 0.30);
            for i in 0..4 {
                line(canvas, p[i], p[(i + 1) % 4], edge);
            }
        }
        self.faces.clear();
    }

    /// Projects a model point to the screen, for labels placed next to the 3D parts.
    pub fn screen(&self, model: &Xf, local: V3) -> (i32, i32) {
        self.cam.project(self.cam.view(model.apply(local)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::Pixels;

    fn cam() -> Camera {
        Camera { yaw: 0.0, pitch: 0.0, pivot: V3::default(), dist: 6.0, focal: 150.0, cx: 100.0, cy: 80.0 }
    }

    #[test]
    fn a_box_is_drawn_with_hidden_faces_removed() {
        let mut s = Scene::new(cam());
        s.cuboid(V3::default(), v3(1.0, 1.0, 1.0), 0x808080, &Xf::at(V3::default()));
        assert_eq!(s.faces.len(), 1, "straight on, only the front face can be seen");
        s.faces.clear();
        s.cuboid(V3::default(), v3(1.0, 1.0, 1.0), 0x808080, &Xf { yaw: 0.6, pitch: 0.4, roll: 0.0, pos: V3::default() });
        assert_eq!(s.faces.len(), 3, "turned, three faces show");
    }

    #[test]
    fn a_decal_with_a_bias_is_painted_over_the_face_it_sits_on() {
        // A big wall seen at an angle, and a small red patch stuck on it but farther from the camera than the
        // wall's centre: without a bias the wall would be painted last and hide it.
        let model = Xf { yaw: -0.9, pitch: 0.0, roll: 0.0, pos: V3::default() };
        let render = |bias: f32| {
            let mut s = Scene::new(cam());
            s.cuboid(V3::default(), v3(0.2, 2.0, 4.0), 0x404040, &model);
            s.bias = bias;
            s.cuboid(v3(-0.11, 0.0, 1.7), v3(0.02, 0.4, 0.4), 0xff0000, &model);
            s.bias = 0.0;
            let mut px = Pixels::new(200, 160, 0);
            s.paint(&mut px);
            px.px.iter().filter(|p| (**p >> 16) > 0x60 && (**p & 0xFFFF) < 0x2000).count()
        };
        assert!(render(3.0) > render(0.0), "the bias keeps the patch visible");
    }

    #[test]
    fn screen_projects_the_same_way_as_painting() {
        let s = Scene::new(cam());
        let (x, y) = s.screen(&Xf::at(V3::default()), v3(0.0, 0.0, 0.0));
        assert_eq!((x, y), (100, 80), "the pivot is at the camera's centre");
    }
}
