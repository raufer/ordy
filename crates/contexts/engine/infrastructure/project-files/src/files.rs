// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a project's file, as the engine asks for one.

use ports::{Beside, Projects, Reading};

use crate::layout::stated;
use crate::value::read;

/// Reads a project's `pyproject.toml` into what it states of its roots, by the keys of its build backend (1.23 to 1.31 of `docs/spec/graph.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectFiles;

impl Projects for ProjectFiles {
    fn reading(&self, folder: &str, file: &[u8], paths: &[String], beside: &[Beside]) -> Reading {
        match read(file) {
            Ok(table) => stated(folder, &table, paths, beside),
            Err(why) => Reading::Invalid(why),
        }
    }
}
