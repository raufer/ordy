// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a project's file through its public surface: `suite.rs` holds it to the suite of the reader, and `model.rs` holds it equal to the reference model's reading on every file that a set of backends, keys, values and trees around them makes, `one_key.rs` on the files of one key, a test for each backend.

mod model;
mod one_key;
mod suite;
