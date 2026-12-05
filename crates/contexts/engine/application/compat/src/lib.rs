// SPDX-License-Identifier: MIT OR Apache-2.0
//! The compatible reading: import-linter 2.15's contracts, read from the file that it reads, translated into native rules and judged on the graph, and answered in import-linter's terms (`docs/spec/compat.md`).
//!
//! `ini/` reads an INI file as Python's `configparser` does; `options.rs`
//! takes the session's and each contract's options from it, or from a
//! `pyproject.toml`'s table; `fields.rs` and `contract.rs` make each
//! contract as import-linter does; `modules.rs` names the graph's files by
//! their modules; `ignores.rs` reads ignored imports into a cut;
//! `translate/` reads each contract into rules; `nominate.rs` ports grimp's
//! nomination of the imports that break cycles; `check.rs` judges them all,
//! and `report.rs` holds the answer.

mod check;
mod contract;
mod fields;
mod ignores;
mod ini;
mod modules;
mod nominate;
mod options;
mod report;
mod translate;

use graph::{Graph, Role};
use ports::Tool;

pub use contract::slug;
pub use nominate::Nominated;
pub use options::Options;
pub use report::{Checked, Pair, Report, Verdict};

use contract::{Contract, made};
use ini::Ini;
use modules::Modules;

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

/// Returns the contracts of `options` checked on `graph`.
///
/// # Errors
///
/// Why no contract is checked, as import-linter stops: no root package
/// named, or one that the codebase does not hold.
pub fn check<R: Role>(graph: &Graph<'_, R>, options: &Options) -> Result<Report, String> {
    let modules = Modules::of(graph);
    let external = options.says("include_external_packages");
    let excluded = options.says("exclude_type_checking_imports");
    let session = translate::Session::of(&modules, options.roots(), (external, excluded))?;
    let custom = options.custom();
    let contracts: Vec<Contract> = options
        .contracts
        .iter()
        .map(|declared| made(declared, &custom))
        .collect();
    Ok(check::checked(&modules, &session, &contracts))
}
