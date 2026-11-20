// SPDX-License-Identifier: MIT OR Apache-2.0
//! The variables that tell a test to rewrite the files it compares with, and
//! how `verify` keeps them from the tests it runs.
//!
//! A test of goldens compares what the code gives with a file, and writes the
//! file again when it runs with such a variable set. `verify` rewrites no
//! file, so the stages that run tests start their programs without each
//! variable of [`VARIABLES`], whatever the environment holds, and `verify`
//! says so in a note when one was set. Every other variable, and every other
//! stage's program, passes as it is.
//!
//! Cargo's own configuration can set a variable too: an entry under `[env]`,
//! forced or not, reaches every test that cargo and nextest start, whatever
//! the environment holds, and no argument overrides both of its forms. So the
//! tree's configuration sets none of them: an entry for a variable of the
//! list, in a file of [`CONFIGURATIONS`] or in a file that one of them
//! includes, is the finding `[rewrite]` at the entry's line, and the stages
//! that run tests start no program ([`entries`]). The configuration that
//! cargo reads outside the tree, in the folders above it and in cargo's
//! home, is not read here: like the shell, it is nothing a change can set.

use toml::de::{DeTable, DeValue};

use crate::context::Context;
use crate::finding::Finding;
use crate::stage::{Kind, Note, Stage};
use crate::stages::quoted;
use crate::system::{Invocation, System};

/// The variables that tell a test of this repository to rewrite what it
/// compares with. A name here is one that a test reads from its environment
/// to write its goldens again where it would compare with them: `GOLDENS` is
/// the one that the goldens of `crates/faces/cli` read. A test that reads
/// another such variable adds its name here.
pub const VARIABLES: [&str; 1] = ["GOLDENS"];

/// The files of the tree that cargo reads its configuration from for a run at
/// the repository's top, from the root: the second is the older name, which
/// cargo still reads, and takes where both are there.
pub const CONFIGURATIONS: [&str; 2] = [".cargo/config.toml", ".cargo/config"];

/// The id of the finding for a variable of [`VARIABLES`] that the tree's
/// cargo configuration sets.
pub const LINT: &str = "rewrite";

/// What a stage that runs tests adds to its note when it started none for a
/// `[rewrite]` finding.
pub const HELD: &str = "It started no test: the tree's cargo configuration sets a variable that tells a test to rewrite what it compares with, and `[rewrite]` says where.";

/// Returns one `[rewrite]` finding for each entry, under `[env]` of a file of
/// [`CONFIGURATIONS`] or of a file that one of them includes, that sets a
/// variable of [`VARIABLES`]: at the entry's line, whatever its form and its
/// value. A stage that runs tests starts no program while there is one.
#[must_use]
pub fn entries(context: &Context, system: &dyn System) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut files: Vec<String> = CONFIGURATIONS
        .iter()
        .map(|path| (*path).to_owned())
        .collect();
    // Each file is read once, in the order it was named, so that a file that
    // includes itself ends the walk.
    let mut next = 0;
    while let Some(path) = files.get(next).cloned() {
        next += 1;
        // No such file sets nothing.
        if let Ok(text) = system.read(&context.root.join(&path)) {
            let (set, included) = read(&path, &text, &VARIABLES);
            found.extend(set);
            for file in included {
                if !files.contains(&file) {
                    files.push(file);
                }
            }
        }
    }
    found
}

/// Returns a finding for each of `variables` that `text`, the configuration
/// at `path`, sets under `[env]`, and the files that it includes, from the
/// root. A text that is not TOML, or whose `env` is no table, sets nothing
/// that cargo reads: cargo refuses it.
fn read(path: &str, text: &str, variables: &[&str]) -> (Vec<Finding>, Vec<String>) {
    let Ok(document) = DeTable::parse(text) else {
        return (Vec::new(), Vec::new());
    };
    let document = document.get_ref();
    let included = document
        .get("include")
        .map_or_else(Vec::new, |include| included(path, include.get_ref()));
    let Some(DeValue::Table(env)) = document.get("env").map(toml::Spanned::get_ref) else {
        return (Vec::new(), included);
    };
    let mut set: Vec<Finding> = env
        .keys()
        .filter(|name| variables.contains(&name.get_ref().as_ref()))
        .map(|name| {
            let line = 1 + text
                .bytes()
                .take(name.span().start)
                .filter(|byte| *byte == b'\n')
                .count();
            let name = name.get_ref();
            Finding::new(
                LINT,
                path,
                u32::try_from(line).unwrap_or(u32::MAX),
                &format!(
                    "`{path}` sets `{name}` for every program that cargo starts, and a test that finds it writes again the files it compares with, so no test was started."
                ),
                &format!(
                    "Remove the entry. To write the files again, run the test's own command with `{name}` set."
                ),
            )
        })
        .collect();
    // In the file's order, whatever order the parser keeps a table's keys in.
    set.sort();
    (set, included)
}

/// Returns the files that the value of `include`, in the configuration at
/// `path`, names: one path, or a list in which each is a path or a table
/// with a `path`; each from the root, since cargo reads it from the folder of
/// the file that includes it.
fn included(path: &str, include: &DeValue<'_>) -> Vec<String> {
    let named: Vec<&str> = if let DeValue::String(one) = include {
        vec![one.as_ref()]
    } else if let DeValue::Array(list) = include {
        list.iter()
            .filter_map(|item| {
                if let DeValue::String(file) = item.get_ref() {
                    Some(file.as_ref())
                } else if let DeValue::Table(keys) = item.get_ref()
                    && let Some(DeValue::String(file)) =
                        keys.get("path").map(toml::Spanned::get_ref)
                {
                    Some(file.as_ref())
                } else {
                    None
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    named.iter().map(|file| joined(folder, file)).collect()
}

/// Returns `file` as cargo finds it from `folder`, from the root, with each
/// `.` and `..` of the path taken up.
fn joined(folder: &str, file: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in folder.split('/').chain(file.split('/')) {
        if part == ".." && parts.last().is_some_and(|last| *last != "..") {
            parts.pop();
        } else if !part.is_empty() && part != "." {
            parts.push(part);
        }
    }
    parts.join("/")
}

/// Returns `invocation`, started without each variable of [`VARIABLES`].
#[must_use]
pub fn without(invocation: Invocation) -> Invocation {
    VARIABLES
        .iter()
        .fold(invocation, |invocation, name| invocation.without_env(name))
}

/// Returns the note that `verify` adds when a stage that runs tests ran and
/// the environment sets a variable of [`VARIABLES`]: which variable, that the
/// tests ran without it, and what rewrites the files. `notes` holds what
/// became of each stage of `stages`, in their order. There is no note where
/// the tree's configuration sets one ([`entries`]): no test ran then, and
/// the finding says why.
#[must_use]
pub fn note(
    stages: &[Box<dyn Stage>],
    notes: &[Note],
    context: &Context,
    system: &dyn System,
) -> Option<String> {
    let tests_ran = stages
        .iter()
        .zip(notes)
        .any(|(stage, note)| match (stage.kind(), note) {
            (Kind::Test, Note::Ran { .. }) => true,
            (Kind::Test, Note::Skipped { .. })
            | (Kind::Lint, Note::Ran { .. } | Note::Skipped { .. }) => false,
        });
    let set: Vec<&str> = VARIABLES
        .iter()
        .copied()
        .filter(|name| system.var(name).is_some())
        .collect();
    let started = tests_ran && entries(context, system).is_empty();
    (started && !set.is_empty()).then(|| {
        format!(
            "the tests ran without {}, set in the environment, so that `verify` rewrites no file. To rewrite the files that a test compares with, run the test's own command.",
            quoted(&set)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{read, without};
    use crate::system::Invocation;
    use std::path::Path;

    /// The lines at which `text` sets one of `variables`, with each
    /// finding's variable as its message names it.
    fn lines(text: &str, variables: &[&str]) -> Vec<(u32, String)> {
        read(".cargo/config.toml", text, variables)
            .0
            .iter()
            .map(|found| {
                let named = found.message.split('`').nth(3).unwrap_or_default();
                (found.line, named.to_owned())
            })
            .collect()
    }

    /// Every way of writing an entry under `env` is read, whatever its value.
    ///
    /// Scenario: `GOLDENS` is set under `env` as a string, as a table with
    /// and without `force`, as a table of its own under a header, as a
    /// dotted key, in an inline table, and with a value that cargo would
    /// refuse.
    ///
    /// Expected behavior:
    /// - each gives one finding, at the line where the variable is named.
    #[test]
    fn every_way_of_writing_an_entry_under_env_is_read() {
        for (text, line) in [
            ("[env]\nGOLDENS = \"overwrite\"\n", 2),
            (
                "[env]\nA = \"1\"\n\nGOLDENS = { value = \"overwrite\", force = true }\n",
                4,
            ),
            ("[env]\nGOLDENS = { value = \"overwrite\" }\n", 2),
            (
                "[alias]\nx = \"run\"\n[env.GOLDENS]\nvalue = \"overwrite\"\n",
                3,
            ),
            ("env.GOLDENS = \"overwrite\"\n", 1),
            ("# first\nenv = { GOLDENS = \"overwrite\" }\n", 2),
            ("[env]\nGOLDENS = 1\n", 2),
            ("[env]\nGOLDENS = \"\"\n", 2),
        ] {
            assert_eq!(
                lines(text, &["GOLDENS"]),
                [(line, "GOLDENS".to_owned())],
                "{text}"
            );
        }
    }

    /// Each listed variable that is set has its own finding, and no other
    /// name does.
    ///
    /// Scenario: `[env]` sets two listed variables among four that are not:
    /// one that opens with a listed name, one in small letters, one that
    /// ends with a listed name, and an unrelated one; `GOLDENS` is also a
    /// key of another table.
    ///
    /// Expected behavior:
    /// - the two listed variables are found, each at its line, in the
    ///   file's order;
    /// - no other key is.
    #[test]
    fn each_listed_variable_that_is_set_has_its_finding_and_no_other_name() {
        let text = "[alias]\nGOLDENS = \"x\"\n[env]\nGOLDENS_DIR = \"a\"\nSNAPSHOTS = \"new\"\ngoldens = \"b\"\nMY_GOLDENS = \"c\"\nGOLDENS = \"overwrite\"\nHOME = \"/h\"\n";

        assert_eq!(
            lines(text, &["GOLDENS", "SNAPSHOTS"]),
            [(5, "SNAPSHOTS".to_owned()), (8, "GOLDENS".to_owned())]
        );
    }

    /// A configuration names the files it includes from its own folder.
    ///
    /// Scenario: `.cargo/config.toml` includes one file as a string; then a
    /// list of a file beside it, a file in a folder above, a table with a
    /// `path`, and three items that name no file; then it has no `include`.
    ///
    /// Expected behavior:
    /// - each named file is given from the root, with `..` and `.` taken up;
    /// - an item that names no file gives none;
    /// - a file with no `include` includes none.
    #[test]
    fn a_configuration_names_the_files_it_includes_from_its_own_folder() {
        let included = |text: &str| read(".cargo/config.toml", text, &["GOLDENS"]).1;

        assert_eq!(included("include = \"more.toml\"\n"), [".cargo/more.toml"]);
        assert_eq!(
            included(
                "include = [\"a.toml\", \"../tools/./b.toml\", { path = \"c/d.toml\", optional = true }, 3, { optional = true }, [\"e.toml\"]]\n[env]\nGOLDENS = \"overwrite\"\n"
            ),
            [".cargo/a.toml", "tools/b.toml", ".cargo/c/d.toml"]
        );
        assert_eq!(included("[alias]\nxtask = \"run\"\n"), Vec::<String>::new());
    }

    /// A text that cargo would refuse, or that sets nothing under `env`,
    /// gives no finding.
    ///
    /// Scenario: a text that is not TOML, one whose `env` is a string, one
    /// with no `env`, one whose `[env]` is empty, and an empty text.
    ///
    /// Expected behavior:
    /// - none gives a finding.
    #[test]
    fn a_text_that_sets_nothing_under_env_gives_no_finding() {
        for text in [
            "[env\nGOLDENS = \"overwrite\"\n",
            "env = \"GOLDENS\"\n",
            "[alias]\nxtask = \"run\"\n",
            "[env]\n",
            "",
        ] {
            assert_eq!(lines(text, &["GOLDENS"]), [], "{text}");
        }
    }

    /// A program started through `without` starts without `GOLDENS`.
    ///
    /// Scenario: an invocation of cargo that takes no variable from the
    /// environment is passed through `without`.
    ///
    /// Expected behavior:
    /// - it takes `GOLDENS` from the environment, and no other variable;
    /// - its program, its arguments and the variables it sets are as they
    ///   were.
    #[test]
    fn a_program_started_through_without_starts_without_goldens() {
        let asked = Invocation::new("cargo", &["test", "--doc"], Path::new("/r"))
            .with_env("RUSTDOCFLAGS", "-D warnings");

        let started = without(asked.clone());

        assert_eq!(started.unset, ["GOLDENS"]);
        assert_eq!(started, asked.without_env("GOLDENS"));
    }
}
