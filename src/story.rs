// SPDX-License-Identifier: MIT
//! A story told in a console: lines that start at given times and type themselves out, as in the text of the
//! intrusion intro. It only decides what is visible at time `t`; drawing the text is up to the caller.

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
}
