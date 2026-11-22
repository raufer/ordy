// SPDX-License-Identifier: MIT OR Apache-2.0
//! The judgment of a row of the release: its `version` and its `programs`,
//! and one archive under each target triple that its tool runs on.

use toml::de::{DeTable, DeValue};

use super::{
    ARCHIVE_KEYS, MEND, RELEASE_KEYS, RELEASE_KINDS, TRIPLES, digested, programs, released, text,
};
use crate::stages::quoted;

/// Returns what is wrong with the row of the release of `name`, whose pin
/// is `pin`: its `version` and `programs`, and each archive under a triple.
pub(super) fn release_faults(
    name: &str,
    pin: Option<&str>,
    row: &DeValue<'_>,
) -> Vec<(String, String)> {
    let keys = format!("{} and a table for each triple", quoted(&RELEASE_KEYS));
    let DeValue::Table(row) = row else {
        return vec![(
            format!("The row of `{name}` is not a table."),
            format!("Write it as `[package.metadata.release-archives.{name}]`, with {keys}."),
        )];
    };
    let mut faults = Vec::new();
    let version = text(row, "version").unwrap_or_default();
    if version.is_empty() {
        faults.push((
            format!("The row of `{name}` states no `version` as a string."),
            "Add `version = \"…\"` to the row.".to_owned(),
        ));
    }
    if let Some(pin) = pin.filter(|pin| !version.is_empty() && *pin != version) {
        faults.push((
            format!("The row of `{name}` is of version {version}, and the pin is {pin}."),
            MEND.to_owned(),
        ));
    }
    if programs(row).is_none_or(|programs| programs.is_empty()) {
        faults.push((
            format!("The row of `{name}` does not state `programs` as a list of one or more files' names."),
            "Set `programs` to the name of each program to take out of the archive, such as `programs = [\"dist\"]`.".to_owned(),
        ));
    }
    let mut archives = 0;
    for (key, value) in row {
        let triple = key.get_ref().as_ref();
        if RELEASE_KEYS.contains(&triple) {
            continue;
        }
        let DeValue::Table(archive) = value.get_ref() else {
            faults.push((
                format!("The row of `{name}` has a key `{triple}` that is neither {} nor an archive's table.", quoted(&RELEASE_KEYS)),
                format!("Remove it, or write it as `[package.metadata.release-archives.{name}.<triple>]` with {}.", quoted(&ARCHIVE_KEYS)),
            ));
            continue;
        };
        archives += 1;
        faults.extend(archive_faults(name, triple, version, archive));
    }
    if archives == 0 {
        faults.push((
            format!("The row of `{name}` holds no archive."),
            format!("Add `[package.metadata.release-archives.{name}.<triple>]` with {} for each triple of `TRIPLES` that its tool runs on.", quoted(&ARCHIVE_KEYS)),
        ));
    }
    faults
}

/// Returns what is wrong with the archive of `name` under `triple`, of the
/// row of the release at `version`.
fn archive_faults(
    name: &str,
    triple: &str,
    version: &str,
    archive: &DeTable<'_>,
) -> Vec<(String, String)> {
    let mut faults = Vec::new();
    let named = format!("{name}` for `{triple}");
    if !TRIPLES.contains(&triple) {
        faults.push((
            format!("The row of `{name}` holds an archive for `{triple}`, a triple that no runner of `release.yml` uses."),
            format!("Remove it, or name the triple in `TRIPLES` of `tools/xtask/src/ci/archives.rs` with the runner that uses it: {}.", quoted(&TRIPLES)),
        ));
    }
    for key in archive.keys().map(|key| key.get_ref().as_ref()) {
        if !ARCHIVE_KEYS.contains(&key) {
            faults.push((
                format!(
                    "The archive of `{named}` has a key `{key}`, which the workflow does not read."
                ),
                format!(
                    "Remove it, or spell it as one of {}.",
                    quoted(&ARCHIVE_KEYS)
                ),
            ));
        }
    }
    let mut value = |key: &str| {
        let value = text(archive, key);
        if value.is_none() {
            faults.push((
                format!("The archive of `{named}` states no `{key}` as a string."),
                format!("Add `{key} = \"…\"` to the archive."),
            ));
        }
        value.unwrap_or_default()
    };
    let (address, sha256, kind) = (value("address"), value("sha256"), value("kind"));
    faults.extend(released(&named, version, address, kind, &RELEASE_KINDS));
    faults.extend(digested(&named, sha256));
    faults
}
