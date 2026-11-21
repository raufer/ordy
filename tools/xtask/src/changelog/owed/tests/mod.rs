// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change owes the changelog: in `files.rs`, which files of
//! `changes/` it brings and removes; in `findings.rs`, a finding for each
//! thing that the tree's rows owe and none of them answers; in
//! `removed.rs`, the findings of a row or a file that the change removes.

mod files;
mod findings;
mod removed;

use crate::changed::Changed;
use crate::changelog::base::Base;
use crate::changelog::form::Said;
use crate::changelog::owed::{Files, findings};
use crate::changelog::surfaces::{self, Table};

/// The schema that states `output.v1`.
pub(super) const SCHEMA: &str = "crates/formats/schemas/output.v1.json";

/// A golden that states `importa describe`.
pub(super) const TREE: &str = "crates/faces/cli/tests/it/goldens/json/tree.json";

/// Reads a table of surfaces from its text.
pub(super) fn read(text: &str) -> Table {
    surfaces::read("tools/xtask/surfaces.toml", text).expect("the table reads")
}

/// The table of surfaces: `output.v1` at line 1, stated by a schema, and
/// `importa describe` at line 6, stated by a folder's JSON goldens.
pub(super) fn table() -> Table {
    read(
        "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.json\"]\n\n[[surface]]\nname = \"importa describe\"\ntier = \"stable\"\nfiles = [\"crates/faces/cli/tests/it/goldens/json/*.json\"]\n",
    )
}

/// Returns a path that a change adds or alters.
pub(super) fn kept(path: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        deleted: false,
    }
}

/// Returns a path that a change removes.
pub(super) fn removed(path: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        deleted: true,
    }
}

/// Returns what a change's file says: its kind, one surface and a text.
pub(super) fn said(kind: &str, surface: &str, text: &str) -> Said {
    Said {
        kind: Some(kind.to_owned()),
        breaks: Some(false),
        surfaces: vec![surface.to_owned()],
        text: Some(text.to_owned()),
    }
}

/// Returns a base that holds `paths`, whose table is the tree's.
pub(super) fn holding(paths: &[&str]) -> Base {
    Base {
        holds: paths.iter().map(|path| (*path).to_owned()).collect(),
        ..Base::default()
    }
}

/// Returns the findings of a change against `main`, each as the line that
/// `verify` prints. `brought` is what each file that the change brings says.
pub(super) fn owed(paths: &[Changed], table: &Table, was: &Base, brought: &[Said]) -> Vec<String> {
    let files = Files {
        brought: brought
            .iter()
            .map(|said| ("changes/a.toml", said))
            .collect(),
        removed: Vec::new(),
        unreleased: Vec::new(),
        waiting: Vec::new(),
    };
    findings("main", paths, table, was, &files)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// What the fix of a finding says, for the surface `name` and the kind that
/// is owed, written as the file states it.
pub(super) fn fix(name: &str, kind: &str) -> String {
    format!(
        "Add a file to `changes/`, named for the change in lower-case words joined by `-` and ended with `.toml`, with the licence line first and then {kind}, `breaks`, `surfaces = [\"{name}\"]` and `text`; `docs/versioning.md` gives the form."
    )
}
