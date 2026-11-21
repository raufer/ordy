// SPDX-License-Identifier: MIT OR Apache-2.0
//! A suppression names its lint and its reason, in place, in one form
//! (`LINTS-002`): what silences a lint or a tool in another form, or gives
//! no reason where it stands, is a finding at its line.
//!
//! **In Rust** the one form is `#[expect(<lint>, reason = "…")]`, on the
//! item where the lint fires, and a reason is a string that holds, once its
//! escapes are taken out, a letter or a
//! digit in it, of any script. A finding is:
//!
//! - every `allow`, and every `expect` that names no reason, wherever it
//!   stands and whatever a `cfg` says: inner or outer, on an item or a
//!   statement, and given by a `cfg_attr` to any depth, whose first
//!   argument is its condition whatever it is written as
//!   ([`crate::syntax::rust::SILENCED`]). A `warn` is none: it silences
//!   nothing under `verify`, which denies warnings;
//! - a `cfg` or a `cfg_attr` whose condition names `clippy`, and a call of
//!   `cfg!` that names it, by whatever path the macro is named
//!   ([`crate::syntax::rust::HIDDEN`]): what stands under it is never
//!   shown to Clippy, a suppression by another road;
//! - `rustfmt::skip`, in any of its forms, with no `//` comment after it on
//!   its own line that says why ([`crate::syntax::rust::UNFORMATTED`]). A
//!   tool's skip names no lint; its reason stands beside it.
//!
//! Clippy, as the workspace sets it, reports the first of these too for
//! what a build applies (`allow_attributes`,
//! `allow_attributes_without_reason`), so such a fault is named twice, and
//! both stand: Clippy sees what a macro writes, and this lint sees what no
//! build of `verify` applies, as an attribute under a `cfg` that the build
//! does not meet, in a file that no `mod` line declares, or with a reason
//! of no word. A fault named twice is the price of no gap between the two.
//!
//! **In Python** the member's form is a directive that names its code, on
//! the line it applies to, under a comment that says why
//! ([`crate::syntax::python::SILENCED`]). The directives are those of the
//! member's tools: Ruff's (`noqa`; `ruff:` or `flake8:` with `noqa` or
//! `disable`; `isort:` with `skip`, `skip_file` or `off`), its formatter's
//! (`fmt: off`, `fmt: skip`, `yapf: disable`) and pyright's (`pyright:`
//! with `ignore`, `basic`, `standard` or a rule set to a value, among
//! whatever settings its commas part), in a Python file or a stub. Ruff
//! refuses a directive that names no code (`PGH003`, `PGH004`) and one that
//! silences nothing (`RUF100`), and pyright one that silences nothing; this
//! lint holds two things that no tool of the member asks for:
//!
//! - the one spelling for pyright: `# type: ignore`, with or without a
//!   code, is a finding, and `# pyright: ignore[<rule>]` is written;
//! - the reason: a comment with a letter or a digit in it, on the line
//!   directly above the directive. Directives that stand on lines of their
//!   own, one under the other, share the comment above the first. No
//!   reason: the file's licence line; a line that opens with `#!`; the line
//!   that states the file's encoding, which is one of the file's first two
//!   lines in Python's own form and no line elsewhere; and a comment that a
//!   tool reads as addressed to it
//!   ([`crate::syntax::python::ADDRESSED`]), as `# fmt: on` and `# pragma:
//!   no cover` are. A sentence that only speaks of an encoding, or only
//!   opens with a tool's name, is a reason like any other.
//!
//! **What a reader of syntax does not see,** and this lint therefore does
//! not hold: whether the words of a reason say anything; a suppression that
//! a macro writes; a lint lowered in a manifest, in a tool's own
//! configuration or on a command line, which `LINTS-001` and review hold;
//! and the attributes inside a doc test, which silence the example alone.
//! A comment that tells ast-grep to pass over a line silences nothing here,
//! since the reader spells it otherwise in the copy that it reads
//! ([`crate::syntax::copy`]). A dismissal of the semantic tier is that
//! tier's own.
//!
//! A finding of this lint is mended and never listed in `known.toml`.

use crate::finding::Finding;
use crate::stages::source::scenario::Language;
use crate::syntax::copy::slice;
use crate::syntax::found::Match;

/// The id of a suppression in another form, or with no reason in place.
pub const LINT: &str = "LINTS-002";

/// What to do about an attribute of Rust that silences a lint.
const ONE_FORM: &str = "Write `#[expect(<lint>, reason = \"…\")]` on the item where the lint fires, with a reason that says why, or mend what it silenced.";

/// Returns a finding for each suppression of the file at `path` that this
/// lint refuses, from the matches of the file and its text as the tree
/// spells it.
#[must_use]
pub fn findings(path: &str, matches: &[Match], source: &str, language: Language) -> Vec<Finding> {
    matches
        .iter()
        .filter_map(|found| {
            let text = slice(source, found.start, found.end);
            let (message, fix) = match language {
                Language::Rust if found.is("silenced") => (silenced(text), ONE_FORM),
                Language::Rust if found.is("hidden") => (
                    "The condition names `clippy`, so Clippy is never shown what stands under it: a suppression by another road.",
                    "Remove the condition, and suppress a lint where it fires with `#[expect(<lint>, reason = \"…\")]`.",
                ),
                Language::Rust if found.is("unformatted") && !said_after(source, found.end) => (
                    "The attribute tells rustfmt to pass over what it stands on, and no comment on its line says why.",
                    "Say why in a `//` comment after the attribute, on its own line, or remove the attribute.",
                ),
                Language::Python if found.is("silenced") && of_another_spelling(text) => (
                    "The comment silences pyright in the spelling `# type: ignore`, and the member's one form for pyright is `# pyright: ignore[<rule>]`.",
                    "Write `# pyright: ignore[<rule>]` in its place, under a comment that says why.",
                ),
                Language::Python if found.is("silenced") && !said_above(source, matches, found.line) => (
                    "The comment silences a tool of the member, and no comment on the line above it says why.",
                    "Say why in a comment on the line directly above, or remove the directive and mend what it silenced.",
                ),
                Language::Rust | Language::Python => return None,
            };
            Some(Finding::new(LINT, path, found.line, message, fix))
        })
        .collect()
}

/// What happened, for an attribute of Rust that silences a lint in another
/// form than the one: `attribute` is its text.
fn silenced(attribute: &str) -> &'static str {
    let named = attribute.strip_prefix("r#").unwrap_or(attribute);
    if named.starts_with("allow") {
        "The `allow` silences its lints, and does not fail once nothing fires."
    } else if named.starts_with("expect") {
        "The `expect` names no reason: a reason is a string with a word in it."
    } else {
        "The `cfg_attr` gives an `allow`, or an `expect` that names no reason."
    }
}

/// Whether `words` hold a letter or a digit.
fn worded(words: &str) -> bool {
    words.chars().any(char::is_alphanumeric)
}

/// Whether a `//` comment with a word follows the attribute that ends at
/// the byte `end` of `source`, on the attribute's own line.
fn said_after(source: &str, end: u64) -> bool {
    usize::try_from(end)
        .ok()
        .and_then(|end| source.get(end..))
        .and_then(|rest| rest.lines().next())
        .map(|line| line.trim_start_matches(']').trim_start())
        .and_then(|after| after.strip_prefix("//"))
        .is_some_and(worded)
}

/// Whether the comment `comment` of Python holds `type: ignore` after a
/// `#`: the spelling that the member does not use for pyright.
fn of_another_spelling(comment: &str) -> bool {
    comment.split('#').any(|part| {
        part.trim_start()
            .strip_prefix("type:")
            .is_some_and(|rest| rest.trim_start().starts_with("ignore"))
    })
}

/// What opens the comment that states a file's licence, which is no reason.
const LICENCE: &str = "SPDX-License-Identifier";

/// Whether the words of a comment, after its `#`, say why: they hold a
/// letter or a digit, and do not open the file's licence line.
fn says_why(words: &str) -> bool {
    worded(words) && !words.starts_with(LICENCE)
}

/// Whether the line `at` of `source`, counted from one and known to be a
/// comment, is one that Python reads as stating the file's encoding: the
/// file's first line, or its second under a first that is empty or a
/// comment, holding `coding`, then `:` or `=`, then a name.
fn encodes(source: &str, at: u32) -> bool {
    let mut lines = source.lines();
    let first = lines.next().unwrap_or_default();
    let line = match at {
        1 => first,
        2 if first.trim().is_empty() || first.trim_start().starts_with('#') => {
            lines.next().unwrap_or_default()
        }
        _ => return false,
    };
    let of_a_name = |letter: char| letter.is_ascii_alphanumeric() || "-_.".contains(letter);
    line.match_indices("coding").any(|(found, word)| {
        line.get(found + word.len()..)
            .and_then(|rest| rest.strip_prefix([':', '=']))
            .is_some_and(|name| name.trim_start_matches([' ', '\t']).starts_with(of_a_name))
    })
}

/// Whether a comment that says why stands above the directive at the line
/// `line` of `source`, counted from one: on the line directly above, or
/// above the directives that stand on lines of their own between the two.
/// `matches` are the file's, which say which lines hold a directive.
fn said_above(source: &str, matches: &[Match], line: u32) -> bool {
    let mut above = line.checked_sub(1).filter(|above| *above > 0);
    while let Some(at) = above {
        let text = usize::try_from(at - 1)
            .ok()
            .and_then(|index| source.lines().nth(index));
        let Some(words) = text.and_then(|text| text.trim_start().strip_prefix('#')) else {
            return false;
        };
        let read_as = |fact: &str| {
            matches
                .iter()
                .any(|found| found.is(fact) && found.line == at)
        };
        if read_as("silenced") {
            above = at.checked_sub(1).filter(|above| *above > 0);
            continue;
        }
        return !words.starts_with('!')
            && says_why(words.trim())
            && !read_as("addressed")
            && !encodes(source, at);
    }
    false
}
