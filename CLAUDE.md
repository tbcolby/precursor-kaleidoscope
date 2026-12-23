# Kaleidoscope: agent notes

- Package `kaleidoscope`; GAM app name `gam::APP_NAME_KALEIDOSCOPE` (manifest key `kaleidoscope`, context name "Kaleidoscope"); xous-names server `_Kaleidoscope_`.
- `core/` (`kaleidoscope-core`) holds the parity `Raster`, the pieces and mirrors (`Glass`, a pure function of number and time) and the `Model`, with no Xous dependencies. Run `cd core && cargo test`.
- Never add a local sine table: trig is `precursor_appkit_core::fixed`.
- `src/` is the shell: `UxType::Framebuffer`, raw keys, a pump while the glass moves, TRNG read only for a shake, drawing with `Screen::fill_rects` from the raster's runs.
- `Pattern::of(number)` must keep giving the same pattern: people write numbers down.
- Gate: `xous-dev-toolkit/bin/integrate --xous-root <tree> --grade <repo>`.
