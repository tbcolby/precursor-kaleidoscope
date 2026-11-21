//! Kaleidoscope patterns with no Xous dependencies.
//!
//! * [`mirror`]: wedge seed generation and dihedral (rotate + mirror) symmetry.
//! * [`model`]: menu / viewer / gallery state machine driven by decoded keys.

pub mod mirror;
pub mod model;

pub use model::{Model, Outcome, Screen};
