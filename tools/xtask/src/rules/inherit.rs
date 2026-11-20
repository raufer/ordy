// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every crate inherits the workspace's lints (`LINTS-001`).
//!
//! A manifest with no `lints` at all is cargo's own warning,
//! `cargo::missing_lints_inheritance`, which `verify` denies. A manifest with
//! `lints` of its own that do not say `workspace = true` escapes that warning
//! and every lint of the workspace with it; the stage `inheritance` holds it,
//! over the manifest of each crate that the change affects.
//!
//! A manifest that cannot be read, or that is not TOML, gives nothing here:
//! cargo read it to describe the crate before any stage ran, and refuses it
//! itself.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::map::table::line_of;
use crate::rules::listing;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::rust_decision;
use crate::system::System;

/// The id of a crate whose own `lints` do not inherit the workspace's.
pub const LINT: &str = "LINTS-001";

/// The stage that holds every crate to the workspace's lints.
#[derive(Clone, Copy, Debug)]
pub struct Inheritance;

impl Stage for Inheritance {
    fn name(&self) -> &'static str {
        "inheritance"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        rust_decision(context)
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let findings = listing::crates(context)
            .iter()
            .map(|folder| listing::manifest(folder))
            .filter_map(|manifest| {
                let text = system.read(&context.root.join(&manifest)).ok()?;
                let line = escapes(&text)?;
                Some(Finding::new(
                    LINT,
                    &manifest,
                    line,
                    "The crate's `[lints]` do not inherit the workspace's, so no lint of the workspace reaches its code.",
                    "Make the crate's `[lints]` table hold `workspace = true` and nothing else.",
                ))
            })
            .collect();
        Outcome::found(findings)
    }
}

/// Returns the line of a manifest's own lints when they do not inherit the
/// workspace's: the line where `lints` is first named, as a table, as a
/// table of one tool or as a key. `None` when the manifest inherits them, or
/// names no lints, which cargo's own warning covers.
#[must_use]
pub fn escapes(manifest: &str) -> Option<u32> {
    let document = DeTable::parse(manifest).ok()?;
    let (key, lints) = document.get_ref().get_key_value("lints")?;
    let inherits = if let DeValue::Table(table) = lints.get_ref() {
        matches!(
            table.get("workspace").map(Spanned::get_ref),
            Some(DeValue::Boolean(true))
        )
    } else {
        false
    };
    (!inherits).then(|| line_of(manifest, key.span().start))
}

#[cfg(test)]
mod tests {
    use super::escapes;

    /// A manifest that inherits the workspace's lints passes, in each of the
    /// three ways TOML spells it.
    ///
    /// Scenario: a manifest with `[lints]` and `workspace = true` under it;
    /// one with the dotted key `lints.workspace = true`; one with the inline
    /// table `lints = { workspace = true }`.
    ///
    /// Expected behavior:
    /// - none escapes.
    #[test]
    fn a_manifest_that_inherits_the_workspace_s_lints_passes() {
        assert_eq!(
            escapes("[package]\nname = \"a\"\n\n[lints]\nworkspace = true\n"),
            None
        );
        assert_eq!(escapes("lints.workspace = true\n[package]\n"), None);
        assert_eq!(escapes("lints = { workspace = true }\n"), None);
    }

    /// A manifest with no lints, and one that is not TOML, are left to cargo.
    ///
    /// Scenario: a manifest that names no `lints`; a manifest whose
    /// dependencies say `workspace = true` and that names no `lints`; a text
    /// that is not TOML.
    ///
    /// Expected behavior:
    /// - none escapes here: cargo's own warning covers the first two, and
    ///   cargo refuses the third.
    #[test]
    fn a_manifest_with_no_lints_or_that_is_not_toml_is_left_to_cargo() {
        assert_eq!(escapes("[package]\nname = \"a\"\n"), None);
        assert_eq!(
            escapes("[package]\nname = \"a\"\n\n[dependencies]\nworkspace = true\n"),
            None
        );
        assert_eq!(escapes("[lints\nworkspace = true\n"), None);
    }

    /// Lints of a crate's own that do not inherit escape, at the line where
    /// `lints` is first named.
    ///
    /// Scenario: five manifests: an empty `[lints]` on line 4; a
    /// `[lints.clippy]` of its own on line 2; a `[lints]` on line 1 whose
    /// `workspace = true` is a comment, with the same key under
    /// `[dependencies]`; `workspace = false` under `[lints]` on line 1; and
    /// `workspace = "true"`, a string, in an inline table on line 2, before
    /// any table.
    ///
    /// Expected behavior:
    /// - each escapes, at lines 4, 2, 1, 1 and 2.
    #[test]
    fn lints_of_a_crate_s_own_escape_at_the_line_that_first_names_them() {
        assert_eq!(escapes("[package]\nname = \"a\"\n\n[lints]\n"), Some(4));
        assert_eq!(
            escapes("[package]\n[lints.clippy]\npedantic = \"warn\"\n"),
            Some(2)
        );
        assert_eq!(
            escapes("[lints]\n# workspace = true\n[dependencies]\nworkspace = true\n"),
            Some(1)
        );
        assert_eq!(escapes("[lints]\nworkspace = false\n"), Some(1));
        assert_eq!(
            escapes("# A crate.\nlints = { workspace = \"true\" }\n[package]\n"),
            Some(2)
        );
    }
}
