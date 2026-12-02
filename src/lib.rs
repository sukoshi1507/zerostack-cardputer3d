// SPDX-License-Identifier: MIT
//! A tiny software 3D engine, a model of the M5Stack CardputerZero, and the reusable parts of a demoscene / 4k intro,
//! for the ZeroStack apps. No dependencies, no GPU, no assets: everything is drawn and synthesised by code, and a
//! frame costs about a millisecond on the CardputerZero's CM0.
//!
//! | Module | What it is |
//! |---|---|
//! | [`math`], [`color`], [`raster`], [`scene`] | The engine: vectors, a model transform, a camera, flat-shaded boxes painted far to near, a [`Surface`] trait to draw on |
//! | [`cardputer`] | The unit itself, laid out after the maker's renders (top, right end, ports edge, back and front edges) |
//! | [`props`] | A USB drive and a monitor |
//! | [`demo`] | A [`Timeline`](demo::Timeline) counted in bars, the backdrop (stars and grid floor), copper bars, transitions (fade, wipe, iris, crossfade), the layout of a wavy scroller, a twist scroller, a tunnel, a starfield, bouncing cubes, a tesseract, an oscilloscope and a rippling waveform floor, a ray-marched Menger sponge and a ring corridor |
//! | [`keyframes`], [`story`] | A key-framed path to glide along, a typewriter story, and text cues that fade in and out on a schedule |
//! | [`chiptune`] | A synthesiser and two original tracks |
//! | [`synth`], [`player`] | Voices to write your own tune (pulse, triangle bass, drums, echo, mixdown) and a looping PCM player (`pw-cat` or `aplay`) |
//! | [`rgb565`], [`text`] | An RGB565 buffer as a [`Surface`]; clipping a text to a width in pixels |
//!
//! Inspired by [intro-rs](https://github.com/notdanilo/intro-rs) (procedural sound and picture driven by a clock)
//! and [intrusion](https://github.com/lnqs/intrusion) (a ray-marched fractal coloured by its step count, a key-framed
//! camera, a story told in a console), and the scenes of the [Karnage demo](https://github.com/Na1w/karnage-demo)
//! (tesseract, oscilloscope, twist scroller, ring corridor, staged text, transitions). No code was taken from them.
//!
//! ```
//! use zerostack_cardputer3d::{cardputer::Cardputer, demo::fx::background, v3, Camera, Pixels, Scene, Xf};
//!
//! let mut screen = Pixels::new(320, 170, 0);
//! background(&mut screen, 1.0, 0.6, 0.0);
//! let cam = Camera { yaw: 0.5, pitch: -0.5, pivot: v3(0.0, 0.0, 0.0), dist: 5.5, focal: 150.0, cx: 160.0, cy: 90.0 };
//! let mut scene = Scene::new(cam);
//! Cardputer::new().with_back_edge().draw(&mut scene, &Xf::at(v3(0.0, 0.0, 0.0)));
//! scene.paint(&mut screen);
//! ```

pub mod cardputer;
pub mod chiptune;
pub mod color;
pub mod demo;
pub mod keyframes;
pub mod math;
pub mod player;
pub mod props;
pub mod raster;
pub mod rgb565;
pub mod scene;
pub mod story;
pub mod synth;
pub mod text;

pub use color::{hsv, mix, shade, smooth, Rgb};
pub use math::{v3, Camera, Xf, V3};
pub use raster::{fill_tri, line, Pixels, Surface};
pub use scene::Scene;
