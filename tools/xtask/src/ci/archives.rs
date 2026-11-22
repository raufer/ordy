// SPDX-License-Identifier: MIT OR Apache-2.0
//! The archives that CI and the release fetch the pinned tools from, beside
//! the pins.
//!
//! The rows are those of `[package.metadata.archives]` and of
//! `[package.metadata.release-archives]` in this crate's manifest, and where
//! a row stands says who fetches it.
//!
//! The workflow `ci.yml` installs every row of the first table in one loop
//! that names no tool, so a tool that CI must install is a row there and no
//! edit of the workflow. A row of the second is fetched by `release.yml`
//! alone, by its name, and no stage of `verify` runs its tool. The two forms
//! differ: a tool of the release runs on several systems, so its row holds
//! one archive for each target triple that a runner of the release fetches
//! it on, beside its `version` and its `programs`; a row of CI holds the one
//! archive of GitHub's Linux x86-64 runner. [`judge`] holds both tables to
//! the pins:
//!
//! - every tool that CI installs from an archive ([`Source::Archive`]) has
//!   its row in the first table, every tool of the release
//!   ([`Source::Release`]) its row in the second, and no other tool has one;
//!   no tool has a row in both;
//! - a row's `version` is the tool's pin, and each `address` holds that
//!   version;
//! - an `address` opens with `https://` and ends with its `kind`, which is
//!   one that the row's workflow unpacks: `tar.gz` or `zip` for CI, and
//!   `tar.xz` too for the release;
//! - a `sha256` is 64 hexadecimal digits in small letters, as `sha256sum`
//!   prints them;
//! - `programs` names at least one program, each a file's name;
//! - a row of the release holds one archive at least, each under a triple
//!   of [`TRIPLES`].
//!
//! A finding is of `PIN-001`, at the row's line in the manifest.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::doctor::{LINT, Pinned, Source};
use crate::finding::Finding;
use crate::stages::quoted;

use self::release::release_faults;

mod release;

/// The table of the manifest that holds the rows of CI.
pub const TABLE: &str = "[package.metadata.archives]";

/// The table of the manifest that holds the rows of the release.
pub const RELEASE_TABLE: &str = "[package.metadata.release-archives]";

/// The kinds of archive that `ci.yml` unpacks.
pub const KINDS: [&str; 2] = ["tar.gz", "zip"];

/// The kinds of archive that `release.yml` unpacks.
pub const RELEASE_KINDS: [&str; 3] = ["tar.gz", "tar.xz", "zip"];

/// The tools that `release.yml` alone fetches, by the names that their pins
/// spell. `doctor` holds their pins and rows, and looks for none of them on
/// the machine.
pub const RELEASED: [&str; 3] = ["cargo-about", "dist", "zig"];

/// The target triples of the runners that `release.yml` fetches a tool on:
/// a row of the release holds an archive under each triple that its tool
/// runs on, and under no other.
pub const TRIPLES: [&str; 5] = [
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-unknown-linux-gnu",
    "x86_64-unknown-linux-gnu",
];

/// The keys of a row of CI.
const KEYS: [&str; 5] = ["version", "address", "sha256", "kind", "programs"];

/// The keys of a row of the release, beside its archives.
const RELEASE_KEYS: [&str; 2] = ["version", "programs"];

/// The keys of one archive of a row of the release.
const ARCHIVE_KEYS: [&str; 3] = ["address", "sha256", "kind"];

/// What to do about a row that is not as its release is.
const MEND: &str = "Set the row's `version`, `address` and `sha256` to those of the release that the pin names, with the checksum that the release's own digest gives.";

/// Returns every tool that `doctor` holds to a pin, by the name its pin
/// spells, with how CI or the release comes by it.
#[must_use]
pub fn pinned() -> Vec<(&'static str, Source)> {
    Pinned::ALL
        .iter()
        .map(|tool| (tool.name(), tool.source()))
        .chain(RELEASED.iter().map(|tool| (*tool, Source::Release)))
        .collect()
}

/// Holds what one table of rows is: where it stands, and whose tools it
/// holds.
struct Rows<'t> {
    header: &'static str,
    key: &'static str,
    source: Source,
    held: Option<&'t DeTable<'t>>,
}

/// One fault, at the byte of the manifest where its line is: what happened,
/// and what to do.
type Fault = (usize, (String, String));

/// Returns a finding for each way the rows of [`TABLE`] and of
/// [`RELEASE_TABLE`] in `manifest`, the text of the manifest at `path`, are
/// not what the pins beside them ask for of `tools`, each a pinned tool's
/// name and how CI or the release comes by it.
#[must_use]
pub fn judge(path: &str, manifest: &str, tools: &[(&str, Source)]) -> Vec<Finding> {
    let at = |start: usize, message: &str, fix: &str| {
        let line = 1 + manifest
            .bytes()
            .take(start)
            .filter(|byte| *byte == b'\n')
            .count();
        Finding::new(
            LINT,
            path,
            u32::try_from(line).unwrap_or(u32::MAX),
            message,
            fix,
        )
    };
    let Ok(document) = DeTable::parse(manifest) else {
        return vec![at(
            0,
            "The manifest is not TOML, so the archives that CI installs cannot be read.",
            "Correct the manifest until `cargo metadata` reads it.",
        )];
    };
    let metadata =
        table(document.get_ref(), "package").and_then(|package| table(package, "metadata"));
    let pins = metadata.and_then(|metadata| table(metadata, "pins"));
    let tables = [
        Rows {
            header: TABLE,
            key: "archives",
            source: Source::Archive,
            held: metadata.and_then(|metadata| table(metadata, "archives")),
        },
        Rows {
            header: RELEASE_TABLE,
            key: "release-archives",
            source: Source::Release,
            held: metadata.and_then(|metadata| table(metadata, "release-archives")),
        },
    ];
    let pins_at = manifest.find("[package.metadata.pins]").unwrap_or_default();
    let mut found: Vec<Finding> = tools
        .iter()
        .flat_map(|(name, source)| tool_faults(name, *source, pins, pins_at, &tables))
        .chain(unknown(tools, &tables))
        .map(|(start, (message, fix))| at(start, &message, &fix))
        .collect();
    found.sort();
    found
}

/// Returns the faults of the rows of the tool `name`, whose source is
/// `source`, in both `tables`, given `pins`, whose table opens at `pins_at`.
fn tool_faults(
    name: &str,
    source: Source,
    pins: Option<&DeTable<'_>>,
    pins_at: usize,
    tables: &[Rows<'_>; 2],
) -> Vec<Fault> {
    let pin = pins.and_then(|pins| text(pins, name));
    let pinned_at = pins
        .and_then(|pins| pins.get_key_value(name))
        .map_or(0, |(key, _)| key.span().start);
    let mut faults = Vec::new();
    if source == Source::Release && pin.is_none() {
        faults.push((
            pins_at,
            (
                format!("The tool `{name}`, which the release fetches, has no pin."),
                format!("Add `{name} = \"<version>\"` under `[package.metadata.pins]`, at the version of its row."),
            ),
        ));
    }
    for rows in tables {
        let row = rows.held.and_then(|held| held.get_key_value(name));
        match (rows.source == source, row) {
            (true, Some((key, row))) => {
                let wrong = if rows.source == Source::Release {
                    release_faults(name, pin, row.get_ref())
                } else {
                    self::faults(name, pin, row.get_ref())
                };
                faults.extend(wrong.into_iter().map(|fault| (key.span().start, fault)));
            }
            (true, None) => faults.push((pinned_at, missing(name, rows))),
            (false, Some((key, _))) => faults.push((key.span().start, stray(name, rows))),
            (false, None) => {}
        }
    }
    let [ci, release] = tables;
    if let (Some(ci), Some(release)) = (
        ci.held.and_then(|held| held.get_key_value(name)),
        release.held.and_then(|held| held.get_key_value(name)),
    ) {
        faults.push((
            ci.0.span().start.min(release.0.span().start),
            (
                format!("`{name}` has a row in `{TABLE}` and one in `{RELEASE_TABLE}`, so two workflows would fetch it."),
                "Keep the one row that the tool's source names: in the second table for a tool that the release alone fetches, and in the first for one that CI installs.".to_owned(),
            ),
        ));
    }
    faults
}

/// Returns a fault for each row of `tables` whose tool is none of `tools`.
fn unknown(tools: &[(&str, Source)], tables: &[Rows<'_>; 2]) -> Vec<Fault> {
    let mut faults = Vec::new();
    for rows in tables {
        for key in rows.held.into_iter().flat_map(DeTable::keys) {
            let name = key.get_ref().as_ref();
            if tools.iter().all(|(tool, _)| *tool != name) {
                faults.push((
                    key.span().start,
                    (
                        format!(
                            "`{}` holds a row for `{name}`, which is no tool that `doctor` holds to a pin.",
                            rows.header
                        ),
                        "Remove the row, or add the tool to `Pinned` in `tools/xtask/src/doctor.rs` with its pin.".to_owned(),
                    ),
                ));
            }
        }
    }
    faults
}

/// What is said of a tool whose source is `rows`'s, and that has no row
/// there.
fn missing(name: &str, rows: &Rows<'_>) -> (String, String) {
    let (keys, who) = if rows.source == Source::Release {
        (
            format!(
                "{} and an archive for each triple that it runs on",
                quoted(&RELEASE_KEYS)
            ),
            "The release fetches",
        )
    } else {
        (quoted(&KEYS), "CI installs")
    };
    (
        format!(
            "{who} `{name}` from its release's archive, and `{}` holds no row for it.",
            rows.header
        ),
        format!(
            "Add `[package.metadata.{}.{name}]` with {keys}, from the release that the pin names.",
            rows.key
        ),
    )
}

/// What is said of a row in `rows` for a tool whose source is another.
fn stray(name: &str, rows: &Rows<'_>) -> (String, String) {
    if rows.source == Source::Release {
        (
            format!("`{RELEASE_TABLE}` holds a row for `{name}`, which the release does not fetch alone."),
            "Remove the row, or name the tool in `RELEASED` of `tools/xtask/src/ci/archives.rs` and in no `Pinned::source`.".to_owned(),
        )
    } else {
        (
            format!("`{TABLE}` holds a row for `{name}`, which CI does not install from an archive."),
            "Remove the row, or say in `Pinned::source` of `tools/xtask/src/doctor.rs` that CI installs the tool from an archive.".to_owned(),
        )
    }
}

/// Returns what is wrong with the row of `name`, whose pin is `pin`: each
/// fault as what happened and what to do.
fn faults(name: &str, pin: Option<&str>, row: &DeValue<'_>) -> Vec<(String, String)> {
    let DeValue::Table(row) = row else {
        return vec![(
            format!("The row of `{name}` is not a table."),
            format!(
                "Write it as `[package.metadata.archives.{name}]`, with {}.",
                quoted(&KEYS)
            ),
        )];
    };
    let mut faults = Vec::new();
    for key in row.keys().map(|key| key.get_ref().as_ref()) {
        if !KEYS.contains(&key) {
            faults.push((
                format!("The row of `{name}` has a key `{key}`, which the workflow does not read."),
                format!("Remove it, or spell it as one of {}.", quoted(&KEYS)),
            ));
        }
    }
    let mut value = |key: &str| {
        let value = text(row, key);
        if value.is_none() {
            faults.push((
                format!("The row of `{name}` states no `{key}` as a string."),
                format!("Add `{key} = \"…\"` to the row."),
            ));
        }
        value.unwrap_or_default()
    };
    let (version, address) = (value("version"), value("address"));
    let (sha256, kind) = (value("sha256"), value("kind"));
    if let Some(pin) = pin.filter(|pin| !version.is_empty() && *pin != version) {
        faults.push((
            format!("The row of `{name}` is of version {version}, and the pin is {pin}."),
            MEND.to_owned(),
        ));
    }
    faults.extend(released(name, version, address, kind, &KINDS));
    faults.extend(digested(name, sha256));
    if programs(row).is_none_or(|programs| programs.is_empty()) {
        faults.push((
            format!("The row of `{name}` does not state `programs` as a list of one or more files' names."),
            "Set `programs` to the name of each program to take out of the archive, such as `programs = [\"uv\", \"uvx\"]`.".to_owned(),
        ));
    }
    faults
}

/// Returns what is wrong with where the row of `name` says its archive is:
/// its `address`, against its `version` and its `kind`. A value that the row
/// does not state is empty, and is not judged again here.
fn released(
    name: &str,
    version: &str,
    address: &str,
    kind: &str,
    kinds: &[&str],
) -> Vec<(String, String)> {
    let mut faults = Vec::new();
    if !address.is_empty() && !version.is_empty() && !address.contains(version) {
        faults.push((
            format!("The address of `{name}` does not hold the row's version, {version}, so it may name another release."),
            MEND.to_owned(),
        ));
    }
    if !address.is_empty() && !address.starts_with("https://") {
        faults.push((
            format!("The address of `{name}` does not open with `https://`."),
            "Give the address of the archive in the tool's release, over HTTPS.".to_owned(),
        ));
    }
    if !kind.is_empty() && !kinds.contains(&kind) {
        faults.push((
            format!("The `kind` of `{name}` is `{kind}`, which the workflow does not unpack."),
            format!("Set `kind` to one of {}.", quoted(kinds)),
        ));
    } else if !kind.is_empty() && !address.is_empty() && !address.ends_with(&format!(".{kind}")) {
        faults.push((
            format!("The address of `{name}` does not end with `.{kind}`, the row's `kind`."),
            "Set `kind` to what the archive is, or give the address of an archive of that kind."
                .to_owned(),
        ));
    }
    faults
}

/// Returns what is wrong with a `sha256` of `name`, which is empty where the
/// row states none.
fn digested(name: &str, sha256: &str) -> Option<(String, String)> {
    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    let digest = sha256.len() == 64 && sha256.chars().all(hex);
    (!sha256.is_empty() && !digest).then(|| {
        (
            format!("The `sha256` of `{name}` is not 64 hexadecimal digits in small letters."),
            "Give the archive's SHA-256 as `sha256sum` prints it, with no prefix.".to_owned(),
        )
    })
}

/// The programs that a row names, or `None` when `programs` is not a list of
/// names that each read as one file's name.
fn programs<'t>(row: &'t DeTable<'_>) -> Option<Vec<&'t str>> {
    let DeValue::Array(list) = row.get("programs")?.get_ref() else {
        return None;
    };
    list.iter()
        .map(|item| match item.get_ref() {
            DeValue::String(name)
                if !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || ['-', '_', '.'].contains(&c)) =>
            {
                Some(name.as_ref())
            }
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => None,
        })
        .collect()
}

/// The table at `key` of `table`, if it is one.
fn table<'t>(table: &'t DeTable<'t>, key: &str) -> Option<&'t DeTable<'t>> {
    match table.get(key).map(Spanned::get_ref) {
        Some(DeValue::Table(inner)) => Some(inner),
        Some(_) | None => None,
    }
}

/// The string at `key` of `table`, if it is one.
fn text<'t>(table: &'t DeTable<'_>, key: &str) -> Option<&'t str> {
    match table.get(key).map(Spanned::get_ref) {
        Some(DeValue::String(value)) => Some(value.as_ref()),
        Some(_) | None => None,
    }
}

#[cfg(test)]
mod tests;
