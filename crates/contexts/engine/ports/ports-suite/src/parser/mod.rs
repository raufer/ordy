// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every adapter of a parser must do: `checks.rs` holds the check of
//! what it reads, `stack.rs` the check of the stack that it states, and
//! `planted.rs` the parser that lies, which the checks' own tests hold it
//! to.

mod checks;
mod stack;

#[cfg(test)]
mod planted;
#[cfg(test)]
mod tests;

pub use checks::assert_reads_by_content;
pub use stack::assert_states_the_stack_it_parses_on;
