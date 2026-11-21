// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change affects in the Rust workspace: which crates, and so which
//! tests.
//!
//! A changed file belongs to the crate whose manifest's folder is the longest
//! that holds it: the crate's `src/`, `tests/`, `examples/` and `benches/`,
//! its manifest, its build script, and any other file under that folder. A
//! change to a file of a crate affects the crate, and so every test of the
//! crate: its unit tests, its integration test binaries and its doc tests.
//! No part of a crate's tests is chosen by the changed file's name: a test
//! under `tests/`, or in a `tests.rs` that a folder's files share, reads
//! source that its name does not say.
//!
//! A file that the workspace's build reads ([`WORKSPACE_FILES`]) affects every
//! crate, as does a changed set that cannot be read. So does this tool's
//! configuration of nextest ([`NEXTEST_CONFIG`]): it lies in a crate's folder,
//! and every crate's tests run under it. A file that belongs to no crate and
//! that the build does not read affects none. A crate that depends on an
//! affected one is not affected: `crate::stages::standard` says whose it is.

use std::path::Path;

use crate::changed::Change;
use crate::context::{Context, Package};

/// The files outside every crate that every crate's build or tests read.
pub const WORKSPACE_FILES: [&str; 20] = [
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
    // The map, which this tool's tests embed.
    "crates/map.toml",
    // The two licence texts and the notice, and the copies of them that the
    // Python package's wheel carries: this tool's tests embed each, and hold
    // each copy to its original.
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "NOTICE",
    "python/LICENSE-APACHE",
    "python/LICENSE-MIT",
    "python/NOTICE",
    // The two projects that build the wheels: this tool's tests embed each,
    // and hold maturin's pin inside the range that it gives its build
    // system.
    "pyproject.toml",
    "python/pyproject.toml",
];

/// The name of nextest's configuration in this tool's folder, which holds the
/// profile that every crate's tests run under.
pub const NEXTEST_CONFIG: &str = "nextest.toml";

/// Names what a change affects in the Rust workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scope {
    /// No crate.
    Nothing,
    /// Every crate, and every test.
    Workspace,
    /// These crates, by name, and every test of each: in the order of the
    /// changed set, each crate once.
    Crates(Vec<String>),
}

/// Returns what the context's change affects in the Rust workspace.
#[must_use]
pub fn scope(context: &Context) -> Scope {
    let paths = match &context.change {
        Change::Unknown(_) => return Scope::Workspace,
        Change::Known { paths, .. } => paths,
    };
    if paths
        .iter()
        .any(|changed| read_by_every_crate(context, &changed.path))
    {
        return Scope::Workspace;
    }
    let mut crates: Vec<String> = Vec::new();
    for changed in paths {
        let Some(package) = owner(&context.packages, &changed.path) else {
            continue;
        };
        if !crates.contains(&package.name) {
            crates.push(package.name.clone());
        }
    }
    if crates.is_empty() {
        Scope::Nothing
    } else {
        Scope::Crates(crates)
    }
}

/// Whether every crate's build or tests read `path`: a file of
/// [`WORKSPACE_FILES`], or this tool's configuration of nextest.
fn read_by_every_crate(context: &Context, path: &str) -> bool {
    WORKSPACE_FILES.contains(&path)
        || Path::new(path) == Path::new(&context.home).join(NEXTEST_CONFIG)
}

/// The crate that `path` belongs to: the one whose manifest's folder is the
/// longest that holds it.
fn owner<'a>(packages: &'a [Package], path: &str) -> Option<&'a Package> {
    packages
        .iter()
        .filter_map(|package| {
            let folder = package.manifest.strip_suffix("Cargo.toml")?;
            path.starts_with(folder).then_some((package, folder.len()))
        })
        .max_by_key(|(_, length)| *length)
        .map(|(package, _)| package)
}

/// Returns cargo's arguments that choose the affected crates: `whole` for the
/// workspace, else `-p` for each crate. A test stage given them runs every
/// test of each crate they choose.
#[must_use]
pub fn packages(scope: &Scope, whole: &str) -> Vec<String> {
    match scope {
        Scope::Nothing => Vec::new(),
        Scope::Workspace => vec![whole.to_owned()],
        Scope::Crates(crates) => crates
            .iter()
            .flat_map(|name| ["-p".to_owned(), name.clone()])
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Scope, packages, scope};
    use crate::changed::{Change, Changed};
    use crate::context::{Context, Package};
    use std::path::PathBuf;

    /// A workspace of the tool, two crates whose folders begin alike,
    /// `crates/graph` and `crates/graphs`, and `inner`, a crate in the folder
    /// of `graph`, with `paths` changed, each with whether the change deletes
    /// it.
    fn context(paths: &[(&str, bool)]) -> Context {
        let package = |name: &str, manifest: &str| Package {
            name: name.to_owned(),
            manifest: manifest.to_owned(),
        };
        Context {
            root: PathBuf::from("/r"),
            target: PathBuf::from("/r/target"),
            cargo: "cargo".to_owned(),
            packages: vec![
                package("xtask", "tools/xtask/Cargo.toml"),
                package("graph", "crates/graph/Cargo.toml"),
                package("inner", "crates/graph/inner/Cargo.toml"),
                package("graphs", "crates/graphs/Cargo.toml"),
            ],
            pins: Vec::new(),
            home: "tools/xtask".to_owned(),
            change: Change::Known {
                base: "main".to_owned(),
                from: "abc".to_owned(),
                paths: paths
                    .iter()
                    .map(|(path, deleted)| Changed {
                        path: (*path).to_owned(),
                        deleted: *deleted,
                    })
                    .collect(),
            },
            measured: None,
        }
    }

    fn crates(names: &[&str]) -> Scope {
        Scope::Crates(names.iter().map(|name| (*name).to_owned()).collect())
    }

    /// Any file of a crate affects the crate, and so every test of it.
    ///
    /// Scenario: each kind of file under the folder of `xtask` is the one
    /// changed path: the crate's root, a source file in a folder, the
    /// folder's shared tests, a deleted source file, a file under `tests/`,
    /// a recorded case, an example, a bench, the manifest, a build script
    /// and a document.
    ///
    /// Expected behavior:
    /// - each affects `xtask` alone;
    /// - cargo is given `-p xtask`, with no narrower choice.
    #[test]
    fn any_file_of_a_crate_affects_the_crate() {
        for (path, deleted) in [
            ("tools/xtask/src/lib.rs", false),
            ("tools/xtask/src/stages/format.rs", false),
            ("tools/xtask/src/stages/tests.rs", false),
            ("tools/xtask/src/old/gone.rs", true),
            ("tools/xtask/tests/verify/selection.rs", false),
            ("tools/xtask/tests/verify/cases/planted.txt", false),
            ("tools/xtask/examples/schemas.rs", false),
            ("tools/xtask/benches/read.rs", false),
            ("tools/xtask/Cargo.toml", false),
            ("tools/xtask/build.rs", false),
            ("tools/xtask/ORIGIN.md", false),
        ] {
            let scope = scope(&context(&[(path, deleted)]));

            assert_eq!(scope, crates(&["xtask"]), "{path}");
            assert_eq!(packages(&scope, "--workspace"), ["-p", "xtask"], "{path}");
        }
    }

    /// A change to some crates affects each once, and no other crate.
    ///
    /// Scenario: two files of `graphs`, one of `xtask` and a document outside
    /// every crate change; `graph`, whose folder's name begins that of
    /// `graphs`, does not.
    ///
    /// Expected behavior:
    /// - `graphs` and `xtask` are affected, in the order of the changed set;
    /// - `graph` is not, and cargo is given no `-p graph`.
    #[test]
    fn a_change_to_some_crates_affects_each_once_and_no_other() {
        let scope = scope(&context(&[
            ("README.md", false),
            ("crates/graphs/src/lib.rs", false),
            ("crates/graphs/tests/walk.rs", false),
            ("tools/xtask/src/junit.rs", false),
        ]));

        assert_eq!(scope, crates(&["graphs", "xtask"]));
        assert_eq!(
            packages(&scope, "--workspace"),
            ["-p", "graphs", "-p", "xtask"]
        );
    }

    /// A file that two crates' folders hold belongs to the inner crate, and
    /// a path that only opens with a crate's folder belongs to neither.
    ///
    /// Scenario: `inner` lies in the folder of `graph`. A file of `inner`, a
    /// file of `graph` outside it, a file of `graph` whose name opens with
    /// `inner`, nextest's configuration in the folder of a crate that is not
    /// the tool, and three documents whose names open with a crate's folder
    /// are each the one changed path; then a file of each of the two crates
    /// change together.
    ///
    /// Expected behavior:
    /// - a file of `inner` affects `inner` alone, and a file of `graph`
    ///   outside it `graph` alone;
    /// - a document beside a crate's folder affects no crate;
    /// - the two files together affect `inner` and `graph`, each once.
    #[test]
    fn a_file_belongs_to_the_innermost_crate_whose_folder_holds_it() {
        for (path, owner) in [
            ("crates/graph/inner/src/lib.rs", Some("inner")),
            ("crates/graph/inner/Cargo.toml", Some("inner")),
            ("crates/graph/src/lib.rs", Some("graph")),
            ("crates/graph/innermost.rs", Some("graph")),
            ("crates/graph/nextest.toml", Some("graph")),
            ("crates/graph.md", None),
            ("crates/graphs.md", None),
            ("tools/xtask.md", None),
        ] {
            let expected = owner.map_or(Scope::Nothing, |name| crates(&[name]));

            assert_eq!(scope(&context(&[(path, false)])), expected, "{path}");
        }

        let both = scope(&context(&[
            ("crates/graph/inner/src/lib.rs", false),
            ("crates/graph/src/lib.rs", false),
        ]));

        assert_eq!(both, crates(&["inner", "graph"]));
    }

    /// A file of the workspace's build affects every crate.
    ///
    /// Scenario: each of the twenty files outside every crate that every
    /// crate's build or tests read, and the tool's configuration of nextest,
    /// which lies in the tool's folder, is changed beside one file of
    /// `graph`.
    ///
    /// Expected behavior:
    /// - the scope is the workspace, whatever else changed;
    /// - cargo is given the word for the whole workspace, and no `-p`.
    #[test]
    fn a_file_of_the_workspace_s_build_runs_everything() {
        for path in [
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
            "tools/xtask/nextest.toml",
        ] {
            let scope = scope(&context(&[
                (path, false),
                ("crates/graph/src/lib.rs", false),
            ]));

            assert_eq!(scope, Scope::Workspace, "{path}");
            assert_eq!(packages(&scope, "--workspace"), ["--workspace"]);
        }
    }

    /// A file that belongs to no crate, and that the build does not read,
    /// affects no crate.
    ///
    /// Scenario: two documents at the root and a workflow change, and no
    /// other file.
    ///
    /// Expected behavior:
    /// - the scope is nothing;
    /// - cargo is given no argument that chooses a crate.
    #[test]
    fn a_change_outside_every_crate_affects_no_crate() {
        let scope = scope(&context(&[
            ("README.md", false),
            ("AGENTS.md", false),
            (".github/workflows/ci.yml", false),
        ]));

        assert_eq!(scope, Scope::Nothing);
        assert_eq!(packages(&scope, "--workspace"), Vec::<String>::new());
    }

    /// A changed set that cannot be read affects every crate.
    ///
    /// Scenario: the changed set is unknown, as outside a git repository.
    ///
    /// Expected behavior:
    /// - the scope is the workspace: more than a change needs, never less.
    #[test]
    fn an_unknown_change_affects_the_whole_workspace() {
        let mut context = context(&[]);
        context.change = Change::Unknown("Not a repository.".to_owned());

        assert_eq!(scope(&context), Scope::Workspace);
    }
}
