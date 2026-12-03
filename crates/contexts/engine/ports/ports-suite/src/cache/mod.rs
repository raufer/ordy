// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every adapter of a cache must do: `kept.rs` holds the places,
//! files and facts that the checks keep, `checks.rs` the checks that every
//! cache passes, `disk.rs` those of a cache whose store can be damaged or
//! closed to writing, and `planted.rs` the caches that lie, which the
//! checks' own tests hold them to.

mod checks;
mod disk;
mod kept;

#[cfg(test)]
mod planted;
#[cfg(test)]
mod tests;

pub use checks::{
    assert_keeps_each_place_apart, assert_keeps_for_the_next_run, assert_keeps_from_threads,
};
pub use disk::{assert_reads_damage_as_nothing, assert_refuses_nothing_when_not_written};
pub use kept::EXTRACTOR;
