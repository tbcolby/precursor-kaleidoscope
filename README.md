# precursor-kaleidoscope

A kaleidoscope for [Precursor](https://precursor.dev). It opens on today's pattern, filling the screen and turning slowly. Shake it, turn it by hand, change the mirrors, or type a number: every number has its own pattern, the same on every device, so a birthday or a phone number has one too.

## How it works

- Between the mirrors lie 3 to 24 pieces of glass: triangles, squares, kites, slivers, discs, half discs, stars and petals. Each drifts round the middle, swings in and out and spins, at its own pace. Where they are follows from the number and the time alone.
- **Mirrors.** Two mirrors make a star with 3 to 16 points: every piece is drawn turned and mirrored, 6 to 32 times. Closed tubes of three or four mirrors (M) mirror each other as well, so the pattern repeats for ever.
- **Parity.** A dot is dark where an odd number of pieces cover it, so overlapping glass turns light again. Each edge flips one bit in every row it crosses, and one sweep along the rows fills all the shapes together. Some pieces are tinted with fine lines.
- Points are in 1/16 pixels, and all arithmetic is integer.
- Only pixels that changed are painted. In the emulator a frame takes about 200 ms of work, a completely new pattern about 300.
- The words along the bottom go after 40 frames without a key. After 3,000 frames the glass comes to rest to save the battery; any key wakes it.
- The pump runs only while the app is in front and the glass moves.

## Keys

| Screen | Keys |
|---|---|
| Looking inside | Space, R or F1 shake (a random number), Up/Down more or fewer points (or other closed mirrors), Left/Right turn by hand, Enter hold still or let go, M closed mirrors, `,` and `.` fewer or more pieces, digits and Enter for a number, Backspace or F4 the shelf |
| Shelf | Arrows choose, Enter or Space look inside, Backspace or F4 leave |

The menu key (centre of the D-pad) is consumed by Xous and never reaches the app.

## Storage

None. A pattern worth keeping is kept by writing down its number.

## Randomness

Shaking takes a number from the TRNG. It decides what is drawn and nothing else.

## Limitations

- Not tested on a real device. Checked with the Xous image in an emulator, clippy, lint and host tests; `capture.py` has not been run.
- Changing the points or the pieces keeps the number, so a number alone brings back only the pattern it started as.
- If the clock isn't set, it opens on Snowflake.

## Building

```bash
bin/integrate --xous-root ~/xous-core --grade ~/Dev/precursor/precursor-kaleidoscope
```

Host tests alone: `cd core && cargo test`.

## Layout

```
core/src/raster.rs  one-bit picture filled by parity
core/src/glass.rs   pieces, how they tumble, mirrors
core/src/model.rs   numbers, shelf, keys, when to rest
core/src/tests.rs   parity, mirror symmetry, full screens, smooth motion, keys
src/main.rs, app.rs GAM registration, pump control, drawing
capture.py          Renode capture sequence (not yet run)
```

## Author

Made by Tyler Colby, [Colby's Data Movers, LLC](https://colbysdatamovers.com). Apache-2.0, see [LICENSE](LICENSE).
