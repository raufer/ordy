// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that a parser states the stack that it reads a file on, so
//! that a caller that reads files on threads of its own gives each that
//! stack. It panics where the parser fails it, and its doc lists what it
//! checks, which a test that calls it lists as its outcomes.

use ports::Parser;

/// Asserts that `parser` states, as the stack that its reading of a file
/// takes, `parses_on`: the bytes of the stack of the thread that the
/// adapter reads a file on, which only its own test can name. It checks
/// that:
///
/// - the parser states the stack that it parses a file on.
///
/// # Panics
///
/// Where the parser fails it.
pub fn assert_states_the_stack_it_parses_on(parser: &impl Parser, parses_on: usize) {
    assert_eq!(
        parser.stack(),
        parses_on,
        "the parser states the stack that it parses a file on"
    );
}
