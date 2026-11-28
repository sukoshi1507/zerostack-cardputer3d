// SPDX-License-Identifier: MIT
//! Sound made visible: an oscilloscope that draws the real waveform of a track at the current time, and a floor of
//! perspective lines that the waveform ripples (the "Joy Division" look). The idea is from the Karnage demo's
//! oscilloscope and waveform-grid scenes; the code is written here.

use crate::color::{hsv, mix};
use crate::raster::{line, Surface};

/// `len` samples of a looping track starting at time `t` (seconds).
pub fn window_at(pcm: &[i16], rate: u32, t: f32, len: usize) -> Vec<i16> {
    if pcm.is_empty() {
        return vec![0; len];
    }
    let start = ((t.max(0.0) * rate as f32) as usize) % pcm.len();
    (0..len).map(|i| pcm[(start + i) % pcm.len()]).collect()
}

/// A waveform as a line across the rectangle (`x`, `y`, `w`, `h`): the samples are spread over the width, full scale
/// is the full height.
pub fn waveform<S: Surface>(c: &mut S, samples: &[i16], x: i32, y: i32, w: i32, h: i32, color: u32) {
    if samples.len() < 2 || w < 2 {
        return;
    }
    let mid = y + h / 2;
    let at = |px: i32| {
        let i = (px as usize * (samples.len() - 1)) / (w as usize - 1);
        mid - (samples[i] as f32 / 32768.0 * (h as f32 / 2.0)) as i32
    };
    let mut prev = (x, at(0));
    for px in 1..w {
        let cur = (x + px, at(px));
        line(c, prev, cur, color);
        prev = cur;
    }
}

/// A full oscilloscope: a graticule, a centre line and the trace of the waveform at time `t`, steadied by starting at
/// a rising zero crossing like a real scope's trigger.
pub fn scope<S: Surface>(c: &mut S, pcm: &[i16], rate: u32, t: f32, x: i32, y: i32, w: i32, h: i32, hue: f32) {
    c.fill_rect(x, y, w, h, 0x04070c);
    for k in 0..=8 {
        c.fill_rect(x + k * (w - 1) / 8, y, 1, h, 0x10202a);
    }
    for k in 0..=4 {
        c.fill_rect(x, y + k * (h - 1) / 4, w, 1, 0x10202a);
    }
    c.fill_rect(x, y + h / 2, w, 1, 0x1c3a44);
    let win = window_at(pcm, rate, t, (w as usize) * 4);
    let trigger = (1..win.len() / 2).find(|i| win[i - 1] < 0 && win[*i] >= 0).unwrap_or(0);
    let trace: Vec<i16> = win[trigger..trigger + (w as usize) * 2].iter().step_by(2).copied().collect();
    let col = hsv(hue, 0.5, 1.0);
    waveform(c, &trace, x, y + 1, w, h, mix(col, 0x000000, 0.65)); // glow: the same trace, a pixel below and dim
    waveform(c, &trace, x, y, w, h, col);
}

/// A perspective floor whose lines ripple with the waveform, drawn back to front and hiding what is behind them.
/// `rows` lines (about 14), the floor starts at `horizon` and runs to the bottom of the surface.
pub fn waveform_floor<S: Surface>(c: &mut S, samples: &[i16], t: f32, horizon: i32, rows: i32, hue: f32) {
    if samples.is_empty() {
        return;
    }
    let (w, h) = (c.width(), c.height());
    let step = 4;
    let phase = (t * 0.7).fract();
    for r in 0..rows {
        let u = (r as f32 + phase) / rows as f32; // 0 far, 1 near
        let base = horizon + ((h - horizon) as f32 * u * u) as i32;
        let amp = 10.0 + 60.0 * u;
        let col = mix(0x1a2440, hsv(hue, 0.6, 1.0), 0.2 + 0.8 * u);
        let mut prev: Option<(i32, i32)> = None;
        for x in (0..=w).step_by(step as usize) {
            let i = ((x as usize * samples.len() / (w as usize + 1)) + r as usize * 37) % samples.len();
            let y = base - (samples[i] as f32 / 32768.0 * amp) as i32;
            c.fill_rect(x, y, step, h - y, 0x070914); // hide the lines behind
            if let Some(p) = prev {
                line(c, p, (x, y), col);
            }
            prev = Some((x, y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::Pixels;

    fn sine(n: usize, period: usize, amp: f32) -> Vec<i16> {
        (0..n).map(|i| ((i as f32 / period as f32 * std::f32::consts::TAU).sin() * amp) as i16).collect()
    }

    #[test]
    fn the_window_wraps_around_the_track() {
        let pcm: Vec<i16> = (0..10).collect();
        assert_eq!(window_at(&pcm, 10, 0.8, 5), [8, 9, 0, 1, 2]);
        assert_eq!(window_at(&pcm, 10, 12.0, 3), [0, 1, 2], "t past the end loops");
        assert_eq!(window_at(&[], 10, 1.0, 3), [0, 0, 0]);
    }

    #[test]
    fn a_full_scale_wave_reaches_the_edges_of_its_rectangle() {
        let mut c = Pixels::new(100, 60, 0);
        waveform(&mut c, &sine(2000, 100, 32767.0), 10, 10, 80, 40, 0xffffff);
        let rows: Vec<i32> = (0..60).filter(|y| (10..90).any(|x| c.get(x, *y) == Some(0xffffff))).collect();
        assert!(*rows.first().unwrap() <= 11 && *rows.last().unwrap() >= 48, "{rows:?}");
        assert!(c.get(5, 30).unwrap() == 0 && c.get(95, 30).unwrap() == 0, "nothing outside the rectangle");
    }

    #[test]
    fn the_scope_is_steady_and_follows_the_sound() {
        let loud = sine(22050, 100, 30000.0);
        let quiet = sine(22050, 100, 3000.0);
        let (mut a, mut b) = (Pixels::new(200, 100, 0), Pixels::new(200, 100, 0));
        scope(&mut a, &loud, 22050, 0.3, 0, 0, 200, 100, 0.4);
        scope(&mut b, &loud, 22050, 0.3 + 100.0 / 22050.0, 0, 0, 200, 100, 0.4); // a whole period later
        assert_eq!(a.px, b.px, "triggered on a rising zero crossing, a periodic wave stands still");
        let mut q = Pixels::new(200, 100, 0);
        scope(&mut q, &quiet, 22050, 0.3, 0, 0, 200, 100, 0.4);
        let lum = |c: u32| ((c >> 16) & 0xFF) + ((c >> 8) & 0xFF) + (c & 0xFF);
        let span = |p: &Pixels| (0..100).filter(|y| (0..200).any(|x| lum(p.get(x, *y).unwrap_or(0)) > 400)).count();
        assert!(span(&a) > span(&q) * 3, "a louder sound makes a taller trace");
    }

    #[test]
    fn the_floor_ripples_with_the_sound_and_stays_inside() {
        let mut flat = Pixels::new(320, 170, 0);
        let mut wavy = Pixels::new(320, 170, 0);
        waveform_floor(&mut flat, &vec![0i16; 4000], 1.0, 70, 14, 0.5);
        waveform_floor(&mut wavy, &sine(4000, 37, 20000.0), 1.0, 70, 14, 0.5);
        assert_ne!(flat.px, wavy.px);
        assert!(wavy.px.iter().filter(|p| **p != 0).count() > 3000);
    }
}
