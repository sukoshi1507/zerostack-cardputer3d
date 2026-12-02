// SPDX-License-Identifier: MIT
//! The demoscene parts: a timeline counted in bars, backdrop and copper bars, transitions, a wavy scroller's layout, a
//! twist scroller, a ray-marched fractal and ring corridor, a tunnel, a tesseract, and an oscilloscope. Nothing here
//! needs a font or an asset.

pub mod bounce;
pub mod fractal;
pub mod fx;
pub mod rings;
pub mod scope;
pub mod starfield;
pub mod tesseract;
pub mod tunnel;
pub mod twist;

/// A show cut into scenes, each lasting a whole number of bars, so the picture and the music change together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timeline {
    pub bpm: f32,
    /// Bars of each scene.
    pub scene_bars: &'static [u32],
}

impl Timeline {
    pub const fn new(bpm: f32, scene_bars: &'static [u32]) -> Self {
        Timeline { bpm, scene_bars }
    }
    /// A beat, in seconds.
    pub fn beat(&self) -> f32 {
        60.0 / self.bpm
    }
    /// A bar (four beats), in seconds.
    pub fn bar(&self) -> f32 {
        self.beat() * 4.0
    }
    pub fn total_bars(&self) -> u32 {
        self.scene_bars.iter().sum()
    }
    /// The whole show, in seconds; `t` wraps around it.
    pub fn length(&self) -> f32 {
        self.bar() * self.total_bars() as f32
    }
    /// The start of each scene, in seconds.
    pub fn starts(&self) -> Vec<f32> {
        let mut bars = 0;
        self.scene_bars
            .iter()
            .map(|b| {
                let s = bars as f32 * self.bar();
                bars += b;
                s
            })
            .collect()
    }
    /// The scene playing at `t` (wrapped to the loop) and the time since it began.
    pub fn scene_at(&self, t: f32) -> (usize, f32) {
        let t = t.rem_euclid(self.length());
        let starts = self.starts();
        let i = starts.iter().rposition(|s| *s <= t).unwrap_or(0);
        (i, t - starts[i])
    }
    /// The start of the next (`dir` > 0) or previous scene, wrapping around; a second into a scene, "previous" first
    /// restarts it.
    pub fn jump(&self, t: f32, dir: i32) -> f32 {
        let (i, local) = self.scene_at(t);
        let starts = self.starts();
        let n = starts.len();
        let j = if dir > 0 { (i + 1) % n } else if local > 1.0 { i } else { (i + n - 1) % n };
        starts[j]
    }
    /// How far into the current beat `t` is, 0 to 1.
    pub fn beat_phase(&self, t: f32) -> f32 {
        (t.rem_euclid(self.length()) / self.beat()).fract()
    }
    /// A pulse that is 1 on the beat and dies away fast: `exp(-phase * 7)`.
    pub fn kick(&self, t: f32) -> f32 {
        (-self.beat_phase(t) * 7.0).exp()
    }
}

/// An ease: 0 below `a`, 1 above `b`, smooth between (re-exported for animations).
pub use crate::color::smooth;

#[cfg(test)]
mod tests {
    use super::*;

    const SHOW: Timeline = Timeline::new(150.0, &[4, 8, 8, 8, 4]);

    #[test]
    fn the_timeline_adds_up_and_scenes_change_on_bar_lines() {
        assert_eq!(SHOW.total_bars(), 32);
        assert!((SHOW.beat() - 0.4).abs() < 1e-6 && (SHOW.bar() - 1.6).abs() < 1e-6 && (SHOW.length() - 51.2).abs() < 1e-3);
        let s = SHOW.starts();
        assert_eq!(s[0], 0.0);
        assert!((s[1] - 4.0 * SHOW.bar()).abs() < 1e-4 && (s[4] - 28.0 * SHOW.bar()).abs() < 1e-4);
        assert_eq!(SHOW.scene_at(0.0).0, 0);
        assert_eq!(SHOW.scene_at(s[2] + 0.1).0, 2);
        assert_eq!(SHOW.scene_at(SHOW.length() + 0.1).0, 0, "it loops");
    }

    #[test]
    fn jumping_between_scenes() {
        let s = SHOW.starts();
        assert_eq!(SHOW.jump(s[1] + 0.2, 1), s[2]);
        assert_eq!(SHOW.jump(s[1] + 5.0, -1), s[1], "well into a scene, back restarts it");
        assert_eq!(SHOW.jump(s[1] + 0.2, -1), s[0], "just after its start, back goes to the previous one");
        assert_eq!(SHOW.jump(0.2, -1), s[4], "and back from the first scene wraps");
    }

    #[test]
    fn the_kick_is_one_on_the_beat_and_dies_away() {
        assert!((SHOW.kick(0.0) - 1.0).abs() < 1e-6);
        assert!(SHOW.kick(0.2) < 0.3);
        assert!((SHOW.kick(SHOW.beat() * 3.0) - 1.0).abs() < 1e-3);
    }
}
