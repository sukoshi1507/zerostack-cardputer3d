# Changelog

## 0.3.0
- Extracted from Zerokiwix: `demo::starfield` and `demo::bounce` (bouncing cubes on a floor), `synth` (voices to write
  your own tune, echo, mixdown), `player` (loops any PCM), `rgb565` (an RGB565 buffer as a `Surface`) and `text::clip`.
- `chiptune::Music` now plays through `player`; its interface and the two tracks are unchanged.

## 0.2.0
- New scenes, all font-free and on the same clock: `demo::tesseract` (a 4D hypercube), `demo::scope` (an oscilloscope on
  the real waveform of a track, and a floor of lines that ripple with it), `demo::twist` (a twist scroller), `demo::tunnel`
  (a checkerboard tunnel from precomputed tables) and `demo::rings` (a ray-marched ring corridor).
- Transitions in `demo::fx`: `fade`, `wipe`, `iris`, `crossfade`.
- `story::Cues`: text cues that fade in and out between two times (after the Karnage demo's staged intro text).
- `examples/scenes.rs` renders every scene on one sheet and prints what each costs.
- Nothing existing changed: the picture of the unit, the engine and the tracks are as in 0.1.0.

## 0.1.0
- First version, extracted from ZeroMount 0.1.2 (its engine, its CardputerZero model, its demo and chiptune parts),
  plus the back and front edges of the unit, a monitor prop, `keyframes` and `story` (after intrusion's key points and
  console text), and a `Surface` trait so any canvas can be drawn on.
