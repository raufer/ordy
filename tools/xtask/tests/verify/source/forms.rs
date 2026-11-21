// SPDX-License-Identifier: MIT OR Apache-2.0
//! `UNSAFE-001`, `LINTS-002` and the stage's own judgment of where code
//! enters a crate, over the samples of `cases/source/forms.txt`, a Rust
//! file, a Python file, a stub and three scripts: what the real ast-grep
//! printed for them, with the stage's rules, is read here and held to what
//! each judgment says. The spellings that the compiler takes for the same
//! things are held in `spellings.rs`, over the same samples.

use std::collections::BTreeMap;

use xtask::finding::Finding;
use xtask::stages::source::scenario::Language;
use xtask::stages::source::walk::Target;
use xtask::stages::source::{entry, suppression, unsafe_code};
use xtask::syntax::found::{Match, read};

pub(super) const WORD: &str =
    "The file spells `unsafe` here, and no file of a crate or a tool of this workspace may.";
pub(super) const LOWERED: &str = "The attribute lowers `unsafe_code`, the compiler's lint by which the workspace refuses `unsafe`.";
pub(super) const DOC_TEST: &str = "A doc test spells `unsafe` here: rustdoc compiles and runs this block, and the workspace's denial of `unsafe_code` does not reach it.";
const ALLOWED: &str = "The `allow` silences its lints, and does not fail once nothing fires.";
pub(super) const BARE: &str =
    "The `expect` names no reason: a reason is a string with a word in it.";
pub(super) const CONDITIONED: &str =
    "The `cfg_attr` gives an `allow`, or an `expect` that names no reason.";
pub(super) const HIDDEN: &str = "The condition names `clippy`, so Clippy is never shown what stands under it: a suppression by another road.";
const SKIPPED: &str = "The attribute tells rustfmt to pass over what it stands on, and no comment on its line says why.";
const UNSAID: &str =
    "The comment silences a tool of the member, and no comment on the line above it says why.";
const SPELT: &str = "The comment silences pyright in the spelling `# type: ignore`, and the member's one form for pyright is `# pyright: ignore[<rule>]`.";

/// The matches of one sample, and its text.
pub(super) fn sample(name: &str) -> (Vec<Match>, &'static str) {
    let case = include_str!("../cases/source/forms.txt");
    let (samples, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let sources: BTreeMap<&str, &str> = samples
        .split("=== ")
        .skip(1)
        .filter_map(|section| section.split_once('\n'))
        .collect();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    (
        read(printed).remove(name).unwrap_or_default(),
        sources.get(name).copied().unwrap_or_default(),
    )
}

/// The findings of both lints for one sample, as `(lint, line, message)`,
/// in the order of the lines.
pub(super) fn found(name: &str, language: Language) -> Vec<(String, u32, String)> {
    let (matches, source) = sample(name);
    let mut findings: Vec<Finding> = suppression::findings(name, &matches, source, language);
    if language == Language::Rust {
        findings.extend(unsafe_code::findings(name, &matches, source));
    }
    findings.sort_by(|left, right| (left.line, &left.lint).cmp(&(right.line, &right.lint)));
    findings
        .into_iter()
        .map(|finding| (finding.lint, finding.line, finding.message))
        .collect()
}

/// The findings of `found` whose line is from `first` to `last`.
pub(super) fn between(
    found: Vec<(String, u32, String)>,
    first: u32,
    last: u32,
) -> Vec<(String, u32, String)> {
    found
        .into_iter()
        .filter(|(_, line, _)| (first..=last).contains(line))
        .collect()
}

pub(super) fn at(id: &str, line: u32, message: &str) -> (String, u32, String) {
    (id.to_owned(), line, message.to_owned())
}

/// Each place where a Rust file spells `unsafe` or lowers its refusal, and
/// each suppression in another form than an `expect` with its reason, is
/// one finding at its line.
///
/// Scenario: ast-grep's matches over the first ninety lines of `forms.rs`:
/// an inner `allow` with a reason and an inner `cfg_attr` that gives
/// `allow`; `unsafe` as a block, a function, an `impl`, a trait, an
/// `extern` block with the word and one without, a function's type, an
/// attribute, and a token of a macro's arguments; the word in a string, a
/// comment, a name and a string given to a macro; `expect` with its
/// reason, a nested `cfg_attr` that gives `allow`, and `warn`, each of
/// `unsafe_code`; `deny` of it, and an `expect` of another lint whose name
/// holds the word; an inner `allow` in a `mod`; a `cfg_attr` that gives
/// `expect` with no reason, one with its reason, and one whose condition
/// holds the word `allow` in a string; an outer `allow` and an `expect`
/// with no reason; and `rustfmt::skip` alone, with a comment after it,
/// under a `cfg_attr`, and with an empty comment.
///
/// Expected behavior:
/// - nine `UNSAFE-001` findings for the word, at lines 9 to 34, and three
///   for the attributes that lower the lint, at lines 46, 49 and 52;
/// - ten `LINTS-002` findings: the two inner `allow`s and the outer one;
///   the three `cfg_attr`s that give `allow` or a bare `expect`, the one
///   at line 49 being a finding of both lints; the `expect` with no
///   reason; and the three `rustfmt::skip` with no word beside them;
/// - the string, the comment, the names, `deny`, the other lint, each
///   `expect` with its reason, the condition that holds the word, `warn`
///   as a suppression, and the skip with its reason are no finding.
#[test]
fn each_place_of_unsafe_and_each_suppression_in_another_form_is_one_finding() {
    assert_eq!(
        between(found("forms.rs", Language::Rust), 1, 90),
        [
            at("LINTS-002", 5, ALLOWED),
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
            at("LINTS-002", 62, ALLOWED),
            at("LINTS-002", 65, CONDITIONED),
            at("LINTS-002", 74, ALLOWED),
            at("LINTS-002", 77, BARE),
            at("LINTS-002", 80, SKIPPED),
            at("LINTS-002", 86, SKIPPED),
            at("LINTS-002", 89, SKIPPED),
        ]
    );
}

/// A raw name is the name, a reason is a string with a word in it, a
/// condition that names `clippy` is a suppression, and the keyword is found
/// past a comment.
///
/// Scenario: ast-grep's matches over lines 91 to 134 of `forms.rs`: an
/// inner `r#allow`; `r#expect` of `r#unsafe_code` with its reason; a
/// `cfg_attr` that gives `r#allow`; an `expect` whose reason is the empty
/// string, and one under a `cfg_attr` whose reason is three spaces; an
/// `expect` whose reason is a raw string; a `cfg_attr` whose condition is
/// named `allow`; `cfg(not(clippy))`, a `cfg_attr` whose condition is
/// `clippy`, and a call of `cfg!(clippy)`; a `cfg_attr` that gives an
/// `expect` of a lint of Clippy's, with its reason; `rustfmt::skip` with a
/// block comment after it, and with a comment of dashes; and a trait whose
/// `unsafe` stands after a comment.
///
/// Expected behavior:
/// - `LINTS-002` at the raw `allow`, at the `cfg_attr` that gives one, at
///   both reasons of no word, at the three conditions that name `clippy`,
///   and at both skips: a block comment and a comment of no word are no
///   reason;
/// - `UNSAFE-001` at the raw `expect` of the raw lint, as lowered, and at
///   the trait, for the word;
/// - the raw string's reason, the condition named `allow` and the lint of
///   Clippy's are no finding.
#[test]
fn a_raw_name_a_reason_of_no_word_and_a_condition_that_names_clippy_are_found() {
    assert_eq!(
        between(found("forms.rs", Language::Rust), 91, 134),
        [
            at("LINTS-002", 93, ALLOWED),
            at("UNSAFE-001", 96, LOWERED),
            at("LINTS-002", 99, CONDITIONED),
            at("LINTS-002", 102, BARE),
            at("LINTS-002", 105, CONDITIONED),
            at("LINTS-002", 114, HIDDEN),
            at("LINTS-002", 117, HIDDEN),
            at("LINTS-002", 121, HIDDEN),
            at("LINTS-002", 127, SKIPPED),
            at("LINTS-002", 130, SKIPPED),
            at("UNSAFE-001", 133, WORD),
        ]
    );
}

/// The word in a doc test is a finding, and in a block that rustdoc does
/// not compile it is none.
///
/// Scenario: ast-grep's matches over the doc at lines 135 to 154 of
/// `forms.rs`: a fence that states no language and holds the word; a
/// fence that states `text` and holds it; a fence that states
/// `rust,no_run`, whose hidden line holds the word and whose second line
/// holds the raw name `r#unsafe`; a fence that states `ignore` and holds
/// it; and an indented block that holds it. Then the doc at lines 174 to
/// 178: a fence that states `rust,ignore` and holds the word.
///
/// Expected behavior:
/// - three `UNSAFE-001` findings, at lines 138, 146 and 154: the fence of
///   no language, the hidden line of the fence that rustdoc compiles and
///   does not run, and the indented block;
/// - the `text` fence, the `ignore` fence and the raw name are no finding;
/// - the fence that states `rust,ignore` is no finding: rustdoc reads it as
///   Rust and does not compile it.
#[test]
fn the_word_in_a_doc_test_is_a_finding_and_in_a_block_that_rustdoc_does_not_compile_is_none() {
    assert_eq!(
        between(found("forms.rs", Language::Rust), 135, 156),
        [
            at("UNSAFE-001", 138, DOC_TEST),
            at("UNSAFE-001", 146, DOC_TEST),
            at("UNSAFE-001", 154, DOC_TEST),
        ]
    );
    assert_eq!(between(found("forms.rs", Language::Rust), 173, 180), []);
}

/// Code enters a crate only from a file that ends in `.rs` inside the
/// crate's folder: any other `include!` or `path` is the stage's own
/// finding.
///
/// Scenario: ast-grep's matches over lines 157 to 172 of `forms.rs`, read
/// as the file `crates/a/src/forms.rs` of a crate in `crates/a`, whose root
/// holds no target directory of cargo's:
/// `include!` of a Rust file beside it, of a file that ends in `.inc`, and
/// of what `concat!` builds; `include_str!`; and a `path` attribute that
/// names a Rust file beside it, one two folders up, one that ends in
/// `.inc` under a `cfg_attr`, and one a folder up.
///
/// Expected behavior:
/// - four `[source]` findings, exactly the lines below: the two files that
///   end in `.inc`, by their names; what is no one string literal; and the
///   file two folders up, which lies outside the crate;
/// - the Rust file beside it, the one a folder up, which is inside the
///   crate, and `include_str!` are no finding.
#[test]
fn code_that_enters_a_crate_from_a_file_the_stage_does_not_read_is_the_stage_s_own_finding() {
    let (matches, source) = sample("forms.rs");
    let said = |what: &str, from: &str| {
        format!(
            "The {what} brings code into the crate from {from}, and the stage reads no such file: code enters a crate only from a file that ends in `.rs` inside the crate's folder and outside cargo's own target directory."
        )
    };

    let found: Vec<(String, u32, String, String)> = entry::findings(
        "crates/a/src/forms.rs",
        "crates/a",
        Target::Source,
        &matches,
        source,
    )
    .into_iter()
    .filter(|finding| finding.line <= 172)
    .map(|finding| (finding.lint, finding.line, finding.message, finding.fix))
    .collect();

    let fix = "Put the code in a file that ends in `.rs` inside the crate's folder, and declare it with a `mod` line. A crate that must include generated code is given its exception in the change that brings it.";
    let expected: Vec<(String, u32, String, String)> = [
        (158, said("`include!`", "`forms.inc`")),
        (
            159,
            said("`include!`", "what is no one plain string literal"),
        ),
        (165, said("`path` attribute", "`../../outside.rs`")),
        (168, said("`path` attribute", "`forms.inc`")),
    ]
    .into_iter()
    .map(|(line, message)| ("source".to_owned(), line, message, fix.to_owned()))
    .collect();
    assert_eq!(found, expected);
}

/// A directive of Python that silences a tool with no comment on the line
/// above it is one finding at its line, and `type: ignore` is a finding of
/// its spelling.
///
/// Scenario: ast-grep's matches over the first 33 lines of `forms.py`:
/// `noqa` and `pyright: ignore` with their codes after a blank line and
/// after a line of code; each again under a comment that says why; `type:
/// ignore` with its code after a blank line; `fmt: off` after a blank line
/// and `fmt: skip` under a comment; the word `noqa` in a string and in a
/// comment with no mark before it; and `NOQA` in capitals, a blank line
/// below a comment.
///
/// Expected behavior:
/// - four `LINTS-002` findings of a directive with no reason, at lines 4,
///   5, 15 and 31: a blank line or a line of code above is no reason, and
///   neither is a comment two lines above;
/// - one of the spelling, at line 13: `type: ignore` is not the member's
///   form for pyright;
/// - the three directives under a comment are no finding, nor the string,
///   nor the comment that only speaks of the word.
#[test]
fn a_python_directive_with_no_comment_on_the_line_above_is_one_finding() {
    assert_eq!(
        between(found("forms.py", Language::Python), 1, 33),
        [
            at("LINTS-002", 4, UNSAID),
            at("LINTS-002", 5, UNSAID),
            at("LINTS-002", 13, SPELT),
            at("LINTS-002", 15, UNSAID),
            at("LINTS-002", 31, UNSAID),
        ]
    );
}

/// Each directive of the member's tools is read, directives on lines of
/// their own share the comment above the first, and a comment that turns a
/// tool on again is none.
///
/// Scenario: ast-grep's matches over lines 34 to 59 of `forms.py`:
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
    assert_eq!(
        between(found("forms.py", Language::Python), 34, 59),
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

/// Every setting of a pyright comment is read, and a line that says no why
/// is no reason: a comment addressed to a tool, and a comment of no word.
///
/// Scenario: ast-grep's matches over lines 60 to 76 of `forms.py`: a
/// pyright comment that sets `strict` and then a rule to `false`, after a
/// blank line; `noqa` with its code under a comment in the form of an
/// encoding line, which stands at the file's line 63, under `fmt: on`,
/// under `pragma: no cover`, and under a comment of dashes; and `type:
/// ignore` with its code under a comment that says why.
///
/// Expected behavior:
/// - four `LINTS-002` findings of a directive with no reason, at lines 61,
///   67, 70 and 73;
/// - the directive at line 64 is no finding: a line states a file's
///   encoding among its first two lines and nowhere else, so the comment
///   above it is a comment like any other;
/// - one of the spelling, at line 76, whatever stands above it.
#[test]
fn every_setting_of_a_pyright_comment_is_read_and_a_line_that_says_no_why_is_no_reason() {
    assert_eq!(
        between(found("forms.py", Language::Python), 60, 76),
        [
            at("LINTS-002", 61, UNSAID),
            at("LINTS-002", 67, UNSAID),
            at("LINTS-002", 70, UNSAID),
            at("LINTS-002", 73, UNSAID),
            at("LINTS-002", 76, SPELT),
        ]
    );
}

/// A sentence that speaks of an encoding, or opens with a tool's name, is
/// a reason, and a comment that a tool reads as addressed to it is none.
///
/// Scenario: ast-grep's matches over lines 77 to 88 of `forms.py`: `noqa`
/// with its code under a sentence that holds `encoding=`; `pyright: ignore`
/// with its rule under a sentence that opens `Type:`; and `noqa` with its
/// code under a comment that opens `pyright:` in small letters and goes on
/// in words, and under `pylint: disable=invalid-name`.
///
/// Expected behavior:
/// - the first two are no finding: each sentence says why;
/// - two `LINTS-002` findings, at lines 85 and 88: pyright reads any
///   comment that opens `pyright:`, and pylint the other, so neither says
///   why to a reader.
#[test]
fn a_sentence_is_a_reason_and_a_comment_that_a_tool_reads_is_none() {
    assert_eq!(
        between(found("forms.py", Language::Python), 77, 88),
        [at("LINTS-002", 85, UNSAID), at("LINTS-002", 88, UNSAID)]
    );
}

/// The line that states a file's encoding is one of its first two lines,
/// in Python's own form, and is no reason.
///
/// Scenario: ast-grep's matches over two scripts, each with `ruff: noqa`
/// and its code at line 3. In `encoded.py` line 1 opens with `#!` and line
/// 2 is `# -*- coding: utf-8 -*-`. In `second.py` line 1 is code and line
/// 2 is a comment that holds `fileencoding=utf-8`.
///
/// Expected behavior:
/// - one `LINTS-002` finding in `encoded.py`, at line 3: Python reads its
///   second line as the file's encoding, under a first line that is a
///   comment;
/// - no finding in `second.py`: under a first line of code Python reads no
///   encoding from the second, which is a comment like any other.
#[test]
fn an_encoding_line_among_the_first_two_is_no_reason_and_elsewhere_it_is_a_comment() {
    assert_eq!(
        found("encoded.py", Language::Python),
        [at("LINTS-002", 3, UNSAID)]
    );
    assert_eq!(found("second.py", Language::Python), []);
}

/// A stub is read as Python, and neither the file's licence line nor a
/// line that opens with `#!` is a reason.
///
/// Scenario: ast-grep's matches over `stub.pyi`: `ruff: noqa` with its code
/// on the line under the file's licence line, and `pyright: ignore` with
/// its rule on a line under a comment that says why; and over
/// `shebang.py`: `ruff: noqa` with its code on the line under `#!`.
///
/// Expected behavior:
/// - one `LINTS-002` finding in the stub, at line 2: the licence line says
///   no why; the directive under its comment is no finding;
/// - one in the script, at line 2.
#[test]
fn a_stub_is_read_as_python_and_the_licence_line_is_no_reason() {
    assert_eq!(
        found("stub.pyi", Language::Python),
        [at("LINTS-002", 2, UNSAID)]
    );
    assert_eq!(
        found("shebang.py", Language::Python),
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
