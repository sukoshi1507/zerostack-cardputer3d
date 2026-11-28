// SPDX-License-Identifier: MIT
//! A key-framed path: a list of moments, each with a state, and a state that glides between them. This is how a
//! demo moves its camera and its parameters (after intrusion's `keypoint` table: a time and a scene state per key).

use crate::color::smooth;

/// `N` numbers per key (a position, an angle, a radius, a colour...), at increasing times in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Keyframes<const N: usize> {
    keys: Vec<(f32, [f32; N])>,
}

impl<const N: usize> Keyframes<N> {
    /// The times must increase; at least one key is needed.
    pub fn new(keys: &[(f32, [f32; N])]) -> Self {
        assert!(!keys.is_empty(), "a path needs a key");
        assert!(keys.windows(2).all(|w| w[0].0 < w[1].0), "key times must increase");
        Keyframes { keys: keys.to_vec() }
    }

    /// The time of the last key.
    pub fn length(&self) -> f32 {
        self.keys.last().map(|k| k.0).unwrap_or(0.0)
    }

    /// The state at `t`: the first key before it, the last key after it, and a smooth ease in between.
    pub fn at(&self, t: f32) -> [f32; N] {
        let i = self.keys.iter().rposition(|k| k.0 <= t);
        let Some(i) = i else { return self.keys[0].1 };
        if i + 1 >= self.keys.len() {
            return self.keys[i].1;
        }
        let (a, b) = (&self.keys[i], &self.keys[i + 1]);
        let u = smooth(a.0, b.0, t);
        let mut out = [0.0; N];
        for (k, v) in out.iter_mut().enumerate() {
            *v = a.1[k] + (b.1[k] - a.1[k]) * u;
        }
        out
    }

    /// Like `at`, with `t` wrapped around the whole path (make the last key equal the first for a seamless loop).
    pub fn looped(&self, t: f32) -> [f32; N] {
        let len = self.length();
        self.at(if len > 0.0 { t.rem_euclid(len) } else { 0.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path() -> Keyframes<2> {
        Keyframes::new(&[(0.0, [0.0, 10.0]), (2.0, [4.0, 10.0]), (6.0, [4.0, 0.0])])
    }

    #[test]
    fn it_hits_the_keys_and_holds_at_the_ends() {
        let p = path();
        assert_eq!(p.at(0.0), [0.0, 10.0]);
        assert_eq!(p.at(2.0), [4.0, 10.0]);
        assert_eq!(p.at(6.0), [4.0, 0.0]);
        assert_eq!(p.at(-5.0), [0.0, 10.0]);
        assert_eq!(p.at(99.0), [4.0, 0.0]);
        assert_eq!(p.length(), 6.0);
    }

    #[test]
    fn it_glides_smoothly_between_keys() {
        let p = path();
        assert_eq!(p.at(1.0), [2.0, 10.0], "halfway through the first leg");
        let mut last = p.at(0.0)[0];
        for i in 1..=40 {
            let x = p.at(i as f32 * 0.05)[0];
            assert!(x >= last && x - last < 0.4, "monotonic and gentle");
            last = x;
        }
    }

    #[test]
    fn a_loop_wraps() {
        let p = Keyframes::new(&[(0.0, [1.0]), (3.0, [5.0]), (6.0, [1.0])]);
        assert_eq!(p.looped(6.0), p.looped(0.0));
        assert_eq!(p.looped(7.5), p.looped(1.5));
    }

    #[test]
    #[should_panic]
    fn times_must_increase() {
        Keyframes::new(&[(1.0, [0.0]), (1.0, [1.0])]);
    }
}
