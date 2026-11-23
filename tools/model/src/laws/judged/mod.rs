// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of what a rule judges: what a file names, it reaches; a rule never judges a file outside its universe, a test file where it says nothing of tests and a file that its set leaves out where it names its universe; and a larger universe is stricter or looser as the rule's form says.

mod larger;
mod names;
mod universe;

pub use larger::a_larger_universe_is_stricter_or_looser_as_the_form_says;
#[cfg(test)]
pub(crate) use larger::held_with_both;
pub use names::what_a_file_names_it_reaches;
pub use universe::{
    a_rule_judges_no_file_outside_the_universe_that_it_names,
    a_rule_that_says_nothing_never_judges_a_test,
};
