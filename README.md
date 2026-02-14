# Kaleidoscope

A symmetry-based pattern generator for the [Precursor](https://precursor.dev) handheld, creating kaleidoscope patterns with N-fold rotational and mirror symmetry on the 336×536 monochrome 1-bit display.

## Features

- **Configurable symmetry** — 3 to 16-fold rotational + mirror symmetry
- **Adjustable complexity** — 3 to 40 seed shapes per pattern
- **Deterministic seeds** — Reproducible patterns from seed values
- **Hardware TRNG** — Random pattern generation using Precursor's true random number generator
- **10 built-in presets** — Snowflake, Crystal, Mandala, and more

## Controls

| Key | Action |
|-----|--------|
| Up/Down | Navigate menu / browse gallery |
| Left/Right | Adjust folds, shapes, seed |
| Enter | Generate / select preset |
| Left/Menu | Return to menu |
| Menu | Quit from main menu |

## Architecture

- `mirror.rs` — Seed generation (LCG PRNG), rotation/mirror math, N-fold kaleidoscope transform
- `app.rs` — 3-state machine (Menu → Viewing → Gallery), 10 presets, TRNG seed integration
- `ui.rs` — Menu, segment rendering with clipping, scrollable gallery
- `main.rs` — Xous event loop with TRNG

## How It Works

1. Generate random line segments in one angular sector (seed shapes)
2. For each sector (N total), rotate the seed shapes
3. Mirror each rotated copy across the sector bisector
4. Result: N-fold dihedral symmetry — like looking through a kaleidoscope

---

## Development

This app was developed using the methodology described in [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit) — an LLM-assisted approach to Precursor app development on macOS ARM64.

---

## Author

Made by Tyler Colby — [Colby's Data Movers, LLC](https://colbysdatamovers.com)

Contact: [tyler@colbysdatamovers.com](mailto:tyler@colbysdatamovers.com) | [GitHub Issues](https://github.com/tbcolby/precursor-kaleidoscope/issues)

---

## License

Licensed under the Apache License, Version 2.0.

See [LICENSE](LICENSE) for the full text.
