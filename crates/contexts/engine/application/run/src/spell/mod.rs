// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling: where the engine's own words meet the published language, and the function of each question that a face asks.

mod profile;
mod refused;

#[cfg(test)]
mod tests;

pub use profile::profile;
pub use refused::Refused;
