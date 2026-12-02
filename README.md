# zerostack-cardputer3d

A tiny software 3D engine, a model of the **M5Stack CardputerZero**, and the reusable parts of a **demoscene / 4k
intro**, for the ZeroStack apps. No dependencies, no GPU, no assets: everything is drawn and synthesised by code, and a
frame costs about a millisecond on the CardputerZero's CM0.

![preview](docs/preview.png)

## What is in it

| Module | What it is |
|---|---|
| `math`, `color`, `raster`, `scene` | The engine: vectors, a model transform, a camera, flat-shaded boxes painted far to near (no depth buffer), a `Surface` trait to draw on, and `Pixels`, a plain buffer |
| `cardputer` | The unit, laid out after the maker's renders: top, right end (HDMI, audio, 4-pin header, USB-C C2), back edge (microSD, GPIO header), front edge (vents), and the ports edge face on with its animated HOST/SLAVE slider |
| `props` | A USB drive and a monitor |
| `demo` | A `Timeline` counted in bars (picture and music change together), the backdrop (stars and a grid floor), copper bars, transitions, the layout of a wavy scroller, and the scenes below |
| `keyframes`, `story` | A key-framed path to glide along, a story that types itself out, and text cues that fade in and out on a schedule |
| `chiptune` | A synthesiser and two original tracks (an 8-bar loop and a 32-bar demo track) |
| `synth`, `player` | Voices to write your own tune (pulse, 16-step triangle bass, drums, echo, mixdown) and a looping PCM player (`pw-cat` or `aplay`) |
| `rgb565`, `text` | An RGB565 buffer (framebuffer, canvas) as a `Surface`; clipping a text to a width in pixels |

```rust
use zerostack_cardputer3d::{cardputer::Cardputer, demo::fx::background, v3, Camera, Pixels, Scene, Xf};

let mut screen = Pixels::new(320, 170, 0);
background(&mut screen, 1.0, 0.6, 0.0);
let cam = Camera { yaw: 0.5, pitch: -0.5, pivot: v3(0.0, 0.0, 0.0), dist: 5.5, focal: 150.0, cx: 160.0, cy: 90.0 };
let mut scene = Scene::new(cam);
Cardputer::new().with_back_edge().draw(&mut scene, &Xf::at(v3(0.0, 0.0, 0.0)));
scene.paint(&mut screen);
```

To draw on your own canvas (a framebuffer, an RGBA buffer), implement `Surface`: `width`, `height`, `set`, `get` and,
if you can do better than the default, `fill_rect`. Text is not part of the crate: `demo::fx::wave_glyphs` gives the
place and colour of each letter of a wavy scroller, and you draw them with your own font.

Conventions: y up, the camera looks along +z, a face is visible when its normal points to -z. The unit is **not to
scale** (details are enlarged to read on a 320x170 screen). `docs/hardware.md` records what the model is based on, the
slider and port facts, and what is not modelled yet.

`cargo run --release --example preview -- out.ppm` renders the picture above.

## The scenes

![scenes](docs/scenes.png)

Left to right, top to bottom: **tesseract** (a 4D hypercube turning, as a wireframe), **oscilloscope** (the real waveform
of a track at the current time, steadied like a scope's trigger), **waveform floor** (perspective lines that ripple
with the sound), **twist scroller** (a strip of text drawn by you, twisting as it scrolls), **tunnel** (a checkerboard
rushing at you, from tables worked out once), **rings** (a flight down a corridor of rings and turning gates, ray-marched
at low resolution) and an **iris** transition over the tunnel. There are also **fade**, **wipe** and **crossfade**, and
the Menger-sponge **fractal**. Cost on this PC for a 320x170 frame: from 0.02 ms (tesseract, scope, twist) to 1.7 ms
(rings); about ten times that on a CM0. `cargo run --release --example scenes -- out.ppm` renders the sheet and prints
the costs.

Every effect takes the clock `t`, so it is easy to put them on a `Timeline` and cut between them on the bars, with the
chiptune playing along.

**Starfield** (`demo::starfield`: stars coming at you, the near ones streaking) and **bouncing cubes**
(`demo::bounce`: cubes that bounce once per beat on a gridded floor, squashing on contact, with their shadows) take
their colours from the caller.

## Using it from another project

    [dependencies]
    zerostack-cardputer3d = { git = "https://github.com/sukoshi1507/zerostack-cardputer3d", tag = "v0.3.0" }

Use a git dependency (pinned by tag) rather than a path outside your repository, so that others can clone and build.
It cross-compiles statically for the device (`aarch64-unknown-linux-gnu`) like the other ZeroStack apps. A dynamically linked build made with a newer glibc than the device's may fail to start
because of `atan2f` (used by the tunnel): link statically, or define `atan2f` yourself.

## Keeping the picture stable

Other apps draw this model, so a change to it is a visible change for all of them. A test fingerprints the rendered
unit; when you change the model on purpose, update the fingerprints and say so in the changelog.

## Inspirations

[intro-rs](https://github.com/notdanilo/intro-rs) (procedural sound and picture driven by a clock) and
[intrusion](https://github.com/lnqs/intrusion) (a ray-marched fractal coloured by its step count, a key-framed camera,
a story told in a console), and the scenes of the [Karnage demo](https://github.com/Na1w/karnage-demo) (tesseract,
oscilloscope, twist scroller, ring corridor, staged text, transitions: a GPU demo, so these are CPU re-imaginings). The
ideas are theirs; no code was taken from any of them (the Karnage repository carries no licence). The Menger sponge replaces
intrusion's mandelbox, whose distance estimate is too rough at the few iterations a small CPU allows.

## License

MIT. The reference photos of the unit are the maker's and are not included.
