// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling: where the engine's own words meet the published language, and the function of each question that a face asks: `profile`, `why`, `reach`, `dependents` and `check`.

mod compatible;
mod native;
mod profile;
mod question;
mod refused;

#[cfg(test)]
mod tests;

pub use compatible::check;
pub use native::{Native, native};
pub use profile::profile;
pub use question::{Answered, dependents, reach, why};
pub use refused::Refused;
