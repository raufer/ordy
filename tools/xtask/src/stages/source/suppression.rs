// SPDX-License-Identifier: MIT OR Apache-2.0
//! A suppression names its lint and its reason, in place, in one form
//! (`LINTS-002`): what silences a lint or a tool in another form, or gives
//! no reason where it stands, is a finding at its line.
//!
//! **In Rust** the one form is `#[expect(<lint>, reason = "…")]`, on the
//! item where the lint fires. Clippy holds part of that, and this lint the
//! rest:
//!
//! - Clippy's, denied by the workspace: an `allow` that a build applies
//!   outside an inner attribute (`allow_attributes`), and an `allow` or an
//!   `expect` that a build applies and that names no reason
//!   (`allow_attributes_without_reason`). Clippy judges an attribute after
//!   the build has weighed every condition, so one that a `cfg` or a
//!   `cfg_attr` keeps out of the build is never put to it.
//! - This lint's ([`crate::syntax::rust::SILENCED`]): an inner `allow`,
//!   with or without a reason, which Clippy takes for no `allow` once it
//!   names one; and under a `cfg_attr`, inner or outer and to any depth, an
//!   `allow`, or an `expect` that names no reason, whatever the condition.
//! - This lint's too ([`crate::syntax::rust::UNFORMATTED`]):
//!   `rustfmt::skip`, in any of its forms, with no `//` comment after it on
//!   its own line that says why. A tool's skip names no lint; its reason
//!   stands beside it.
//!
//! A reader of syntax does not weigh a condition, so the two halves do not
//! meet exactly, and each side of that is said here. **Refused twice:** an
//! attribute under a `cfg_attr` whose condition the build meets, by this
//! lint and by Clippy. **Refused by neither:** an outer `allow`, or an
//! `expect` with no reason, on an item that a `cfg` keeps out of every
//! build that Clippy makes, in the file itself or on the `mod` line that
//! declares the file. It silences nothing in a build that `verify` makes,
//! and Clippy refuses it once a build that it makes holds the item.
//!
//! **In Python** the member's form is a directive that names its code, on
//! the line it applies to, under a comment that says why
//! ([`crate::syntax::python::SILENCED`]). The directives are those of the
//! member's tools: Ruff's (`noqa`; `ruff:` or `flake8:` with `noqa` or
//! `disable`; `isort:` with `skip`, `skip_file` or `off`), its formatter's
//! (`fmt: off`, `fmt: skip`, `yapf: disable`) and pyright's (`type:
//! ignore`; `pyright:` with `ignore`, `basic`, `standard` or a rule set to
//! a value), in a Python file or a stub. Ruff refuses a directive that
//! names no code (`PGH003`, `PGH004`) and one that silences nothing
//! (`RUF100`), and pyright one that silences nothing; this lint holds the
//! reason, which no tool of the member asks for. The reason is a comment
//! with words on the line directly above the directive. Directives that
//! stand on lines of their own, one under the other, share the comment
//! above the first; the file's licence line is no reason.
//!
//! **What a reader of syntax does not see,** and this lint therefore does
//! not hold: whether the words of a reason say anything; a suppression that
//! a macro writes; and a lint lowered in a manifest, in a tool's own
//! configuration or on a command line, which `LINTS-001` and review hold.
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

/// Returns a finding for each suppression of the file at `path` that this
/// lint refuses, from the matches of the file and its text as the tree
/// spells it.
#[must_use]
pub fn findings(path: &str, matches: &[Match], source: &str, language: Language) -> Vec<Finding> {
    matches
        .iter()
        .filter_map(|found| {
            let (message, fix) = match language {
                Language::Rust if found.is("silenced") => silenced(slice(source, found.start, found.end)),
                Language::Rust if found.is("unformatted") && !said_after(source, found.end) => (
                    "The attribute tells rustfmt to pass over what it stands on, and no comment on its line says why.",
                    "Say why in a `//` comment after the attribute, on its own line, or remove the attribute.",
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

/// What happened and what to do, for an attribute of Rust that silences a
/// lint in a form that Clippy does not refuse: `attribute` is its text.
fn silenced(attribute: &str) -> (&'static str, &'static str) {
    if attribute.starts_with("allow") {
        (
            "An inner `allow` silences its lints for a whole module or crate, and does not fail once nothing fires.",
            "Remove it, and put `#[expect(<lint>, reason = \"…\")]` on the item where the lint fires.",
        )
    } else {
        (
            "The `cfg_attr` gives an `allow`, or an `expect` that names no reason, which Clippy judges only in a build that meets the condition.",
            "Give `expect(<lint>, reason = \"…\")` in its place, under the same condition.",
        )
    }
}

/// Whether a `//` comment with words follows the attribute that ends at the
/// byte `end` of `source`, on the attribute's own line.
fn said_after(source: &str, end: u64) -> bool {
    usize::try_from(end)
        .ok()
        .and_then(|end| source.get(end..))
        .and_then(|rest| rest.lines().next())
        .map(|line| line.trim_start_matches(']').trim_start())
        .and_then(|after| after.strip_prefix("//"))
        .is_some_and(|words| !words.trim_matches(['/', '!', ' ', '\t']).is_empty())
}

/// What opens the comment that states a file's licence, which is no reason.
const LICENCE: &str = "SPDX-License-Identifier";

/// Whether a comment with words stands above the directive at the line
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
        if matches
            .iter()
            .any(|found| found.is("silenced") && found.line == at)
        {
            above = at.checked_sub(1).filter(|above| *above > 0);
            continue;
        }
        let words = words.trim();
        return !words.is_empty() && !words.starts_with(LICENCE);
    }
    false
}
