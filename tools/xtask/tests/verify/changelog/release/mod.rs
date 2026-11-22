// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask release`, `CHANGE-003` and `CHANGE-004` over the fake
//! machine.
//!
//! `cases.rs` replays the cases recorded on one scratch git repository, a
//! copy of this tree less the row of the Python package, on which the real
//! command made a first release, was run again, then made a patch and a
//! minor, and was refused a number used twice; and on which the stage read
//! the first release as a change, the released tree as it was left, and a
//! release rewritten after it. A case of the command holds what the run
//! printed, what git and the two lock programs answered it, the files that
//! it read, and, after a section `did`, each file that it wrote and each
//! that it removed. What `cargo metadata` printed is not recorded:
//! [`described`] answers.
//!
//! What no recorded run reaches is on machines built by hand: in
//! `built.rs`, what a release writes and where; in `refused.rs`, what the
//! command refuses before it writes, and what a step that fails says; in
//! `held.rs`, the two lints in the stage; in `generated.rs`, the page as
//! `cargo xtask gen` writes it. `numbers.rs` holds the tree's own manifests
//! to the numbering that `docs/versioning.md` states.

mod built;
mod cases;
mod generated;
mod held;
mod numbers;
mod refused;

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use xtask::system::{Invocation, Output, RunError, System};

use crate::fake::{Fake, Run, exits, metadata};
use crate::upstream::{Recorded, recorded};

/// What `cargo metadata --no-deps` prints of a tree that holds the
/// workspace's crates: the clean machine's own description, with the
/// program, the extension module and the two crates that are no host beside
/// `xtask`. A stand-in that holds no manifest for one of them states no
/// number there.
fn described() -> String {
    metadata("0.13.6").replacen(
        "\"packages\":[",
        "\"packages\":[{\"name\":\"importa\",\"manifest_path\":\"/r/crates/hosts/importa/Cargo.toml\",\"dependencies\":[],\"targets\":[{\"name\":\"importa\",\"kind\":[\"bin\"]}]},{\"name\":\"importa-pymodule\",\"manifest_path\":\"/r/crates/hosts/pymodule/Cargo.toml\",\"dependencies\":[],\"targets\":[]},{\"name\":\"importa-cli\",\"manifest_path\":\"/r/crates/faces/cli/Cargo.toml\",\"dependencies\":[],\"targets\":[]},{\"name\":\"importa-formats\",\"manifest_path\":\"/r/crates/formats/Cargo.toml\",\"dependencies\":[],\"targets\":[]},",
        1,
    )
}

/// A machine that answers as a fake does, and keeps each file that it was
/// asked to write, with its text, and each that it was asked to remove, in
/// order.
struct Watched<'a> {
    fake: &'a Fake,
    wrote: Mutex<Vec<(String, String)>>,
    removed: Mutex<Vec<String>>,
}

impl<'a> Watched<'a> {
    /// A machine that answers as `fake` does.
    fn over(fake: &'a Fake) -> Self {
        Self {
            fake,
            wrote: Mutex::new(Vec::new()),
            removed: Mutex::new(Vec::new()),
        }
    }

    /// Each file written, with its text, in order.
    fn wrote(&self) -> Vec<(String, String)> {
        self.wrote
            .lock()
            .map_or_else(|_| Vec::new(), |wrote| wrote.clone())
    }

    /// Each file removed, in order.
    fn removed(&self) -> Vec<String> {
        self.removed
            .lock()
            .map_or_else(|_| Vec::new(), |removed| removed.clone())
    }
}

impl System for Watched<'_> {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        self.fake.run(invocation)
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        self.fake.read(path)
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        self.fake.remove(path)?;
        if let Ok(mut removed) = self.removed.lock() {
            removed.push(path.to_string_lossy().into_owned());
        }
        Ok(())
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        self.fake.write(path, text)?;
        if let Ok(mut wrote) = self.wrote.lock() {
            wrote.push((path.to_string_lossy().into_owned(), text.to_owned()));
        }
        Ok(())
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        self.fake.list(directory)
    }

    fn is_link(&self, path: &Path) -> bool {
        self.fake.is_link(path)
    }

    fn var(&self, name: &str) -> Option<String> {
        self.fake.var(name)
    }

    fn now(&self) -> Instant {
        self.fake.now()
    }
}

/// Runs `cargo xtask` with the words of `line` on `machine`, and returns
/// what it printed and the exit that it earned.
fn ran(line: &str, machine: &dyn System) -> Run {
    let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = xtask::run(&args, machine, &mut out, &mut err);
    let lines = |bytes: Vec<u8>| {
        String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::to_owned)
            .collect()
    };
    Run {
        exit,
        out: lines(out),
        err: lines(err),
    }
}

/// A recorded case of the command: the machine that answers as the real
/// one did, what the run printed, and what it did to the tree.
struct Released {
    /// The machine, the arguments and what the run printed.
    recorded: Recorded,
    /// Each file that the real run wrote, with its text, in order.
    wrote: Vec<(String, String)>,
    /// Each file that the real run removed, in order.
    removed: Vec<String>,
}

/// Reads a recorded case of the command: what `crate::upstream::recorded`
/// reads, up to the section `did`, on a machine that describes the program;
/// then the sections `wrote <path>`, each with the text written, and
/// `removed <path>`.
fn released(case: &str) -> Released {
    let (read, did) = case.split_once("\n=== did\n").unwrap_or((case, ""));
    let mut recorded = recorded(&format!("{read}\n=== end\n"));
    recorded.fake = recorded.fake.answering(
        "cargo metadata --format-version 1 --no-deps",
        exits(0, &described()),
    );
    let mut wrote = Vec::new();
    let mut removed = Vec::new();
    for section in did.split("\n=== ") {
        let (title, text) = section.split_once('\n').unwrap_or((section, ""));
        if let Some(path) = title.strip_prefix("wrote ") {
            wrote.push((path.to_owned(), text.to_owned()));
        } else if let Some(path) = title.strip_prefix("removed ") {
            removed.push(path.to_owned());
        }
    }
    Released {
        recorded,
        wrote,
        removed,
    }
}

/// Returns the machine of `released` as the real run left its tree: without
/// each file removed, and with each file written.
fn left(released: Released) -> Fake {
    let mut fake = released.recorded.fake;
    fake.files.retain(|(path, _)| {
        !released
            .removed
            .iter()
            .any(|removed| path.as_path() == Path::new(removed))
    });
    released
        .wrote
        .iter()
        .fold(fake, |fake, (path, text)| fake.with_file(path, text))
}

/// The licence's line, as every file of the changelog's data opens.
const LICENCE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0\n");

/// A table of one surface, `output.v1`, stated by a file of a folder that
/// is no member of the workspace.
const TABLE: &str =
    "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/*.json\"]\n";

/// The page's top, as `cargo xtask gen` writes it.
const TOP: &str = "# Changelog\n\nEach release of importa and what it changed on a surface, newest first. `cargo xtask gen` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n";

/// The root's manifest of the stand-in: the product at `0.1.0`, and the
/// workspace's requirement on its crate `cli` at `0.0.1`.
const ROOT: &str = "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.1.0\"\n\n[workspace.dependencies]\ncli = { package = \"importa-cli\", path = \"crates/faces/cli\", version = \"0.0.1\" }\n";

/// Returns a waiting file of the kind `fixed`, which names `surface` and does not break.
fn waiting(surface: &str) -> String {
    format!(
        "{LICENCE}kind = \"fixed\"\nbreaks = false\nsurfaces = [\"{surface}\"]\ntext = \"A refusal names its option.\"\n"
    )
}

/// Returns the entry of `0.1.0`, of 21 November 2026, which gathered no file.
fn entry() -> String {
    format!("{LICENCE}version = \"0.1.0\"\nday = \"2026-11-21\"\n")
}

/// Returns the page that the entry of [`entry`] gives.
fn page() -> String {
    format!("{TOP}\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n")
}

/// Returns a machine whose tree holds a workspace of four crates: the program and the extension module, which take the workspace's version, `0.1.0`; the crate `cli` at `0.0.1`; and the tool, which states `0.0.0`; a table of one surface with its file; the entry of `0.1.0` and the page that it gives; and one waiting file that names that surface.
fn tree() -> Fake {
    Fake::clean()
        .answering(
            "cargo metadata --format-version 1 --no-deps",
            exits(0, &described()),
        )
        .with_file("/r/tools/xtask/surfaces.toml", TABLE)
        .with_file("/r/a/one.json", "{}\n")
        .with_file(
            "/r/crates/hosts/importa/Cargo.toml",
            "[package]\nname = \"importa\"\nversion.workspace = true\n",
        )
        .with_file(
            "/r/crates/hosts/pymodule/Cargo.toml",
            "[package]\nname = \"importa-pymodule\"\nversion.workspace = true\n",
        )
        .with_file(
            "/r/crates/faces/cli/Cargo.toml",
            "[package]\nname = \"importa-cli\"\nversion = \"0.0.1\"\n",
        )
        .with_file(
            "/r/tools/xtask/Cargo.toml",
            "[package]\nname = \"xtask\"\nversion = \"0.0.0\"\n",
        )
        .with_file("/r/Cargo.toml", ROOT)
        .with_file("/r/releases/0.1.0.toml", &entry())
        .with_file("/r/CHANGELOG.md", &page())
        .with_file("/r/changes/a-fix.toml", &waiting("output.v1"))
}

/// The program's manifest of a stand-in for `verify`, which states its own
/// version, `0.1.0`, at line 3.
const PROGRAM: &str = "[package]\nname = \"importa\"\nversion = \"0.1.0\"\n";

/// Where the program's manifest lies on a machine.
const MANIFEST: &str = "/r/crates/hosts/importa/Cargo.toml";

/// Returns a machine for `verify`: the clean machine, whose workspace holds the tool alone, with a table of one surface and its file; the program's manifest, which states `0.1.0` itself; the entry of `0.1.0` and the page that it gives; and one waiting file that names that surface.
fn kept() -> Fake {
    Fake::clean()
        .with_file("/r/tools/xtask/surfaces.toml", TABLE)
        .with_file("/r/a/one.json", "{}\n")
        .with_file(MANIFEST, PROGRAM)
        .with_file("/r/releases/0.1.0.toml", &entry())
        .with_file("/r/CHANGELOG.md", &page())
        .with_file("/r/changes/a-fix.toml", &waiting("output.v1"))
}

/// Returns the same tree with the Python member: its project file and its module, each at `0.1.0`.
fn with_python(fake: Fake) -> Fake {
    fake.with_file(
        "/r/python/pyproject.toml",
        "[project]\nname = \"importa-api\"\nversion = \"0.1.0\"\ndependencies = [\"importa-cli==0.1.0\"]\n",
    )
    .with_file(
        "/r/python/src/importa/version.py",
        "VERSION: Final = \"0.1.0\"\n",
    )
}

/// Holds that `machine` was asked to write no file and to remove none.
fn assert_nothing_was_written(machine: &Watched<'_>) {
    assert_eq!(machine.wrote(), Vec::new());
    assert_eq!(machine.removed(), Vec::<String>::new());
}
