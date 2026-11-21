# Kaleidoscope: agent notes

- Package `kaleidoscope`; GAM app name `gam::APP_NAME_KALEIDOSCOPE` (manifest key `kaleidoscope`, context name "Kaleidoscope"); xous-names server `_Kaleidoscope_`.
- `core/` (`kaleidoscope-core`) holds wedge seed generation (`SimRng`), `kaleidoscope` (rotate + mirror, `fixed::step_angle`) and the menu/viewer/gallery `Model`, with no Xous dependencies. Run `cd core && cargo test`.
- Never add a local sine table: trig is `precursor_appkit_core::fixed`.
- `src/` is the shell: `UxType::Framebuffer`, raw keys, no pump, TRNG read only when a random seed is requested, drawing with `Screen::lines`.
- Gate: `xous-dev-toolkit/bin/integrate --xous-root <tree> --grade <repo>`.
