// SPDX-License-Identifier: MIT OR Apache-2.0
//! The file that may hold a repository's contracts, as it was read, and the options read from it (2.1 to 2.6 and 2.9 of `docs/spec/compat.md`).

use ports::Tool;

use crate::ini::Ini;
use crate::options::Options;

/// The files that import-linter reads its contracts from, in the order it
/// looks for them in a folder: the first that holds its section is read.
pub const FILES: [&str; 3] = ["setup.cfg", ".importlinter", "pyproject.toml"];

/// A file that may hold the contracts, as it was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Given {
    /// An INI file's text.
    Ini(String),
    /// A `pyproject.toml`'s table `[tool.importlinter]`, none where it has
    /// none.
    Toml(Option<Tool>),
}

/// Returns the options that `given` holds, none where it holds no section
/// or table of import-linter's.
///
/// # Errors
///
/// Why the file is refused, as Python's `configparser` refuses it.
pub fn options(given: &Given) -> Result<Option<Options>, String> {
    match given {
        Given::Ini(text) => {
            let ini = Ini::read(text).map_err(|unread| unread.0)?;
            Options::of_ini(&ini).map_err(|unread| unread.0)
        }
        Given::Toml(tool) => Ok(tool.as_ref().and_then(Options::of_toml)),
    }
}
