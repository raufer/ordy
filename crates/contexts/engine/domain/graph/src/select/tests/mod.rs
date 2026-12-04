// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a selector read and written, of its refusals, of sets and of the sets that it names, each against a statement of `docs/spec/selector.md`: `among.rs` the files that a path atom looks at, `asked.rs` the sets that selectors name on a graph, `parts.rs` a selector's parts and the sign of each place, `paths.rs` what a path, a glob and a dotted name stand for, `reading.rs` the selectors that texts write and their canonical forms, `refusals.rs` each refusal, its byte and its text, and `sets.rs` the sets.

mod among;
mod asked;
mod parts;
mod paths;
mod reading;
mod refusals;
mod sets;
