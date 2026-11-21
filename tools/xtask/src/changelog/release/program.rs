// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's version: where a manifest states it, and that manifest's
//! text with the version raised.
//!
//! The program is the crate named `importa`. Its version is the `version`
//! of its own manifest's `[package]`; where that says `workspace = true`,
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
pub const PROGRAM: &str = "importa";

/// The id of a finding that refuses to prepare a release.
pub const LINT: &str = "release";

/// The manifest at the root, which states the version that a member takes
/// from the workspace.
const ROOT: &str = "Cargo.toml";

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
fn value_at<'t, 'i>(table: &'t DeTable<'i>, keys: &[&str]) -> Option<&'t Spanned<DeValue<'i>>> {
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

/// Returns the finding for a manifest in which the program's version is not
/// to be read.
fn unread(path: &str, line: u32, what: &str) -> Finding {
    Finding::new(
        LINT,
        path,
        line,
        what,
        &format!(
            "State the program's version as `version = \"MAJOR.MINOR.PATCH\"`, three numbers with no pre-release, under `[package]` of the manifest of `{PROGRAM}`, or under `[workspace.package]` of the root's when that manifest says `version.workspace = true`."
        ),
    )
}

/// Reads the version at `keys` of the manifest at `path`, whose text is
/// `text`: a text that is three numbers.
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
                &format!("`{spelled}` of `{path}` is not a version of three numbers."),
            )
        })
}

/// Returns where the program's version is stated.
///
/// # Errors
///
/// Returns one `[release]` finding when the workspace holds no crate named
/// for the program, or when no manifest states its version as three
/// numbers.
pub fn stated(context: &Context, system: &dyn System) -> Result<Stated, Finding> {
    let Some(package) = context
        .packages
        .iter()
        .find(|package| package.name == PROGRAM)
    else {
        return Err(unread(
            ROOT,
            1,
            &format!("The workspace holds no crate named `{PROGRAM}`."),
        ));
    };
    let path = package.manifest.as_str();
    let Ok(text) = system.read(&context.root.join(path)) else {
        return Err(unread(
            path,
            1,
            &format!("`{path}` is missing, or is not UTF-8 text."),
        ));
    };
    let inherits = DeTable::parse(&text).is_ok_and(|document| {
        value_at(document.get_ref(), &["package", "version", "workspace"])
            .is_some_and(|value| matches!(value.get_ref(), DeValue::Boolean(true)))
    });
    if !inherits {
        return read(path, &text, &["package", "version"]);
    }
    let Ok(root) = system.read(&context.root.join(ROOT)) else {
        return Err(unread(
            ROOT,
            1,
            &format!("`{ROOT}` is missing, or is not UTF-8 text."),
        ));
    };
    read(ROOT, &root, &["workspace", "package", "version"])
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
