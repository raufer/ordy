// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seventh reason: a pull request that changes a held path lands only
//! once two reads are recorded, the last of them of its head.
//!
//! The held paths are [`paths`], the one function that every reader of
//! them calls, each a pattern: a file, a folder that ends in `/`, or
//! `**/<name>`, the name in any folder, the top among them. They are what
//! `GOVERNANCE.md` names as the files that judge a change, and that page
//! itself; and for each settings file, every place where its program reads
//! that setting, by the program's own documented search: cargo reads
//! `.cargo/config.toml` and `.cargo/config` in the folder it runs in and in
//! each above it (the Cargo Book, "Configuration"); Clippy reads
//! `clippy.toml` and `.clippy.toml` in the crate's folder and above it
//! (Clippy's book, "Configuration"); rustfmt reads `rustfmt.toml` and
//! `.rustfmt.toml` in a file's folder and above it (rustfmt's
//! "Configurations"); rustup reads `rust-toolchain.toml` and
//! `rust-toolchain` in the folder it runs in and above it (the rustup book,
//! "Overrides"). Each Python program's search is read from its source at
//! the version that `python/uv.lock` holds: ruff 0.17.6 reads `.ruff.toml`,
//! `ruff.toml` or `pyproject.toml` of a file's folder or of one above it
//! (`crates/ruff_workspace/src/pyproject.rs`, `settings_toml` and
//! `find_settings_toml`); pyright 1.1.414 reads `pyrightconfig.json` or
//! `pyproject.toml` of its project's folder or of one above it
//! (`packages/pyright-internal/src/common/pathConsts.ts` and
//! `analyzer/service.ts`, `findConfigFileHereOrUp`); pytest 9.2.0 reads
//! `pytest.toml`, `.pytest.toml`, `pytest.ini`, `.pytest.ini`,
//! `pyproject.toml`, `tox.ini` or `setup.cfg` of its arguments' folder or
//! of one above it, in that order (`_pytest/config/findpaths.py`,
//! `CONFIG_LOADERS_BY_NAME`); import-linter 2.17 reads `setup.cfg`,
//! `.importlinter` or `pyproject.toml` (`importlinter/adapters/user_options.py`).
//! nextest reads the workspace's
//! `.config/nextest.toml` and the file that `verify` gives it (nextest's
//! "Configuration"); a coding harness reads `.claude/settings.json` and
//! `.claude/settings.local.json` of the folder it runs in, and `.mcp.json`
//! for the servers it starts (the harness's "Settings"); GitHub reads a
//! file of code owners in `.github/`, at the top and in `docs/` (GitHub's
//! "About code owners"), and its name is held in any folder, which takes in
//! the three. The root `Cargo.toml` is held whole, since its
//! `[workspace.lints]` is held and a path cannot tell a table, and so is
//! `python/pyproject.toml`, which holds the Python programs' settings and
//! the member's contract of layers. A `conftest.py` is code and not a
//! setting, and is not held: the stage `pytest` counts a suite's tests
//! against its files, which holds what one could hide. A changed file is read by its name
//! and, when it was renamed, by its name before, so that a held file moved
//! out is held too.
//!
//! What lands a change to a held path is read from the description's
//! `## Review`, the record lines that [`review::records`] reads in the
//! form: at least [`READS`] of them, the last naming the head that is
//! judged by its first ten characters, as the line's `head` gives it. So
//! two reads by agents that did not write the change, the last of what
//! lands, stand where a person's approval would: no person's approval is
//! asked, and the file of code owners names who owns each held path and
//! gates nothing. Who read the change, and how, is not read: the record
//! line names neither.

use crate::finding::Finding;
use crate::stages::quoted;

use super::answers::Answers;
use super::judge::{held_by, short};
use super::review::{self, SECTION};

/// The held paths, as patterns, in the order that `GOVERNANCE.md` names
/// them, a file at the top beside its pattern where the page names both,
/// less `tools/xtask/`, which that page lets merge as any other change
/// until the tool is complete.
const HELD: [&str; 39] = [
    ".github/workflows/",
    ".claude/hooks/",
    ".claude/settings.json",
    "crates/map.toml",
    "deny.toml",
    "clippy.toml",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    "Cargo.toml",
    "perch.yaml",
    ".perch/rules/",
    "**/clippy.toml",
    "**/.clippy.toml",
    "**/rustfmt.toml",
    "**/.rustfmt.toml",
    "**/rust-toolchain.toml",
    "**/rust-toolchain",
    "**/.cargo/config.toml",
    "**/.cargo/config",
    "python/pyproject.toml",
    "**/pyproject.toml",
    "**/ruff.toml",
    "**/.ruff.toml",
    "**/pyrightconfig.json",
    "**/pytest.toml",
    "**/.pytest.toml",
    "**/pytest.ini",
    "**/.pytest.ini",
    "**/tox.ini",
    "**/setup.cfg",
    "**/.importlinter",
    ".config/nextest.toml",
    "tools/xtask/nextest.toml",
    "**/.claude/settings.json",
    "**/.claude/settings.local.json",
    "**/.mcp.json",
    ".github/rules.toml",
    "**/CODEOWNERS",
    "GOVERNANCE.md",
];

/// How many record lines a change to a held path waits for.
pub const READS: usize = 2;

/// Returns the held paths, as patterns.
#[must_use]
pub const fn paths() -> &'static [&'static str] {
    &HELD
}

/// Returns whether a change to `path` waits for two reads.
#[must_use]
pub fn holds(path: &str) -> bool {
    paths().iter().any(|pattern| matches(pattern, path))
}

/// Returns whether `path` is one that `pattern` holds.
fn matches(pattern: &str, path: &str) -> bool {
    if let Some(name) = pattern.strip_prefix("**/") {
        path == name || path.ends_with(&format!("/{name}"))
    } else if pattern.ends_with('/') {
        path.starts_with(pattern)
    } else {
        path == pattern
    }
}

/// Returns the seventh reason's findings: a list of the changed files that
/// GitHub gives cut short, and a held path that changes with fewer than
/// two reads recorded, or with no read of the head as the last.
#[must_use]
pub fn findings(answers: &Answers) -> Vec<Finding> {
    let number = answers.number;
    let mut found = Vec::new();
    let listed = answers.files.len();
    let counted = answers.pull.files;
    let whole = u64::try_from(listed).is_ok_and(|listed| listed >= counted);
    if !whole {
        found.push(held_by(
            number,
            &format!(
                "GitHub lists {listed} of the {counted} changed files of the pull request, and a held path among the rest cannot be seen."
            ),
            "Split the change into pull requests of fewer files: GitHub lists 3,000 files of a pull request at most.",
        ));
    }
    let mut touched: Vec<&str> = answers
        .files
        .iter()
        .flat_map(|file| std::iter::once(file.path.as_str()).chain(file.before.as_deref()))
        .filter(|path| holds(path))
        .collect();
    touched.sort_unstable();
    touched.dedup();
    if touched.is_empty() {
        return found;
    }
    let changes = format!(
        "The pull request changes the held path(s) {}",
        quoted(&touched)
    );
    found.extend(unread(answers, &changes));
    found
}

/// The findings of a held path that changes, `changes` saying which: fewer
/// than [`READS`] record lines, and a last line of another head than the
/// one judged.
fn unread(answers: &Answers, changes: &str) -> Vec<Finding> {
    let number = answers.number;
    let records = review::records(&answers.pull.body);
    let head = short(&answers.pull.head);
    let again = format!(
        "add the line that the read leaves after the others, then run `cargo xtask land --check {number}` again"
    );
    let mut found = Vec::new();
    if records.len() < READS {
        found.push(held_by(
            number,
            &format!(
                "{changes}, and the section `## {SECTION}` holds {} record line(s) in the form, where a change to a held path waits for two reads by agents that did not write it.",
                records.len()
            ),
            &format!(
                "Have the head `{head}` read against `REVIEW.md` by an agent that did not write the change and has not read it, and {again}."
            ),
        ));
    }
    let last = records.last().map(|record| record.head.as_str());
    if let Some(read) = last.filter(|read| *read != head) {
        found.push(held_by(
            number,
            &format!(
                "{changes}, and the last record line of the section `## {SECTION}` is of the head `{read}`, where `land` judges the head `{head}`: no read of this head is recorded."
            ),
            &format!(
                "Have the head `{head}` read against `REVIEW.md` by an agent that did not write the change, and {again}: a read of an earlier head does not count."
            ),
        ));
    }
    found
}
