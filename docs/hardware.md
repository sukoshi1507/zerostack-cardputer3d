# The CardputerZero: what the model is based on

Facts collected on 2026-11-28 from the maker's renders and from the unit itself, for the model in `src/cardputer.rs`.

## The photos

The maker's renders (M5Stack product pages and videos) were the reference. They are the maker's images and are **not in this repository**.

## What was established

- **Top surface** (landscape, screen toward the back): the logo plate at the left (CARDPUTER ZERO, ESC HOME), the screen
  left of centre, then the plate at the right with the red **POWER switch** (and "ON"), "**USB C2**" with a connector
  icon, "**5V ONLY CHG** ←", LOCK / TAB; below, four rows of ten keys.
- **Ports edge (the left end)**, from the light shell down: a USB-C on the hub side, the blue USB-A, and just above the
  USB-A a **horizontal slider in a slot**; under the ports the sticker; at its right the BOOT button and two lights
  (USB-SW mode, SYS status); then the RJ45.
- **The slider** (owner-confirmed): sliding it **toward the screen side**, the "USB (CM0)" mark on the sticker, is SLAVE (the unit
  can act as a USB drive); the other end, "HUB", is HOST. The legend in photo 01 shows "USB Hub Enabled" with the knob on
  the HUB side.
- **Modes** (owner's text from the maker): in HOST the internal hub feeds the side host connectors (USB-A), the wired
  network and the upper USB connection (USB-C1). In SLAVE that hub is disconnected: the connection to the computer
  uses **USB-C2**, and everything that depends on the hub is unavailable. The system cannot read the slider's position
  (it is mechanical): on the unit the on-board hub and the Ethernet chip stay listed in the USB tree either way.
- **Right end**: from the front to the back, HDMI, the audio jack, the 4-pin header, then **USB-C C2** in the back
  corner by the POWER switch. C2 is the data link to the computer in SLAVE, and it also charges at 5V.
- **Back edge**: microSD, GPIO header, two round holes. **Front edge**: vents and a slot.

## Where the model lives

`src/cardputer.rs`: `Cardputer` (the unit lying flat: top and right end always, the back and front long edges on
request), `ports_edge` (the ports edge face on, with the animated slider), `back_edge`, `front_edge`, `device_top`.
Conventions: y up, the camera looks along +z, faces that point to -z face the camera. Units are arbitrary and the unit
is **not to scale** (details are enlarged so they read on a 320x170 screen): the body is about 3.4 x 2.3 units and 0.5
thick. Detail "decals" stuck on a big face are sorted with a depth bias (`Scene::bias`) so they paint after it.

## Not modelled yet

The left end as a part of the body (it exists only as the face-on `ports_edge` poster), the BOOT button and the two
lights, the underside, the Cap-Bus. The back and front edges are approximations, each read off one render.

## Open points

- Which USB-C is which on the ports edge (C1 is the hub side; confirm) and the exact position of the lights.
- Real dimensions of the body.
