// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tracked files are what every tool reads: git ignores none of them
//! (`TREE-001`), and no part of a tracked path opens with `-` (`TREE-002`).
//!
//! A tool that follows git's ignore rules leaves out a file under a folder
//! that a `.gitignore` names, tracked or not, so a tracked file that git
//! ignores is read by some tools and not by others. A name that opens with
//! `-` is taken for an option by a program that is handed file names, in the
//! folder that holds it or from the root.
//!
//! The stage `tracked` ([`Tracked`]) holds both, over the whole tree, whatever
//! the change holds: a rule that a change adds to a `.gitignore` names files
//! that the change does not touch. So it runs for every change, as a stage
//! does by default, and not when nothing changed. Each lint costs one
//! listing by git, [`IGNORED`] and [`TRACKED`], run at the repository's
//! root, and neither reads a file's text.
//!
//! A finding is the same on every machine. [`IGNORED`] reads the `.gitignore`
//! of each folder and no other source of rules, so neither
//! `.git/info/exclude` nor the ignore file that a person's own configuration
//! names makes a finding; and it sets `core.ignoreCase` to `false`, which a
//! clone sets from its file system, so that a rule names a path as the rule
//! is spelled.
//!
//! Where git names no repository, no file is tracked: the stage asks git
//! itself, judges nothing, and its note says so and why. Inside a
//! repository, a git that fails is a failed tool, and never a tree with
//! nothing to find.

use std::path::Path;
use std::sync::OnceLock;

use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::stage::{Kind, Stage};
use crate::stages::{Tool, at_file};
use crate::system::{Invocation, System};

/// The id of a tracked file that git ignores.
pub const IGNORED_LINT: &str = "TREE-001";

/// The id of a tracked path with a part that opens with `-`.
pub const OPTION_LINT: &str = "TREE-002";

/// What git is asked to learn whether the root lies in a repository.
const INSIDE: [&str; 2] = ["rev-parse", "--show-toplevel"];

/// What git is asked for the tracked files that a rule of the tree's own
/// `.gitignore` files names, each path closed by a NUL.
pub const IGNORED: [&str; 7] = [
    "-c",
    "core.ignoreCase=false",
    "ls-files",
    "-z",
    "--cached",
    "--ignored",
    "--exclude-per-directory=.gitignore",
];

/// What git is asked for every tracked path, each closed by a NUL.
pub const TRACKED: [&str; 3] = ["ls-files", "-z", "--cached"];

/// The stage that holds the tracked files of the whole tree to both lints.
#[derive(Debug, Default)]
pub struct Tracked {
    /// Why nothing was judged, once a run has found that git names no
    /// repository.
    unjudged: OnceLock<String>,
}

impl Stage for Tracked {
    fn name(&self) -> &'static str {
        "tracked"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        judge(context, system).unwrap_or_else(|why| {
            self.unjudged.get_or_init(|| why);
            Outcome::default()
        })
    }

    fn detail(&self, _context: &Context) -> Option<String> {
        self.unjudged
            .get()
            .map(|why| format!("It judged nothing: {why}"))
    }
}

/// Returns what both lints find over the whole tree at the context's root,
/// or the sentence that says why no tracked file is judged, where git names
/// no repository at the root: outside one, or with no git to ask.
fn judge(context: &Context, system: &dyn System) -> Result<Outcome, String> {
    let root = &context.root;
    let inside = system
        .run(&Invocation::new("git", &INSIDE, root))
        .is_ok_and(|output| output.succeeded());
    if !inside {
        return Err(format!(
            "`git {}` names no repository at `{}`.",
            INSIDE.join(" "),
            root.display()
        ));
    }
    let mut outcome = listed(system, root, &IGNORED, |path| Some(ignored(path)));
    outcome.absorb(listed(system, root, &TRACKED, option_like));
    Ok(outcome)
}

/// Runs one listing of git at `root`, and returns the finding that `found`
/// gives for each path it lists. A git that cannot start, or that fails and
/// lists nothing that is found, is the failed tool.
fn listed(
    system: &dyn System,
    root: &Path,
    args: &[&str],
    found: fn(&str) -> Option<Finding>,
) -> Outcome {
    let tool = Tool::new("git", "Install git, and put `git` on `PATH`.");
    let invocation = Invocation::new("git", args, root);
    match tool.launch(system, &invocation) {
        Ok(output) => {
            let findings = output
                .stdout
                .split('\0')
                .filter(|path| !path.is_empty())
                .filter_map(found)
                .collect();
            tool.judge(&invocation, &output, findings)
        }
        Err(failed) => failed,
    }
}

/// Returns the finding for a tracked file that an ignore rule of the tree
/// names, at its first line.
#[must_use]
pub fn ignored(path: &str) -> Finding {
    at_file(
        IGNORED_LINT,
        path,
        "The file is tracked, and a rule of a `.gitignore` names it, so a tool that follows git's ignore rules does not read it.",
        "Remove the file from the index with `git rm --cached`, or narrow the rule so that it does not name the file; `git check-ignore -v --no-index` shows the rule.",
    )
}

/// Returns the finding for a tracked path that has a part, the name of a
/// folder or of the file, that opens with `-`: one for the path, which names
/// the first such part. `None` when no part opens so.
#[must_use]
pub fn option_like(path: &str) -> Option<Finding> {
    let part = path.split('/').find(|part| part.starts_with('-'))?;
    Some(at_file(
        OPTION_LINT,
        path,
        &format!(
            "The part `{part}` of the tracked path opens with `-`, so a program that is handed that name takes it for an option."
        ),
        &format!("Rename `{part}` so that it opens with another character."),
    ))
}

#[cfg(test)]
mod tests {
    use super::{ignored, option_like};

    /// A tracked file that git ignores is found at its first line, with the
    /// two ways out.
    ///
    /// Scenario: the finding is asked for the tracked path
    /// `python/src/importa/__pycache__/planted.py`.
    ///
    /// Expected behavior:
    /// - the finding is exactly the line below: `TREE-001` at line 1 of the
    ///   path, that the file is tracked and a rule names it, and the fix to
    ///   remove it from the index or to narrow the rule.
    #[test]
    fn a_tracked_file_that_git_ignores_is_found_at_its_first_line_with_the_two_ways_out() {
        let found = ignored("python/src/importa/__pycache__/planted.py").to_string();

        assert_eq!(
            found,
            "[TREE-001] python/src/importa/__pycache__/planted.py:1: The file is tracked, and a rule of a `.gitignore` names it, so a tool that follows git's ignore rules does not read it. — fix: Remove the file from the index with `git rm --cached`, or narrow the rule so that it does not name the file; `git check-ignore -v --no-index` shows the rule."
        );
    }

    /// A part that opens with `-` is found wherever it stands in the path,
    /// and the finding names it.
    ///
    /// Scenario: the members are five tracked paths, each with one part that
    /// opens with `-`: a file at the root, a folder in the middle, the file
    /// at the end, a part that is `-` alone, and a root folder named `--`.
    ///
    /// Expected behavior:
    /// - `-t200001010000` gives exactly the line below: `TREE-002` at line 1
    ///   of the path, with the part and the fix to rename it;
    /// - each of the other four gives one `TREE-002` at line 1 of its own
    ///   path, whose message names its part: `-y`, `-z`, `-` and `--`.
    #[test]
    fn a_part_that_opens_with_a_dash_is_found_wherever_it_stands_and_is_named() {
        let found = option_like("-t200001010000").map(|finding| finding.to_string());

        assert_eq!(
            found.as_deref(),
            Some(
                "[TREE-002] -t200001010000:1: The part `-t200001010000` of the tracked path opens with `-`, so a program that is handed that name takes it for an option. — fix: Rename `-t200001010000` so that it opens with another character."
            )
        );
        for (path, part) in [
            ("x/-y/z", "-y"),
            ("x/y/-z", "-z"),
            ("x/-/z", "-"),
            ("--/z", "--"),
        ] {
            let found = option_like(path).map(|finding| {
                let named = finding
                    .message
                    .starts_with(&format!("The part `{part}` of the tracked path"));
                (finding.lint, finding.path, finding.line, named)
            });

            assert_eq!(
                found,
                Some(("TREE-002".to_owned(), path.to_owned(), 1, true)),
                "{path}"
            );
        }
    }

    /// A `-` that does not open a part makes no finding.
    ///
    /// Scenario: the members are seven tracked paths that hold a `-`, or a
    /// character like it, and none at the front of a part: inside a file's
    /// name, at the end of a folder's name, at the end of the path, after a
    /// dot that opens the name, after a space that opens the name, an en
    /// dash at the front, and a path with no `-` at all.
    ///
    /// Expected behavior:
    /// - none gives a finding.
    #[test]
    fn a_dash_that_does_not_open_a_part_makes_no_finding() {
        for path in [
            "a-b.rs",
            "x/y-/z",
            "x/y/z-",
            "x/.-y/z",
            "x/ -y",
            "\u{2013}x/z",
            "x/y/z",
        ] {
            assert_eq!(option_like(path), None, "{path}");
        }
    }

    /// A path with several parts that open with `-` is one finding, which
    /// names the first of them.
    ///
    /// Scenario: the finding is asked for the tracked path `a/-b/-c/-d`,
    /// three of whose four parts open with `-`.
    ///
    /// Expected behavior:
    /// - the one finding is at line 1 of the whole path;
    /// - its message and its fix name `-b`, and neither names `-c` or `-d`.
    #[test]
    fn a_path_with_several_such_parts_is_one_finding_that_names_the_first() {
        let found = option_like("a/-b/-c/-d").expect("three parts open with `-`");

        assert_eq!((found.path.as_str(), found.line), ("a/-b/-c/-d", 1));
        assert_eq!(
            found.message,
            "The part `-b` of the tracked path opens with `-`, so a program that is handed that name takes it for an option."
        );
        assert_eq!(
            found.fix,
            "Rename `-b` so that it opens with another character."
        );
    }
}
