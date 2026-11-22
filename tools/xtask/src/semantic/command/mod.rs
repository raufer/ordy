// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command `cargo xtask semantic`: what it is asked, whether a finding
//! fails its run ([`Mode`]), what a run found before it is printed
//! ([`Judged`]), and the run that prints it and gives the exit
//! ([`command`]).

mod judged;
mod mode;
mod run;

pub use judged::{Judged, OWN};
pub use mode::{Mode, VARIABLE};
pub use run::{Asking, command};
