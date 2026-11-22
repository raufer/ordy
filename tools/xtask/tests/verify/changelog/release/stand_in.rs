// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stand-in trees of a release's tests: the changelog's data, the
//! manifests that state its numbers, and the Python member.

use super::machine::described;
use crate::fake::{Fake, exits};

/// The licence's line, as every file of the changelog's data opens.
pub(super) const LICENCE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0\n");

/// A table of one surface, `output.v1`, stated by a file of a folder that
/// is no member of the workspace.
pub(super) const TABLE: &str =
    "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/*.json\"]\n";

/// The page's top, as `cargo xtask gen` writes it.
pub(super) const TOP: &str = "# Changelog\n\nEach release of importa and what it changed on a surface, newest first. `cargo xtask gen` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n";

/// The root's manifest of the stand-in: the product at `0.1.0`, and the
/// workspace's requirement on its crate `cli` at `0.0.1`.
pub(super) const ROOT: &str = "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.1.0\"\n\n[workspace.dependencies]\ncli = { package = \"importa-cli\", path = \"crates/faces/cli\", version = \"0.0.1\" }\n";

/// Returns a waiting file of the kind `fixed`, which names `surface` and does not break.
pub(super) fn waiting(surface: &str) -> String {
    format!(
        "{LICENCE}kind = \"fixed\"\nbreaks = false\nsurfaces = [\"{surface}\"]\ntext = \"A refusal names its option.\"\n"
    )
}

/// Returns the entry of `0.1.0`, of 21 November 2026, which gathered no file.
pub(super) fn entry() -> String {
    format!("{LICENCE}version = \"0.1.0\"\nday = \"2026-11-21\"\n")
}

/// Returns the page that the entry of [`entry`] gives.
pub(super) fn page() -> String {
    format!("{TOP}\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n")
}

/// Returns a machine whose tree holds a workspace of four crates: the program and the extension module, which take the workspace's version, `0.1.0`; the crate `cli` at `0.0.1`; and the tool, which states `0.0.0`; a table of one surface with its file; the entry of `0.1.0` and the page that it gives; and one waiting file that names that surface.
pub(super) fn tree() -> Fake {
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
pub(super) const PROGRAM: &str = "[package]\nname = \"importa\"\nversion = \"0.1.0\"\n";

/// Where the program's manifest lies on a machine.
pub(super) const MANIFEST: &str = "/r/crates/hosts/importa/Cargo.toml";

/// Returns a machine for `verify`: the clean machine, whose workspace holds the tool alone, with a table of one surface and its file; the program's manifest, which states `0.1.0` itself; the entry of `0.1.0` and the page that it gives; and one waiting file that names that surface.
pub(super) fn kept() -> Fake {
    Fake::clean()
        .with_file("/r/tools/xtask/surfaces.toml", TABLE)
        .with_file("/r/a/one.json", "{}\n")
        .with_file(MANIFEST, PROGRAM)
        .with_file("/r/releases/0.1.0.toml", &entry())
        .with_file("/r/CHANGELOG.md", &page())
        .with_file("/r/changes/a-fix.toml", &waiting("output.v1"))
}

/// Returns the same tree with the Python member: its project file and its module, each at `0.1.0`.
pub(super) fn with_python(fake: Fake) -> Fake {
    fake.with_file(
        "/r/python/pyproject.toml",
        "[project]\nname = \"importa-api\"\nversion = \"0.1.0\"\ndependencies = [\"importa-cli==0.1.0\"]\n",
    )
    .with_file(
        "/r/python/src/importa/version.py",
        "VERSION: Final = \"0.1.0\"\n",
    )
}
