// SPDX-License-Identifier: MIT
//! Vectors, the model transform and the camera.
//!
//! Conventions: y is up, the camera looks along +z, and a face is visible when its normal points to -z.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn scale(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn norm(self) -> V3 {
        let l = self.dot(self).sqrt();
        if l > 1e-6 { self.scale(1.0 / l) } else { self }
    }
    pub fn rot_x(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x, self.y * c - self.z * s, self.y * s + self.z * c)
    }
    pub fn rot_y(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x * c + self.z * s, self.y, -self.x * s + self.z * c)
    }
    pub fn rot_z(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x * c - self.y * s, self.x * s + self.y * c, self.z)
    }
}

/// A model transform: rotate, then move.
#[derive(Clone, Copy, Debug)]
pub struct Xf {
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub pos: V3,
}

impl Xf {
    pub fn at(pos: V3) -> Xf {
        Xf { yaw: 0.0, pitch: 0.0, roll: 0.0, pos }
    }
    /// Rotates, then moves, a point of the model.
    pub fn apply(&self, p: V3) -> V3 {
        p.rot_z(self.roll).rot_x(self.pitch).rot_y(self.yaw).add(self.pos)
    }
}

/// The camera orbits a pivot and looks at it from `dist` away.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub pivot: V3,
    pub dist: f32,
    pub focal: f32,
    pub cx: f32,
    pub cy: f32,
}

impl Camera {
    /// A world point seen from the camera.
    pub fn view(&self, p: V3) -> V3 {
        p.sub(self.pivot).rot_y(self.yaw).rot_x(self.pitch).add(v3(0.0, 0.0, self.dist))
    }
    /// A view-space point on the screen (pixels).
    pub fn project(&self, v: V3) -> (i32, i32) {
        ((self.cx + self.focal * v.x / v.z) as i32, (self.cy - self.focal * v.y / v.z) as i32)
    }
}
