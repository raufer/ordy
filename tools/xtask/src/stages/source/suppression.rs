// SPDX-License-Identifier: MIT OR Apache-2.0
//! A suppression names its lint and its reason, in place, in one form
//! (`LINTS-002`): what silences a lint or a tool in another form, or gives
//! no reason where it stands, is a finding at its line.
//!
//! **In Rust** the one form is `#[expect(<lint>, reason = "…")]`, on the
//! item where the lint fires. Clippy holds part of that, and this lint the
//! rest, so that each form is refused by one of the two:
//!
//! - Clippy's, denied by the workspace: an `allow` that the build applies
//!   outside an inner attribute (`allow_attributes`), and an `allow` or an
//!   `expect` that the build applies and that names no reason
//!   (`allow_attributes_without_reason`). Clippy judges an attribute after
//!   the build has weighed every condition, so one under a `cfg_attr` whose
//!   condition the build does not meet is never put to it.
//! - This lint's ([`crate::syntax::rust::SILENCED`]): an inner `allow`,
//!   with or without a reason, which Clippy takes for no `allow` once it
//!   names one; and under a `cfg_attr`, inner or outer and to any depth, an
//!   `allow`, or an `expect` that names no reason, whatever the condition.
//!   One overlap is left, since a reader of syntax does not weigh a
//!   condition: an attribute under a `cfg_attr` whose condition the build
//!   meets is refused here and by Clippy.
//! - This lint's too ([`crate::syntax::rust::UNFORMATTED`]): `rustfmt::skip`, in
//!   any of its forms, with no `//` comment after it on its own line that
//!   says why. A tool's skip names no lint; its reason stands beside it.
//!
//! **In Python** the member's form is a directive that names its code, on
//! the line it applies to, with a comment on the line directly above that
//! says why ([`crate::syntax::python::SILENCED`]): `# noqa: CODE` for Ruff,
//! `# pyright: ignore[rule]` for pyright, and `# fmt: off` or `# fmt: skip`
//! for the formatter, which has no code to name. Ruff refuses a directive
//! that names no code (`PGH003`, `PGH004`) and one that silences nothing
//! (`RUF100`), and pyright one that silences nothing; this lint holds the
//! reason, which no tool of the member asks for.
//!
//! **What a reader of syntax does not see,** and this lint therefore does
//! not hold: whether the words of a reason say anything; a suppression that
//! a macro writes; a lint lowered in a manifest or on a command line, which
//! `LINTS-001` and review hold; and the member's stub files, which the stage
//! does not read. A dismissal of the semantic tier is that tier's own.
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
                Language::Python if found.is("silenced") && !said_above(source, found.line) => (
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

/// Whether the line above the line `line` of `source`, counted from one,
/// is a comment with words.
fn said_above(source: &str, line: u32) -> bool {
    usize::try_from(line)
        .ok()
        .and_then(|line| line.checked_sub(2))
        .and_then(|above| source.lines().nth(above))
        .and_then(|above| above.trim_start().strip_prefix('#'))
        .is_some_and(|words| !words.trim().is_empty())
}
