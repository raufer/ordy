// SPDX-License-Identifier: MIT OR Apache-2.0
//! `UNSAFE-001` and `LINTS-002` over the three samples of
//! `cases/source/forms.txt`, a Rust file, a Python file and a stub: what
//! the real ast-grep printed for them, with the stage's rules, is read here
//! and held to what each lint says.

use std::collections::BTreeMap;

use xtask::finding::Finding;
use xtask::stages::source::scenario::Language;
use xtask::stages::source::{suppression, unsafe_code};
use xtask::syntax::found::read;

const WORD: &str =
    "The file spells `unsafe` here, and no file of a crate or a tool of this workspace may.";
const LOWERED: &str = "The attribute lowers `unsafe_code`, the compiler's lint by which the workspace refuses `unsafe`.";
const INNER: &str = "An inner `allow` silences its lints for a whole module or crate, and does not fail once nothing fires.";
const CONDITIONED: &str = "The `cfg_attr` gives an `allow`, or an `expect` that names no reason, which Clippy judges only in a build that meets the condition.";
const SKIPPED: &str = "The attribute tells rustfmt to pass over what it stands on, and no comment on its line says why.";
const UNSAID: &str =
    "The comment silences a tool of the member, and no comment on the line above it says why.";

/// The findings of both lints for one sample, as `(lint, line, message)`,
/// in the order of the lines.
fn found(sample: &str, language: Language) -> Vec<(String, u32, String)> {
    let case = include_str!("../cases/source/forms.txt");
    let (samples, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let sources: BTreeMap<&str, &str> = samples
        .split("=== ")
        .skip(1)
        .filter_map(|section| section.split_once('\n'))
        .collect();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    let matches = read(printed).remove(sample).unwrap_or_default();
    let source = sources.get(sample).copied().unwrap_or_default();
    let mut findings: Vec<Finding> = unsafe_code::findings(sample, &matches);
    findings.extend(suppression::findings(sample, &matches, source, language));
    findings.sort_by(|left, right| (left.line, &left.lint).cmp(&(right.line, &right.lint)));
    findings
        .into_iter()
        .map(|finding| (finding.lint, finding.line, finding.message))
        .collect()
}

fn at(id: &str, line: u32, message: &str) -> (String, u32, String) {
    (id.to_owned(), line, message.to_owned())
}

/// Each place where a Rust file spells `unsafe` or lowers its refusal, and
/// each suppression in a form that Clippy does not refuse, is one finding
/// at its line.
///
/// Scenario: ast-grep's matches over `forms.rs`: an inner `allow` with a
/// reason and an inner `cfg_attr` that gives `allow`; `unsafe` as a block,
/// a function, an `impl`, a trait, an `extern` block with the word and one
/// without, a function's type, an attribute, and a token of a macro's
/// arguments; the word in a string, a comment, a name and a string given to
/// a macro; `expect`, a nested `cfg_attr` that gives `allow`, and `warn`,
/// each of `unsafe_code`; `deny` of it, and an `expect` of another lint
/// whose name holds the word; an inner `allow` in a `mod`; a `cfg_attr`
/// that gives `expect` with no reason, one with its reason, and one whose
/// condition holds the word `allow`; an outer `allow` and an `expect` with
/// no reason and no condition; and `rustfmt::skip` alone, with a comment
/// after it, under a `cfg_attr`, and with an empty comment.
///
/// Expected behavior:
/// - nine `UNSAFE-001` findings for the word, at lines 9 to 34, and three
///   for the attributes that lower the lint, at lines 46, 49 and 52;
/// - eight `LINTS-002` findings: the two inner `allow`s, the three
///   `cfg_attr`s that give `allow` or a bare `expect`, the one at line 49
///   being a finding of both lints, and the three `rustfmt::skip` with no
///   words beside them;
/// - the string, the comment, the names, `deny`, the other lint, the
///   `expect` with its reason under a condition, the condition that holds
///   the word, and the skip with its reason are no finding;
/// - the outer `allow` and the bare `expect` with no condition are no
///   finding here: they are Clippy's.
#[test]
fn each_place_of_unsafe_and_each_suppression_that_clippy_does_not_refuse_is_one_finding() {
    assert_eq!(
        found("forms.rs", Language::Rust),
        [
            at("LINTS-002", 5, INNER),
            at("LINTS-002", 6, CONDITIONED),
            at("UNSAFE-001", 9, WORD),
            at("UNSAFE-001", 12, WORD),
            at("UNSAFE-001", 16, WORD),
            at("UNSAFE-001", 18, WORD),
            at("UNSAFE-001", 20, WORD),
            at("UNSAFE-001", 24, WORD),
            at("UNSAFE-001", 28, WORD),
            at("UNSAFE-001", 30, WORD),
            at("UNSAFE-001", 34, WORD),
            at("UNSAFE-001", 46, LOWERED),
            at("LINTS-002", 49, CONDITIONED),
            at("UNSAFE-001", 49, LOWERED),
            at("UNSAFE-001", 52, LOWERED),
            at("LINTS-002", 62, INNER),
            at("LINTS-002", 65, CONDITIONED),
            at("LINTS-002", 80, SKIPPED),
            at("LINTS-002", 86, SKIPPED),
            at("LINTS-002", 89, SKIPPED),
        ]
    );
}

/// A directive of Python that silences a tool with no comment on the line
/// above it is one finding at its line.
///
/// Scenario: ast-grep's matches over `forms.py`: `noqa` and `pyright:
/// ignore` with their codes after a blank line and after a line of code;
/// each again under a comment that says why; `type: ignore` with its code
/// after a blank line; `fmt: off` after a blank line and `fmt: skip` under
/// a comment; the word `noqa` in a string and in a comment with no mark
/// before it; and `NOQA` in capitals, a blank line below a comment.
///
/// Expected behavior:
/// - five `LINTS-002` findings in the file's first 33 lines, at lines 4,
///   5, 13, 15 and 31: a blank line or a line of code above is no reason,
///   and neither is a comment two lines above;
/// - the three directives under a comment are no finding, nor the string,
///   nor the comment that only speaks of the word.
#[test]
fn a_python_directive_with_no_comment_on_the_line_above_is_one_finding() {
    let first: Vec<(String, u32, String)> = found("forms.py", Language::Python)
        .into_iter()
        .filter(|(_, line, _)| *line <= 33)
        .collect();

    assert_eq!(
        first,
        [
            at("LINTS-002", 4, UNSAID),
            at("LINTS-002", 5, UNSAID),
            at("LINTS-002", 13, UNSAID),
            at("LINTS-002", 15, UNSAID),
            at("LINTS-002", 31, UNSAID),
        ]
    );
}

/// Each directive of the member's tools is read, directives on lines of
/// their own share the comment above the first, and a comment that turns a
/// tool on again is none.
///
/// Scenario: ast-grep's matches over the lines of `forms.py` from 34 on:
/// `flake8: noqa` and, on the line under it, `isort: off`, with a blank
/// line above the two; `isort: on`; `isort: off` and, under it, `fmt: off`,
/// with a comment above the two; `fmt: on` and `isort: on`; `pyright:
/// basic` and, under it, a rule of pyright set to `false`, with a blank
/// line above; `pyright: strict`; `yapf: disable` after a blank line;
/// `ruff: disable` under that line of code; `ruff: enable`; `noqa` with
/// its code under a comment that holds no word; and `fmt: skip` after a
/// blank line.
///
/// Expected behavior:
/// - eight `LINTS-002` findings, at lines 35, 36, 47, 48, 51, 52, 57 and
///   59: each directive with no comment above it or above the directives
///   over it, a comment with no word being none;
/// - the two directives at lines 41 and 42 are no finding: the comment at
///   line 40 says why for both;
/// - `isort: on`, `fmt: on`, `pyright: strict` and `ruff: enable` are no
///   directive of this lint.
#[test]
fn each_directive_of_the_member_s_tools_is_read_and_stacked_ones_share_a_comment() {
    let rest: Vec<(String, u32, String)> = found("forms.py", Language::Python)
        .into_iter()
        .filter(|(_, line, _)| *line > 33)
        .collect();

    assert_eq!(
        rest,
        [
            at("LINTS-002", 35, UNSAID),
            at("LINTS-002", 36, UNSAID),
            at("LINTS-002", 47, UNSAID),
            at("LINTS-002", 48, UNSAID),
            at("LINTS-002", 51, UNSAID),
            at("LINTS-002", 52, UNSAID),
            at("LINTS-002", 57, UNSAID),
            at("LINTS-002", 59, UNSAID),
        ]
    );
}

/// A stub is read as Python, and the file's licence line is no reason.
///
/// Scenario: ast-grep's matches over `stub.pyi`: `ruff: noqa` with its code
/// on the line under the file's licence line, and `type: ignore` with its
/// code on a line under a comment that says why.
///
/// Expected behavior:
/// - one `LINTS-002` finding, at line 2: the licence line says no why;
/// - the directive under its comment is no finding.
#[test]
fn a_stub_is_read_as_python_and_the_licence_line_is_no_reason() {
    assert_eq!(
        found("stub.pyi", Language::Python),
        [at("LINTS-002", 2, UNSAID)]
    );
}

/// The samples were read with the rules that the stage sends, to the byte.
///
/// Scenario: the command line that the case records for ast-grep, and the
/// stage's own list of rules, joined as the reader joins them.
///
/// Expected behavior:
/// - the recorded command line holds the stage's rules whole: a rule that
///   changes, joins or leaves the list changes a recorded byte.
#[test]
fn the_forms_were_read_with_the_rules_that_the_stage_sends() {
    let case = include_str!("../cases/source/forms.txt");
    let rules = xtask::syntax::set(&xtask::stages::source::RULES).replace('\n', "\\n");

    assert!(case.contains(&format!(" --inline-rules {rules} --json=stream -- ")));
}
