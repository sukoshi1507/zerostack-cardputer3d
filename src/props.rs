// SPDX-License-Identifier: MIT
//! Props that go with the unit: a USB drive and a monitor.

use crate::color::Rgb;
use crate::math::{v3, Xf};
use crate::scene::Scene;

pub const YELLOW: Rgb = 0xffd23d;
pub const SILVER: Rgb = 0xc9d1de;
pub const CYAN: Rgb = 0x3de8ff;

/// A USB drive, about 1.7 long, pointing along +x.
pub fn usb_drive(s: &mut Scene, m: &Xf, t: f32) {
    s.cuboid(v3(0.0, 0.0, 0.0), v3(1.0, 0.56, 0.28), YELLOW, m);
    s.cuboid(v3(0.72, 0.0, 0.0), v3(0.46, 0.38, 0.14), SILVER, m);
    s.cuboid(v3(0.72, 0.0, 0.0), v3(0.30, 0.22, 0.16), 0x20242c, m);
    let led = if (t * 3.0).fract() < 0.5 { CYAN } else { 0x1b6f7a };
    s.cuboid(v3(-0.30, 0.0, 0.16), v3(0.12, 0.12, 0.05), led, m);
    s.cuboid(v3(-0.05, 0.0, 0.15), v3(0.34, 0.20, 0.03), 0x1a1d24, m);
}

/// A monitor on its stand, 3.4 wide and 2.1 tall, its screen facing -z; `screen` is the colour of the glass.
pub fn monitor(s: &mut Scene, m: &Xf, screen: Rgb) {
    s.bias = 0.0;
    s.cuboid(v3(0.0, 1.12, 0.2), v3(3.4, 2.1, 0.14), 0x20242c, m);
    s.cuboid(v3(0.0, 0.0, 0.25), v3(0.3, 0.5, 0.2), 0x20242c, m);
    s.cuboid(v3(0.0, -0.22, 0.25), v3(1.3, 0.08, 0.6), 0x20242c, m);
    s.bias = 3.0;
    s.cuboid(v3(0.0, 1.12, 0.12), v3(3.2, 1.9, 0.04), screen, m);
    s.bias = 0.0;
}
