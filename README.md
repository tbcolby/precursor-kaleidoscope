# Kaleidoscope

A kaleidoscope pattern generator for the [Precursor](https://precursor.dev) handheld: random pieces of glass in one wedge, repeated with N-fold rotation and mirror symmetry on the 1-bit display.

Version 0.2. Not yet run on Renode or hardware: `capture.py` is written but unrun.

## Features

- 3 to 16 folds. Pieces are drawn inside half a sector (the wedge between two neighbouring mirror axes), and the dihedral group then fills the circle: `folds` rotations, each also applied to the mirror image. Angles come from `fixed::step_angle`, so there is no seam for any fold count.
- 3 to 40 pieces: kites (some shaded), petals and splinters, most of them standing on a mirror so that the reflection closes them up. Two reach the rim, so every pattern fills its circle. The pattern is deterministic for a given numeric seed (`entropy::SimRng`), so a pattern can be reproduced from its folds, pieces and number.
- The menu and the gallery show the pattern, small, as you change it.
- Shake it: the pattern number comes from the hardware TRNG, fetched only when you ask (menu entry, or Space or R in the viewer).
- Ten presets in a gallery (Snowflake, Crystal, Mandala, Butterfly, Star Burst, Web, Cathedral, Quilt, Frost, Chaos).
- In the viewer, Up/Down change the fold count, Left/Right step to the next pattern number and Space shakes up a new one, without going back to the menu.
- Sized to the canvas and drawn as batched line segments clipped to the content area.

## Keys

Every screen leaves with Backspace or F4 (the `∴` menu key belongs to the OS).

| Screen | Keys |
|--------|------|
| Menu | Up/Down choose a field, Left/Right change folds, pieces or pattern, Enter on a number or Look inside shows it, Enter on Shake it / Gallery, Backspace/F4 leave the app |
| Pattern | Up/Down folds, Left/Right next pattern, Space, R or F1 shake, Enter/Backspace/F4 back to the menu |
| Gallery | Up/Down choose (wraps round), Enter show, Left/Backspace/F4 back |

## Storage

Nothing is saved.

## Layout

```
core/          kaleidoscope-core: wedge seeds, rotate + mirror symmetry, state machine (14 tests)
src/main.rs    registration and message routing (no pump: nothing animates)
src/app.rs     keys -> core, TRNG seed on request, drawing
```

Building: `bin/integrate --xous-root <xous-core> --grade <this repo>` from [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit). Host tests: `cd core && cargo test`. Manifest: `manifest-fragment.json`, key `kaleidoscope` (GAM app name `gam::APP_NAME_KALEIDOSCOPE`).

## Fixed in the December 2026 playtest

- Patterns were loose sticks that never joined up, often leaving the outer part of the circle or one side empty. Pieces now stand on the mirrors and close into shapes; a test checks 240 patterns reach the rim.
- Patterns with an odd number of folds lay on their side; a mirror now stands upright.

## Fixed from the 0.1 audit

- The shared sine returned 0 at 0 and 90 degrees, so 85 of 144 segments of the default Snowflake collapsed to the centre point. Rotation uses `fixed::rotate` (tested against f64); a test requires almost no collapsed segments in the default pattern.
- Seed angles always spanned 0..45 degrees for any fold count: they now span exactly half a sector (tested for every fold count from 3 to 16 with measured angles).
- `sector = 1024 / folds` truncated, leaving up to a 1.4 degree seam: tested step angles are even and close exactly at a full turn for 3 to 16 folds.
- Symmetry tests: the point set is invariant under rotation by one sector and under the mirror, with only 3 px of rounding tolerance.
- The mirrored copy was passed through a rotation by 0: removed.
- A TRNG request on every key press: the TRNG is read only when Random is chosen.
- Segments with one end off screen were dropped: they are clipped.
- Apple PUA arrows, `∴` as quit, `terminate_process`, `UxType::Chat`, hard-coded 336x536 layout: replaced by appkit keys, `relinquish_focus`, a framebuffer app sized from the canvas.
- The viewer could only exit; it now changes folds and seed in place.

## Limitations

- All segments are drawn 1 px wide; at 40 pieces and 16 folds that is up to about 8,000 short segments, which will take a moment on a device. The gallery patterns have 300 to 2,500.
- Presets use the numeric seed of the original app, but the generator changed, so presets look different from earlier versions.

## Author

Made by Tyler Colby, [Colby's Data Movers, LLC](https://colbysdatamovers.com). Apache-2.0, see [LICENSE](LICENSE).
