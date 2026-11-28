// SPDX-License-Identifier: MIT
//! Text that comes and goes on a schedule, for the caller to draw: a story that types itself out (as in the text of the
//! intrusion intro), and cues that fade in and out between two times (like the staged lines of the Karnage demo's
//! intro). They only decide what is visible at time `t`.

/// A line of the story: when it starts and what it says.
pub type Line<'a> = (f32, &'a str);

/// The lines, and how fast they type.
#[derive(Clone, Copy, Debug)]
pub struct Story<'a> {
    pub lines: &'a [Line<'a>],
    pub chars_per_sec: f32,
}

impl<'a> Story<'a> {
    pub const fn new(lines: &'a [Line<'a>], chars_per_sec: f32) -> Self {
        Story { lines, chars_per_sec }
    }

    /// The lines visible at `t`, the last one possibly half typed. Lines must be in time order.
    pub fn visible(&self, t: f32) -> Vec<String> {
        self.lines
            .iter()
            .filter(|(at, _)| *at <= t)
            .map(|(at, text)| {
                let n = ((t - at) * self.chars_per_sec) as usize;
                text.chars().take(n).collect()
            })
            .collect()
    }

    /// True while the text cursor is lit (it blinks twice a second).
    pub fn cursor_on(&self, t: f32) -> bool {
        (t * 2.0).fract() < 0.5
    }
}

/// A line shown from `start` to `end` seconds, fading in and out.
#[derive(Clone, Copy, Debug)]
pub struct Cue<'a> {
    pub text: &'a str,
    pub start: f32,
    pub end: f32,
}

/// What a cue looks like at a given time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown<'a> {
    pub text: &'a str,
    /// 0 to 1: 0 invisible, 1 fully there (it ramps up and down over the fade time).
    pub alpha: f32,
    /// 0 to 1: how far into its time the cue is.
    pub progress: f32,
}

/// A list of cues and how long they fade.
#[derive(Clone, Copy, Debug)]
pub struct Cues<'a> {
    pub cues: &'a [Cue<'a>],
    pub fade: f32,
}

impl<'a> Cues<'a> {
    pub const fn new(cues: &'a [Cue<'a>], fade: f32) -> Self {
        Cues { cues, fade }
    }

    /// The cues showing at `t`, in list order, each with its opacity and progress.
    pub fn visible(&self, t: f32) -> Vec<Shown<'a>> {
        self.cues
            .iter()
            .filter(|c| c.start <= t && t < c.end)
            .map(|c| {
                let f = self.fade.max(1e-3);
                let alpha = ((t - c.start) / f).min((c.end - t) / f).clamp(0.0, 1.0);
                Shown { text: c.text, alpha, progress: (t - c.start) / (c.end - c.start).max(1e-3) }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINES: [Line; 3] = [(1.0, "boot"), (2.0, "intrusion detected"), (5.0, "done")];

    #[test]
    fn lines_appear_in_time_and_type_themselves_out() {
        let s = Story::new(&LINES, 10.0);
        assert!(s.visible(0.5).is_empty());
        assert_eq!(s.visible(1.2), ["bo"]);
        assert_eq!(s.visible(1.5), ["boot"]);
        assert_eq!(s.visible(2.5), ["boot", "intru"]);
        assert_eq!(s.visible(9.0), ["boot", "intrusion detected", "done"]);
    }

    #[test]
    fn the_cursor_blinks() {
        let s = Story::new(&LINES, 10.0);
        assert!(s.cursor_on(0.1) && !s.cursor_on(0.3) && s.cursor_on(0.6));
    }

    #[test]
    fn cues_fade_in_and_out_between_their_times() {
        const C: [Cue; 2] = [Cue { text: "PRESENTS", start: 2.0, end: 6.0 }, Cue { text: "A NEW PRODUCTION", start: 5.0, end: 9.0 }];
        let cues = Cues::new(&C, 1.0);
        assert!(cues.visible(1.0).is_empty());
        let a = cues.visible(2.5);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].text, "PRESENTS");
        assert!((a[0].alpha - 0.5).abs() < 1e-6 && (a[0].progress - 0.125).abs() < 1e-6, "half way through the fade in");
        assert_eq!(cues.visible(4.0)[0].alpha, 1.0, "fully there in the middle");
        let both = cues.visible(5.5);
        assert_eq!(both.len(), 2, "two cues can overlap");
        assert!((both[0].alpha - 0.5).abs() < 1e-6, "the first is fading out");
        assert!(cues.visible(9.0).is_empty(), "the end time is exclusive");
    }
}
