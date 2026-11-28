// SPDX-License-Identifier: MIT
//! A model of the M5Stack CardputerZero, built from boxes, laid out after the maker's renders. See `docs/hardware.md`.
//!
//! The unit is **not to scale**: details are enlarged so they read on a 320x170 screen. The body is about 3.4 x 2.3
//! units and 0.5 thick, lying flat (x along the length, the screen toward -z).

use crate::color::Rgb;
use crate::math::{v3, Xf};
use crate::props::SILVER;
use crate::scene::Scene;

/// The unit lying flat, with the parts you can switch on or off.
#[derive(Clone, Copy, Debug)]
pub struct Cardputer {
    /// Colour of the status light on the top.
    pub led: Rgb,
    /// The back long edge: microSD, GPIO header, round holes, vents (the edge that faces -z, the one you see when
    /// you look from the screen side).
    pub back_edge: bool,
    /// The front long edge: vents and a slot (it faces +z).
    pub front_edge: bool,
}

impl Default for Cardputer {
    fn default() -> Self {
        Cardputer { led: 0xffb02e, back_edge: false, front_edge: false }
    }
}

impl Cardputer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn led(mut self, led: Rgb) -> Self {
        self.led = led;
        self
    }
    pub fn with_back_edge(mut self) -> Self {
        self.back_edge = true;
        self
    }
    pub fn with_front_edge(mut self) -> Self {
        self.front_edge = true;
        self
    }

    /// Adds the unit to the scene: the top and the right end always, the long edges when asked.
    pub fn draw(&self, s: &mut Scene, m: &Xf) {
        device_top(s, m, self.led);
        if self.back_edge {
            back_edge(s, m);
        }
        if self.front_edge {
            front_edge(s, m);
        }
    }
}

/// The back long edge (photo 08 of the reference set), seen from behind: from the left, a big slot, the vents, the
/// two round holes under the GPIO header, the microSD slot with its label, a small connector and another slot.
/// Approximate: positions are read off one render.
pub fn back_edge(s: &mut Scene, m: &Xf) {
    let z = -1.17;
    s.bias = 3.0;
    let slot = |s: &mut Scene, x: f32| s.cuboid(v3(x, -0.10, z), v3(0.12, 0.30, 0.03), 0x15171c, m);
    slot(s, -1.16);
    slot(s, 1.12);
    for k in 0..4 {
        s.cuboid(v3(-0.90 + k as f32 * 0.09, -0.12, z), v3(0.03, 0.16, 0.03), 0x15171c, m); // vents
    }
    s.bias = 3.5;
    s.cuboid(v3(0.0, -0.02, z), v3(0.72, 0.17, 0.03), 0x101216, m); // the GPIO header
    for k in 0..7 {
        let col = [0xd02a1c, 0xe8e8e8, 0xf0a020, 0x3dbb6a, 0x3d6fff, 0xb05ae0, 0x3de8ff][k];
        s.cuboid(v3(-0.30 + k as f32 * 0.10, 0.10, z), v3(0.07, 0.05, 0.03), col, m); // its pin labels
    }
    for x in [-0.30f32, 0.30] {
        s.cuboid(v3(x, -0.16, z), v3(0.18, 0.12, 0.03), 0x050608, m); // the round holes
    }
    s.cuboid(v3(0.72, 0.09, z), v3(0.50, 0.07, 0.03), 0xffd23d, m); // the microSD label
    s.cuboid(v3(0.72, 0.01, z), v3(0.50, 0.04, 0.03), 0x050608, m); // the microSD slot
    s.cuboid(v3(1.22, 0.0, z), v3(0.16, 0.10, 0.03), 0x1a1d24, m); // a small connector
    s.bias = 0.0;
}

/// The front long edge (photo 06): ten vent slots in the middle, a slot under them, and a notch at each end of the
/// light shell. It faces +z.
pub fn front_edge(s: &mut Scene, m: &Xf) {
    let z = 1.17;
    s.bias = 3.0;
    for k in 0..8 {
        s.cuboid(v3(-0.35 + k as f32 * 0.10, -0.05, z), v3(0.03, 0.13, 0.03), 0x15171c, m);
    }
    s.cuboid(v3(-0.05, -0.20, z), v3(0.52, 0.04, 0.03), 0x15171c, m);
    for x in [-1.09f32, 1.06] {
        s.cuboid(v3(x, 0.10, z), v3(0.06, 0.14, 0.03), 0x8a8e98, m);
    }
    s.bias = 0.0;
}

/// The unit lying flat, laid out as in the maker's renders: on top the logo plate, the screen (left of centre), the
/// plate with the red POWER switch, four rows of keys; on the right end, from the front to the back, the HDMI port,
/// the audio jack, the 4-pin header and the USB-C port marked "USB C2" (the one that goes to the computer once the
/// slider is on USB (CM0)). Drawn a little larger than life. `led` is the colour of the status light.
pub fn device_top(s: &mut Scene, m: &Xf, led: Rgb) {
    s.bias = 0.0;
    s.cuboid(v3(0.0, -0.17, 0.0), v3(3.42, 0.20, 2.32), 0x3b404a, m); // lower, dark shell
    s.cuboid(v3(0.0, 0.05, 0.0), v3(3.40, 0.26, 2.30), 0xd9dbe0, m); // upper, light shell
    s.bias = 3.0; // everything below is stuck on those shells
    s.cuboid(v3(-1.30, 0.185, -0.62), v3(0.70, 0.02, 0.85), 0xf4f4f4, m); // logo plate
    s.cuboid(v3(-0.35, 0.185, -0.62), v3(1.30, 0.02, 0.85), 0x0a1220, m); // screen bezel
    s.cuboid(v3(1.05, 0.185, -0.62), v3(1.00, 0.02, 0.85), 0xf4f4f4, m); // POWER / USB C2 plate
    s.cuboid(v3(0.78, 0.185, -0.62), v3(0.02, 0.02, 0.85), 0xb8bcc6, m);
    s.bias = 3.5;
    s.cuboid(v3(-0.35, 0.20, -0.62), v3(1.14, 0.02, 0.69), 0x14304d, m); // the screen itself
    s.cuboid(v3(0.0, 0.185, 0.50), v3(3.10, 0.02, 1.15), 0xdfe1e6, m); // the key plate
    s.bias = 4.0;
    for r in 0..4 {
        for k in 0..10 {
            s.cuboid(v3(-1.35 + k as f32 * 0.30, 0.205, 0.07 + r as f32 * 0.29), v3(0.2, 0.03, 0.2), 0x23262d, m);
        }
    }
    s.cuboid(v3(0.86, 0.21, -0.88), v3(0.30, 0.04, 0.18), 0xd02a1c, m); // POWER switch
    s.cuboid(v3(1.45, 0.20, -0.30), v3(0.10, 0.03, 0.10), led, m); // status light
    // The right end.
    s.cuboid(v3(1.71, 0.0, -0.78), v3(0.04, 0.17, 0.44), SILVER, m); // USB-C
    s.cuboid(v3(1.73, 0.0, -0.78), v3(0.04, 0.09, 0.34), 0x050608, m);
    s.cuboid(v3(1.71, -0.02, -0.40), v3(0.05, 0.12, 0.34), 0xe8e8e8, m); // 4-pin header
    s.cuboid(v3(1.73, -0.02, -0.40), v3(0.04, 0.06, 0.26), 0x1a1d24, m);
    s.cuboid(v3(1.71, 0.0, 0.16), v3(0.05, 0.15, 0.15), 0x1a1d24, m); // audio jack
    s.cuboid(v3(1.71, -0.03, 0.74), v3(0.05, 0.13, 0.46), 0x14161b, m); // HDMI
    s.bias = 0.0;
}

/// The edge of the device that carries the ports, seen face on (this is the photo of the real thing): the USB-C
/// port in the light upper shell, the blue USB-A port below it with the tiny slider in its slot just above, the
/// sticker with the two positions, and the network port. The screen is on the left. Drawn larger than life, since
/// the details are tiny on the real unit. `slide` is 0 with the slider at the HUB end (right) and 1 at the
/// USB (CM0) end (left, towards the screen), which is the position that lets the unit act as a drive.
pub fn ports_edge(s: &mut Scene, m: &Xf, slide: f32) {
    let z = -0.36; // the face
    s.bias = 0.0;
    s.cuboid(v3(0.0, -0.05, 0.0), v3(3.4, 1.0, 0.72), 0x3b404a, m); // lower, dark shell
    s.cuboid(v3(0.0, 0.80, 0.0), v3(3.4, 0.64, 0.72), 0xcfd2d8, m); // upper, light shell
    s.bias = 3.0; // everything below is stuck on the shells
    // USB-C, top left.
    s.cuboid(v3(-1.0, 0.80, z - 0.01), v3(0.62, 0.22, 0.04), 0x15171c, m);
    s.cuboid(v3(-1.0, 0.80, z - 0.03), v3(0.50, 0.12, 0.04), 0x050608, m);
    // USB-A: a steel housing, the dark mouth and the blue tongue.
    s.cuboid(v3(-1.0, -0.12, z - 0.01), v3(1.0, 0.44, 0.04), SILVER, m);
    s.cuboid(v3(-1.0, -0.12, z - 0.03), v3(0.9, 0.34, 0.04), 0x05070a, m);
    s.cuboid(v3(-1.0, -0.19, z - 0.05), v3(0.78, 0.12, 0.04), 0x2c6fe0, m);
    // The slider's slot, just above the port, and its knob.
    s.cuboid(v3(-1.0, 0.255, z - 0.02), v3(0.78, 0.13, 0.04), 0x0b0c10, m);
    let kx = -1.0 + 0.24 - 0.48 * slide;
    s.cuboid(v3(kx, 0.255, z - 0.06), v3(0.28, 0.10, 0.07), if slide > 0.5 { 0x7fd48a } else { 0xe8e0c8 }, m);
    // The sticker under the ports, and the network port on the right.
    s.cuboid(v3(-0.05, -0.38, z - 0.01), v3(1.9, 0.20, 0.02), 0xe0e3e8, m);
    s.cuboid(v3(1.15, -0.05, z - 0.01), v3(0.80, 0.56, 0.04), 0xb9bfca, m);
    s.cuboid(v3(1.15, -0.05, z - 0.03), v3(0.66, 0.42, 0.04), 0x07080b, m);
    s.bias = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{Camera, V3};
    use crate::raster::Pixels;

    fn render(c: &Cardputer, yaw: f32) -> Pixels {
        let cam = Camera { yaw, pitch: -0.55, pivot: v3(0.0, 0.0, 0.0), dist: 5.5, focal: 150.0, cx: 160.0, cy: 90.0 };
        let mut s = Scene::new(cam);
        c.draw(&mut s, &Xf::at(V3::default()));
        let mut px = Pixels::new(320, 170, 0);
        s.paint(&mut px);
        px
    }

    fn lit(p: &Pixels) -> usize {
        p.px.iter().filter(|c| **c != 0).count()
    }

    /// FNV-1a over the pixels: a change in the picture changes it.
    fn fingerprint(p: &Pixels) -> u64 {
        p.px.iter().fold(0xcbf29ce484222325u64, |h, c| (h ^ *c as u64).wrapping_mul(0x100000001b3))
    }

    #[test]
    fn the_unit_renders_from_every_side() {
        for yaw in [0.0f32, 0.9, 1.6, 3.0, 4.2, -1.0] {
            let p = render(&Cardputer::new().with_back_edge().with_front_edge(), yaw);
            assert!(lit(&p) > 3000, "yaw {yaw}: {} lit pixels", lit(&p));
        }
    }

    #[test]
    fn the_edges_add_detail_only_when_asked() {
        // Seen from the screen side (the camera at -z), the back edge faces us.
        let plain = render(&Cardputer::new(), 0.0);
        let with_back = render(&Cardputer::new().with_back_edge(), 0.0);
        assert_ne!(plain.px, with_back.px, "the back edge shows from the screen side");
        // Seen from the keyboard side, the front edge faces us.
        let (a, b) = (render(&Cardputer::new(), 3.14159), render(&Cardputer::new().with_front_edge(), 3.14159));
        assert_ne!(a.px, b.px, "the front edge shows from the keyboard side");
    }

    #[test]
    fn the_led_colour_changes_the_picture_a_little() {
        let (a, b) = (render(&Cardputer::new().led(0xff0000), 0.4), render(&Cardputer::new().led(0x00ff00), 0.4));
        assert_ne!(a.px, b.px);
    }

    #[test]
    fn the_picture_of_the_unit_has_not_changed_by_accident() {
        // Update these when the model is changed on purpose (and say so in the changelog): other apps draw it.
        assert_eq!(fingerprint(&render(&Cardputer::new(), 0.9)), GOLDEN_PLAIN);
        assert_eq!(fingerprint(&render(&Cardputer::new().with_back_edge().with_front_edge(), 0.0)), GOLDEN_EDGES);
    }

    const GOLDEN_PLAIN: u64 = 18183854564263092893;
    const GOLDEN_EDGES: u64 = 15230088415116249582;
}
