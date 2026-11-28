// SPDX-License-Identifier: MIT
//! Renders every scene of the demo parts side by side to a PPM file and prints what each costs:
//! `cargo run --release --example scenes -- out.ppm [seconds]`.

use std::time::Instant;
use zerostack_cardputer3d::chiptune::{pcm, Track, RATE};
use zerostack_cardputer3d::demo::fx::{background, copper_span, iris};
use zerostack_cardputer3d::demo::rings::rings;
use zerostack_cardputer3d::demo::scope::{scope, waveform_floor, window_at};
use zerostack_cardputer3d::demo::tesseract::tesseract;
use zerostack_cardputer3d::demo::tunnel::Tunnel;
use zerostack_cardputer3d::demo::twist::twist_scroller;
use zerostack_cardputer3d::{Pixels, Surface};

/// 5x7 letters of a few words, enough for a scroller strip without any font.
fn glyph(ch: char) -> [&'static str; 7] {
    match ch {
        'Z' => ["11111", "00001", "00010", "00100", "01000", "10000", "11111"],
        'E' => ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
        'R' => ["11110", "10001", "10001", "11110", "10100", "10010", "10001"],
        'O' => ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
        'S' => ["01111", "10000", "10000", "01110", "00001", "00001", "11110"],
        'T' => ["11111", "00100", "00100", "00100", "00100", "00100", "00100"],
        'A' => ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
        'C' => ["01110", "10001", "10000", "10000", "10000", "10001", "01110"],
        'K' => ["10001", "10010", "10100", "11000", "10100", "10010", "10001"],
        _ => ["00000"; 7],
    }
}

fn strip(text: &str) -> Pixels {
    let scale = 3;
    let mut s = Pixels::new(text.chars().count() as i32 * 6 * scale, 7 * scale, 0);
    for (i, ch) in text.chars().enumerate() {
        for (row, bits) in glyph(ch).iter().enumerate() {
            for (col, b) in bits.chars().enumerate() {
                if b == '1' {
                    s.fill_rect((i as i32 * 6 + col as i32) * scale, row as i32 * scale, scale, scale, 0xffe9a0);
                }
            }
        }
    }
    s
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(9.0);
    let music = pcm(Track::Demo);
    let samples = window_at(music, RATE, t, 4000);
    let tunnel = Tunnel::new(320, 170, 3);
    let text = strip("ZEROSTACK  ZEROSTACK  ");

    type Scene<'a> = Box<dyn Fn(&mut Pixels) + 'a>;
    let scenes: Vec<(&str, Scene)> = vec![
        ("tesseract", Box::new(|c| {
            background(c, t, 0.62, 0.0);
            tesseract(c, t, 160, 85, 80.0, 0.55);
        })),
        ("oscilloscope", Box::new(|c| {
            background(c, t, 0.36, 0.0);
            scope(c, music, RATE, t, 20, 25, 280, 120, 0.4);
        })),
        ("waveform floor", Box::new(|c| {
            background(c, t, 0.85, 0.0);
            c.fill_rect(0, 60, 320, 110, 0x070914);
            waveform_floor(c, &samples, t, 60, 14, 0.85);
        })),
        ("twist scroller", Box::new(|c| {
            background(c, t, 0.08, 0.0);
            copper_span(c, 0, 320, 55, 60, t);
            twist_scroller(c, &text, 0, 64, 320, t * 60.0, t, 0.09, 1.4);
        })),
        ("tunnel", Box::new(|c| tunnel.draw(c, t, 0.58))),
        ("rings", Box::new(|c| rings(c, t, 0.50, 0.0, 4))),
        ("iris transition", Box::new(|c| {
            tunnel.draw(c, t, 0.58);
            iris(c, 0.55, 0x05060c);
        })),
    ];

    let (cols, rows) = (4, 2);
    let mut sheet = Pixels::new(320 * cols, 170 * rows, 0x202020);
    for (i, (name, draw)) in scenes.iter().enumerate() {
        let mut tile = Pixels::new(320, 170, 0);
        let start = Instant::now();
        let frames = 20;
        for _ in 0..frames {
            draw(&mut tile);
        }
        println!("{name:>16}: {:.2} ms a frame", start.elapsed().as_secs_f64() * 1000.0 / frames as f64);
        let (ox, oy) = ((i as i32 % cols) * 320, (i as i32 / cols) * 170);
        for y in 0..170 {
            for x in 0..320 {
                sheet.set(ox + x, oy + y, tile.get(x, y).unwrap_or(0));
            }
        }
    }
    std::fs::write(a.get(1).map(String::as_str).unwrap_or("scenes.ppm"), sheet.to_ppm()).expect("cannot write the file");
}
