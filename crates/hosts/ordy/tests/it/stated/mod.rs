// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cases of `docs/spec/cases/` whose second layer the program runs: `case.rs`, how a case is read and made; and `impacted.rs`, the tests that a change can reach, asked of repositories that `git` made, the case of a selection among them.

mod case;
mod impacted;

pub(crate) use case::{answered, at, block, made, tables, text};
