// SPDX-License-Identifier: MIT
//! Renders a picture of the unit with its props to a PPM file: `cargo run --example preview -- out.ppm [seconds]`.
//! Convert it with ImageMagick or Pillow if you need a PNG.

use zerostack_cardputer3d::cardputer::Cardputer;
use zerostack_cardputer3d::demo::fx::{background, copper_span};
use zerostack_cardputer3d::props::{monitor, usb_drive};
use zerostack_cardputer3d::{v3, Camera, Pixels, Scene, Xf};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let mut screen = Pixels::new(320, 170, 0);
    background(&mut screen, t, 0.36, 0.0);
    copper_span(&mut screen, 0, 320, 8, 8, t);
    let cam = Camera { yaw: 0.5, pitch: -0.5, pivot: v3(0.6, 0.0, 0.0), dist: 6.4, focal: 170.0, cx: 160.0, cy: 100.0 };
    let mut scene = Scene::new(cam);
    Cardputer::new().with_back_edge().draw(&mut scene, &Xf::at(v3(-1.9, 0.0, 0.0)));
    monitor(&mut scene, &Xf::at(v3(2.6, 0.0, 0.3)), 0x14304d);
    usb_drive(&mut scene, &Xf { yaw: t, pitch: 0.4, roll: 0.0, pos: v3(0.7, 1.45, 0.4) }, t);
    scene.paint(&mut screen);
    std::fs::write(a.get(1).map(String::as_str).unwrap_or("preview.ppm"), screen.to_ppm()).expect("cannot write the file");
}
