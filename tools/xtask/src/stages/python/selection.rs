// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change's tests are in the Python member: the test files that
//! mirror the source files it touches.
//!
//! The source file `src/importa/<folders>/<name>.py` is mirrored by the test
//! file `tests/<folders>/test_<name>.py`. A change to a source file runs its
//! mirror, and a change to a test file under `tests/` runs that file. Any
//! other file under the member's folder runs every test: the project and
//! its lock file, a `conftest.py` and a package's `__init__.py`, which every
//! test reads, and a source file that no test file mirrors. So does a file
//! of the extension module's crate or of the workspace's build, since every
//! test loads that module, and the tool's manifest, which pins the builder
//! of the wheel; and so does a changed set that cannot be read: more than a
//! change needs, never less.
//!
//! A test file that reads a source file other than the one it mirrors is
//! not chosen by a change to that file: the run that judges everything,
//! `verify --all`, runs it.

use std::collections::BTreeSet;

use crate::changed::Change;
use crate::stages::python::MEMBER;
use crate::stages::quoted;

/// The folder of the package's source files, from the member's folder.
pub const SOURCE: &str = "src/importa/";

/// The folder of the test files, from the member's folder.
pub const TESTS: &str = "tests/";

/// The folder of the extension module's crate, from the root.
pub const EXTENSION: &str = "crates/hosts/pymodule/";

/// The tool's manifest, from the root, which holds the pin of maturin, the
/// wheel's builder.
pub const PINS: &str = "tools/xtask/Cargo.toml";

/// The files outside the member and outside the extension module's crate
/// for which the member's tests run: those that every crate's build reads,
/// and with them the map, the licence texts and the notice with the copies
/// that the wheel carries, and the two projects that build the wheels.
pub const WAKING: [&str; 20] = [
    "Cargo.toml",
    "Cargo.lock",
    ".cargo/config.toml",
    ".cargo/config",
    "rust-toolchain.toml",
    "rust-toolchain",
    "clippy.toml",
    ".clippy.toml",
    "rustfmt.toml",
    ".rustfmt.toml",
    ".config/nextest.toml",
    "crates/map.toml",
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "NOTICE",
    "python/LICENSE-APACHE",
    "python/LICENSE-MIT",
    "python/NOTICE",
    "pyproject.toml",
    "python/pyproject.toml",
];

/// Returns whether the wheel that the tests run against may differ for a
/// change to the file at `path`, from the root: a file of the extension
/// module's crate, a file of [`WAKING`], or the manifest that pins the
/// wheel's builder.
#[must_use]
pub fn built_from(path: &str) -> bool {
    path.starts_with(EXTENSION) || WAKING.contains(&path) || path == PINS
}

/// Names the tests that a run of the member's suite is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    /// Every test of the member; the text says why, as a sentence.
    Every(String),
    /// These test files, from the member's folder, sorted, each once.
    Files(Vec<String>),
}

impl Chosen {
    /// Returns the sentence that the stage's note adds: what ran, and why.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Every(why) => format!("It ran every test of `{MEMBER}/`: {why}"),
            Self::Files(files) => format!(
                "It ran {}: each is a test file that the change touches, or the mirror of a source file that it touches.",
                quoted(files)
            ),
        }
    }
}

/// Returns the test file that mirrors the source file at `source`, both
/// from the member's folder; none for a file that is no module of the
/// package, and for a package's `__init__.py`.
#[must_use]
pub fn mirror(source: &str) -> Option<String> {
    let inner = source.strip_prefix(SOURCE)?.strip_suffix(".py")?;
    let (folders, name) = inner
        .rsplit_once('/')
        .map_or(("", inner), |(folders, name)| (folders, name));
    if name.is_empty() || name == "__init__" {
        return None;
    }
    let folders = if folders.is_empty() {
        String::new()
    } else {
        format!("{folders}/")
    };
    Some(format!("{TESTS}{folders}test_{name}.py"))
}

/// Returns the tests that `change` asks of the member, whose test files
/// are `held`, each from the member's folder.
#[must_use]
pub fn chosen(change: &Change, held: &[String]) -> Chosen {
    let paths = match change {
        Change::Unknown(_) => return Chosen::Every("the changed set is unknown.".to_owned()),
        Change::Known { paths, .. } => paths,
    };
    let holds = |file: &str| held.iter().any(|one| one == file);
    let mut files = BTreeSet::new();
    for changed in paths {
        let Some(inner) = changed.path.strip_prefix(&format!("{MEMBER}/")) else {
            if built_from(&changed.path) {
                let what = if changed.path == PINS {
                    "which holds the pin of maturin, the wheel's builder"
                } else {
                    "a file of the extension module's crate or of the workspace's build"
                };
                return Chosen::Every(format!("the change touches `{}`, {what}.", changed.path));
            }
            continue;
        };
        if inner.starts_with(TESTS) && holds(inner) {
            files.insert(inner.to_owned());
            continue;
        }
        match mirror(inner) {
            Some(test) if holds(&test) => {
                files.insert(test);
            }
            Some(_) | None => {
                return Chosen::Every(format!(
                    "the change touches `{}`, which is no test file under `{TESTS}` and which no test file mirrors.",
                    changed.path
                ));
            }
        }
    }
    if files.is_empty() {
        return Chosen::Every("the change touches no file of the member.".to_owned());
    }
    Chosen::Files(files.into_iter().collect())
}
