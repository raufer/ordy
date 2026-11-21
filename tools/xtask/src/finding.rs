// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one shape of a finding, the one shape of a tool's failure, and the exit
//! code that a run's [`Outcome`] earns.
//!
//! A finding prints as one line, `[LINT-ID] path:line: what — fix: how`. A
//! finding outranks a tool's failure: a run with both exits `1`.

use std::fmt;
use std::path::Path;

/// Separates what happened from what to do, in every printed line.
const FIX: &str = " — fix: ";

/// Holds one thing wrong with the change, where it is, and what to do.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The path, from the repository's root, with `/` between its parts.
    pub path: String,
    /// The line, counted from 1; 1 when the finding is about a whole file.
    pub line: u32,
    /// The lint's id, or the tool's own code when the tool gives one.
    pub lint: String,
    /// What happened, as one or more full sentences.
    pub message: String,
    /// What to do, as an instruction in full sentences.
    pub fix: String,
}

impl Finding {
    /// Returns a finding, with `message` and `fix` made full sentences.
    ///
    /// # Examples
    ///
    /// ```
    /// use xtask::finding::Finding;
    ///
    /// let finding = Finding::new("rustfmt", "src/lib.rs", 3, "the file is not formatted", "run `cargo fmt --all`");
    /// assert_eq!(
    ///     finding.to_string(),
    ///     "[rustfmt] src/lib.rs:3: The file is not formatted. — fix: Run `cargo fmt --all`."
    /// );
    /// ```
    #[must_use]
    pub fn new(id: &str, path: &str, line: u32, message: &str, fix: &str) -> Self {
        Self {
            path: path.replace('\\', "/"),
            line: line.max(1),
            lint: id.to_owned(),
            message: sentence(message),
            fix: sentence(fix),
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "[{}] {}:{}: {}{FIX}{}",
            self.lint, self.path, self.line, self.message, self.fix
        )
    }
}

/// Holds a tool that could not do its work, which is never the change's fault.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ToolFailure {
    /// The program that failed, as a person would install it.
    pub tool: String,
    /// What happened, as full sentences.
    pub message: String,
    /// What to do, as an instruction in full sentences.
    pub fix: String,
}

impl ToolFailure {
    /// Returns a tool's failure, with `message` and `fix` made full sentences.
    #[must_use]
    pub fn new(tool: &str, message: &str, fix: &str) -> Self {
        Self {
            tool: tool.to_owned(),
            message: sentence(message),
            fix: sentence(fix),
        }
    }
}

impl fmt::Display for ToolFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "tool `{}` failed: {}{FIX}{}",
            self.tool, self.message, self.fix
        )
    }
}

/// Holds what one stage, or a whole run, found and which tools failed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Every finding, in no order until [`Outcome::settle`] sorts them.
    pub findings: Vec<Finding>,
    /// Every tool that failed.
    pub failures: Vec<ToolFailure>,
}

impl Outcome {
    /// Returns an outcome that holds one tool's failure.
    #[must_use]
    pub fn failed(failure: ToolFailure) -> Self {
        Self {
            findings: Vec::new(),
            failures: vec![failure],
        }
    }

    /// Returns an outcome that holds these findings.
    #[must_use]
    pub fn found(findings: Vec<Finding>) -> Self {
        Self {
            findings,
            failures: Vec::new(),
        }
    }

    /// Moves everything `other` holds into this outcome.
    pub fn absorb(&mut self, other: Self) {
        self.findings.extend(other.findings);
        self.failures.extend(other.failures);
    }

    /// Sorts the findings and the failures, and drops repeats, so that two
    /// runs over one tree print the same lines in the same order.
    pub fn settle(&mut self) {
        self.findings.sort();
        self.findings.dedup();
        self.failures.sort();
        self.failures.dedup();
    }

    /// Returns the exit that this outcome earns.
    #[must_use]
    pub fn exit(&self) -> Exit {
        if !self.findings.is_empty() {
            Exit::Findings
        } else if !self.failures.is_empty() {
            Exit::ToolFailed
        } else {
            Exit::Clean
        }
    }
}

/// Names the three ways a run of `verify` or `doctor` ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// Nothing was found, and every tool ran: exit `0`.
    Clean,
    /// At least one finding, printed on standard output: exit `1`.
    Findings,
    /// No finding, and a tool could not run: exit `2`.
    ToolFailed,
    /// The far side of `cargo xtask semantic` did not answer: exit `3`.
    Unanswered,
}

impl Exit {
    /// Returns the process's exit code.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Clean => 0,
            Self::Findings => 1,
            Self::ToolFailed => 2,
            Self::Unanswered => 3,
        }
    }
}

/// Returns `text` as a full sentence: one line, a capital, a full stop.
#[must_use]
pub fn sentence(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = flat.trim_end_matches([':', ',', ';']).trim();
    let mut characters = trimmed.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };
    let mut out: String = first.to_uppercase().chain(characters).collect();
    if !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    out
}

/// Returns `path` from the repository's root when it lies under `root`, with
/// `/` between its parts; any other path is returned as it was printed.
#[must_use]
pub fn relative(path: &str, root: &Path) -> String {
    let candidate = Path::new(path);
    let shown = candidate.strip_prefix(root).unwrap_or(candidate);
    shown.to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::{Exit, Finding, Outcome, ToolFailure, relative, sentence};
    use std::path::Path;

    fn finding(path: &str) -> Finding {
        Finding::new("rustfmt", path, 1, "not formatted", "run `cargo fmt`")
    }

    fn failure() -> ToolFailure {
        ToolFailure::new("uv", "the program was not found", "install `uv`")
    }

    /// A finding prints in the one format.
    ///
    /// Scenario: a finding of `E0425` at line 7 of `a/b.rs` is made with the message `` cannot find `x` `` and the fix `` declare `x` ``, neither of them a sentence, and is printed.
    ///
    /// Expected behavior:
    /// - the line is ``[E0425] a/b.rs:7: Cannot find `x`. — fix: Declare `x`.``: the id in brackets, the path and the line, then the message and the fix, each made a sentence.
    #[test]
    fn a_finding_prints_in_the_one_format() {
        let line = Finding::new("E0425", "a/b.rs", 7, "cannot find `x`", "declare `x`").to_string();

        assert_eq!(
            line,
            "[E0425] a/b.rs:7: Cannot find `x`. — fix: Declare `x`."
        );
    }

    /// A line of zero is shown as the first line.
    ///
    /// Scenario: one finding is made at line 1 and another at line 0, which no file has.
    ///
    /// Expected behavior:
    /// - the finding made at line 1 holds line 1;
    /// - the finding made at line 0 holds line 1.
    #[test]
    fn a_line_of_zero_is_shown_as_the_first_line() {
        assert_eq!(finding("a.rs").line, 1);
        assert_eq!(Finding::new("x", "a.rs", 0, "m", "f").line, 1);
    }

    /// A tool's failure prints on one line, with its fix.
    ///
    /// Scenario: the failure of the tool `uv` is made with the message `the program was not found` and the fix `` install `uv` ``, and is printed.
    ///
    /// Expected behavior:
    /// - the line is ``tool `uv` failed: The program was not found. — fix: Install `uv`.``.
    #[test]
    fn a_tool_failure_prints_on_one_line_with_its_fix() {
        assert_eq!(
            failure().to_string(),
            "tool `uv` failed: The program was not found. — fix: Install `uv`."
        );
    }

    /// An empty outcome is clean.
    ///
    /// Scenario: the exit is asked of an outcome that holds no finding and no failed tool.
    ///
    /// Expected behavior:
    /// - the outcome's exit is the clean one;
    /// - the code of the clean exit is 0.
    #[test]
    fn an_empty_outcome_is_clean() {
        assert_eq!(Outcome::default().exit(), Exit::Clean);
        assert_eq!(Exit::Clean.code(), 0);
    }

    /// A finding exits 1.
    ///
    /// Scenario: the exit is asked of an outcome that holds one finding and no failed tool.
    ///
    /// Expected behavior:
    /// - the outcome's exit is that of findings;
    /// - the code of that exit is 1.
    #[test]
    fn a_finding_exits_one() {
        let outcome = Outcome::found(vec![finding("a.rs")]);

        assert_eq!(outcome.exit(), Exit::Findings);
        assert_eq!(Exit::Findings.code(), 1);
    }

    /// A failed tool alone exits 2.
    ///
    /// Scenario: the exit is asked of an outcome that holds one tool's failure and no finding.
    ///
    /// Expected behavior:
    /// - the outcome's exit is that of a failed tool;
    /// - the code of that exit is 2.
    #[test]
    fn a_failed_tool_alone_exits_two() {
        let outcome = Outcome::failed(failure());

        assert_eq!(outcome.exit(), Exit::ToolFailed);
        assert_eq!(Exit::ToolFailed.code(), 2);
    }

    /// A finding outranks a failed tool.
    ///
    /// Scenario: an outcome that holds one tool's failure absorbs an outcome that holds one finding, and its exit is asked.
    ///
    /// Expected behavior:
    /// - the outcome's exit is that of findings;
    /// - the outcome holds both, 1 finding and 1 failure.
    #[test]
    fn a_finding_outranks_a_failed_tool() {
        let mut outcome = Outcome::failed(failure());
        outcome.absorb(Outcome::found(vec![finding("a.rs")]));

        assert_eq!(outcome.exit(), Exit::Findings);
        assert_eq!((outcome.findings.len(), outcome.failures.len()), (1, 1));
    }

    /// Settling sorts the findings by path, and drops repeats.
    ///
    /// Scenario: an outcome holds three findings that differ by their path alone, at `b.rs`, at `a.rs` and at `b.rs` again, and is settled.
    ///
    /// Expected behavior:
    /// - the paths of the findings are `a.rs` and then `b.rs`, each once.
    #[test]
    fn settling_sorts_by_path_and_drops_repeats() {
        let mut outcome = Outcome::found(vec![finding("b.rs"), finding("a.rs"), finding("b.rs")]);

        outcome.settle();

        let paths: Vec<&str> = outcome.findings.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["a.rs", "b.rs"]);
    }

    /// A sentence gains a capital and a full stop, and loses its line breaks.
    ///
    /// Scenario: four texts are made sentences: one that opens in lower case and ends with a colon, one of two lines, one that is a sentence already, and one of two spaces.
    ///
    /// Expected behavior:
    /// - ``to inherit `lints`, add:`` gives ``To inherit `lints`, add.``, without its colon;
    /// - `two` and `lines`, on a line each, give `Two lines.`;
    /// - `Done.` gives `Done.`;
    /// - the two spaces give the empty text.
    #[test]
    fn a_sentence_gains_a_capital_and_a_full_stop_and_loses_line_breaks() {
        assert_eq!(
            sentence("to inherit `lints`, add:"),
            "To inherit `lints`, add."
        );
        assert_eq!(sentence("two\nlines"), "Two lines.");
        assert_eq!(sentence("Done."), "Done.");
        assert_eq!(sentence("  "), "");
    }

    /// A path under the root is shown from the root.
    ///
    /// Scenario: three paths are shown against the root `/work/tree`: one under it, one that is already from the root, and one outside it.
    ///
    /// Expected behavior:
    /// - `/work/tree/src/a.rs` is shown as `src/a.rs`;
    /// - `src/a.rs` is shown as it is;
    /// - `/elsewhere/a.rs` is shown as it is.
    #[test]
    fn a_path_under_the_root_is_shown_from_the_root() {
        let root = Path::new("/work/tree");

        assert_eq!(relative("/work/tree/src/a.rs", root), "src/a.rs");
        assert_eq!(relative("src/a.rs", root), "src/a.rs");
        assert_eq!(relative("/elsewhere/a.rs", root), "/elsewhere/a.rs");
    }
}
