// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seventh reason: a pull request that changes a held path lands only
//! with an approving review of that head by the code owner.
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
//! The code owner is read from the file of code owners at `main`'s tip, in
//! the first of the places that GitHub reads one, in one form alone, the
//! owner's: every line names the same one user, `@login`, and no team or
//! address. A file of any other form, and no file, holds every change to a
//! held path; such a change is merged by hand after an independent read.
//! No endpoint of GitHub says who owns a path, and the file's patterns are
//! not read: with one owner for every line they need not be.
//!
//! The owner approved the head when the owner's latest review that
//! approves, asks for changes or was dismissed approves, and names that
//! head: an approval of an earlier head does not count, and a review that
//! names no commit approves no head. Logins are compared as GitHub compares
//! them, without case.

use crate::finding::Finding;
use crate::stages::quoted;

use super::answers::{Answers, Owners, Review};
use super::judge::{held_by, short};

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

/// The states of a review that decide whether its author approves.
const DECIDING: [&str; 3] = ["APPROVED", "CHANGES_REQUESTED", "DISMISSED"];

/// The state of a review that approves.
const APPROVED: &str = "APPROVED";

/// Returns the held paths, as patterns.
#[must_use]
pub const fn paths() -> &'static [&'static str] {
    &HELD
}

/// Returns whether a change to `path` waits for the code owner.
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

/// Returns the one user that the text of a file of code owners names, by
/// login, as its first line spells it.
///
/// # Errors
///
/// Returns the line that is not in the one form, by its number and its
/// text: a line that names no owner, more than one, a team, an address or
/// another user than the first; line 1 and no text for a file that names
/// no owner.
pub fn owner(text: &str) -> Result<String, (u32, String)> {
    let mut found: Option<String> = None;
    for (index, line) in text.lines().enumerate() {
        let words: Vec<&str> = line
            .split_whitespace()
            .take_while(|word| !word.starts_with('#'))
            .collect();
        if words.is_empty() {
            continue;
        }
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let out_of_form = || (number, line.trim().to_owned());
        let [_, named] = words.as_slice() else {
            return Err(out_of_form());
        };
        let Some(login) = named
            .strip_prefix('@')
            .filter(|login| !login.is_empty() && !login.contains('/'))
        else {
            return Err(out_of_form());
        };
        match &found {
            Some(first) if !first.eq_ignore_ascii_case(login) => return Err(out_of_form()),
            Some(_) => {}
            None => found = Some(login.to_owned()),
        }
    }
    found.ok_or((1, String::new()))
}

/// Returns whether `login` approved `head`, from `reviews` in GitHub's
/// order.
#[must_use]
pub fn approved(reviews: &[Review], login: &str, head: &str) -> bool {
    reviews
        .iter()
        .rev()
        .find(|review| {
            review.login.eq_ignore_ascii_case(login) && DECIDING.contains(&review.state.as_str())
        })
        .is_some_and(|review| review.state == APPROVED && review.commit.as_deref() == Some(head))
}

/// Returns a note for each review that names no commit, which counts for
/// nothing.
#[must_use]
pub fn unheaded(reviews: &[Review]) -> Vec<String> {
    reviews
        .iter()
        .filter(|review| review.commit.is_none())
        .map(|review| {
            let by = if review.login.is_empty() {
                "an account that is gone".to_owned()
            } else {
                format!("`{}`", review.login)
            };
            format!(
                "a review `{}` by {by} names no commit, so it approves no head.",
                review.state
            )
        })
        .collect()
}

/// Returns the seventh reason's findings: a list of the changed files that
/// GitHub gives cut short, and a held path that changes with no approval
/// of the head by the code owner.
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
    found.extend(unapproved(answers, &changes));
    found
}

/// The finding of a held path that changes, `changes` saying which, when
/// the code owner did not approve the head or cannot be read.
fn unapproved(answers: &Answers, changes: &str) -> Option<Finding> {
    let number = answers.number;
    let by_hand = "Leave it to the maintainer to merge by hand after an independent read";
    let Some(Owners { path, text }) = &answers.owners else {
        return Some(held_by(
            number,
            &format!(
                "{changes}, and `main`'s tip holds no file of code owners, so no code owner can approve it."
            ),
            &format!(
                "{by_hand}: `land` lands a change to a held path once a file of code owners is on `main` and its owner approves the head."
            ),
        ));
    };
    let login = match owner(text) {
        Ok(login) => login,
        Err((line, written)) => {
            let place = if written.is_empty() {
                format!(
                    "`{path}` at `main`'s tip names no owner, where `land` reads one form alone"
                )
            } else {
                format!(
                    "line {line} of `{path}` at `main`'s tip, `{written}`, is not in the one form that `land` reads"
                )
            };
            return Some(held_by(
                number,
                &format!(
                    "{changes}, and {place}: every line names the same one user, and no team or address."
                ),
                &format!(
                    "{by_hand}: `land` lands a change to a held path once every line of `{path}` names the same one user."
                ),
            ));
        }
    };
    let head = &answers.pull.head;
    if approved(&answers.reviews, &login, head) {
        return None;
    }
    Some(held_by(
        number,
        &format!(
            "{changes}, and its code owner `@{login}`, whom `{path}` names, approved no review of its head `{}`.",
            short(head)
        ),
        &format!(
            "Ask `@{login}` to review the head and approve it, then run `cargo xtask land --check {number}` again: an approval of an earlier head does not count."
        ),
    ))
}
