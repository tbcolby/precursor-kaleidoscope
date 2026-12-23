//! A kaleidoscope with no Xous dependencies.
//!
//! * [`raster`]: a one-bit picture filled by parity.
//! * [`glass`]: the pieces, how they tumble, and the mirrors.
//! * [`model`]: which pattern is shown, and what the keys do.

pub mod calm;
pub mod glass;
pub mod model;
pub mod raster;

#[cfg(test)]
mod tests;
