// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's version: where a manifest states it, and that manifest's
//! text with the version raised.
//!
//! The program is the host named `ordy`, whose manifest is
//! [`MANIFEST`]. Its version is the `version` of that manifest's
//! `[package]`; where that says `workspace = true`,
//! it is `version` of `[workspace.package]` in the manifest at the root. A
//! release raises that one text and leaves every other byte of the file as
//! it was.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::changelog::release::version::Version;
use crate::context::Context;
use crate::finding::Finding;
use crate::map::table::line_of;
use crate::system::System;

/// The crate whose version a release carries.
pub const PROGRAM: &str = "ordy";

/// The program's distribution on Python's package index, which the Python
/// package requires at the program's version: it carries the program's own
/// name.
pub const DISTRIBUTION: &str = "ordy";

/// The id of a finding that refuses to prepare a release.
pub const OWN: &str = "release";

/// The manifest at the root, which states the version that a member takes
/// from the workspace.
pub const ROOT: &str = "Cargo.toml";

/// The program's manifest, from the root: the host named for the program,
/// in the folder that the map gives a host.
pub const MANIFEST: &str = "crates/hosts/ordy/Cargo.toml";

/// Holds where the program's version is stated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stated {
    /// The manifest that states it, from the root.
    pub path: String,
    /// That manifest's text.
    pub text: String,
    /// Where the value lies in the text: its first byte, and the byte after
    /// its last.
    pub at: (usize, usize),
    /// The version.
    pub version: Version,
}

/// Returns the value at `keys` of `table`, one key inside the other.
#[must_use]
pub fn value_at<'t, 'i>(table: &'t DeTable<'i>, keys: &[&str]) -> Option<&'t Spanned<DeValue<'i>>> {
    let (last, above) = keys.split_last()?;
    let mut table = table;
    for key in above {
        let (_, inner) = table.iter().find(|(name, _)| name.get_ref() == key)?;
        let DeValue::Table(inner) = inner.get_ref() else {
            return None;
        };
        table = inner;
    }
    table
        .iter()
        .find(|(name, _)| name.get_ref() == last)
        .map(|(_, value)| value)
}

/// Returns whether the manifest whose text is `text` takes its version from
/// the workspace: its `package.version.workspace` is `true`, and nothing
/// else.
#[must_use]
pub fn inherits(text: &str) -> bool {
    DeTable::parse(text).is_ok_and(|document| {
        value_at(document.get_ref(), &["package", "version", "workspace"])
            .is_some_and(|value| matches!(value.get_ref(), DeValue::Boolean(true)))
    })
}

/// Returns the finding for a manifest in which the program's version is not
/// to be read.
fn unread(path: &str, line: u32, what: &str) -> Finding {
    Finding::new(
        OWN,
        path,
        line,
        what,
        &format!(
            "State the program's version as `version = \"MAJOR.MINOR.PATCH\"`, three numbers, or as `\"MAJOR.MINOR.PATCH-alpha.N\"` for an alpha, under `[package]` of the manifest of `{PROGRAM}`, or under `[workspace.package]` of the root's when that manifest says `version.workspace = true`."
        ),
    )
}

/// Reads the version at `keys` of the manifest at `path`, whose text is
/// `text`: a text that is three numbers, or an alpha of them.
fn read(path: &str, text: &str, keys: &[&str]) -> Result<Stated, Finding> {
    let spelled = keys.join(".");
    let Ok(document) = DeTable::parse(text) else {
        return Err(unread(
            path,
            1,
            &format!("`{path}` is not TOML that can be read."),
        ));
    };
    let Some(value) = value_at(document.get_ref(), keys) else {
        return Err(unread(path, 1, &format!("`{path}` states no `{spelled}`.")));
    };
    let span = value.span();
    let version = if let DeValue::String(stated) = value.get_ref() {
        Version::read(stated)
    } else {
        None
    };
    version
        .map(|version| Stated {
            path: path.to_owned(),
            text: text.to_owned(),
            at: (span.start, span.end),
            version,
        })
        .ok_or_else(|| {
            unread(
                path,
                line_of(text, span.start),
                &format!("`{spelled}` of `{path}` is not a version of three numbers, nor an alpha of one."),
            )
        })
}

/// Returns where the program's version is stated, for a program whose
/// manifest is at `path`; `read` gives a file's text by its path from the
/// root, and none for a file that does not read.
///
/// # Errors
///
/// Returns one `[release]` finding when no manifest states the version as
/// three numbers, or an alpha of them.
pub fn located(path: &str, read: &dyn Fn(&str) -> Option<String>) -> Result<Stated, Finding> {
    let missing = |path: &str| {
        unread(
            path,
            1,
            &format!("`{path}` is missing, or is not UTF-8 text."),
        )
    };
    let text = read(path).ok_or_else(|| missing(path))?;
    if !inherits(&text) {
        return self::read(path, &text, &["package", "version"]);
    }
    let root = read(ROOT).ok_or_else(|| missing(ROOT))?;
    self::read(ROOT, &root, &["workspace", "package", "version"])
}

/// Returns where the program's version is stated in the tree of `context`.
///
/// # Errors
///
/// Returns one `[release]` finding when no manifest states its version as
/// three numbers, or an alpha of them.
pub fn stated(context: &Context, system: &dyn System) -> Result<Stated, Finding> {
    located(MANIFEST, &|path| system.read(&context.root.join(path)).ok())
}

/// Returns the text of the manifest that states the program's version, with
/// the version raised to `to` and every other byte as it was.
#[must_use]
pub fn raised(stated: &Stated, to: Version) -> String {
    let (start, end) = stated.at;
    let before = stated.text.get(..start).unwrap_or_default();
    let value = stated.text.get(start..end).unwrap_or_default();
    let after = stated.text.get(end..).unwrap_or_default();
    format!(
        "{before}{}{after}",
        value.replacen(&stated.version.to_string(), &to.to_string(), 1)
    )
}

#[cfg(test)]
mod tests;
