// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each job of the release's workflow fetches, held to the release's
//! table: every tool that a job names in `TOOLS` has an archive for the
//! job's `TRIPLE`, and every archive of the table is one that a job fetches.

use std::collections::BTreeSet;

use serde_json::Value;
use toml::de::{DeTable, DeValue};

use super::whole::{FILE, WORKFLOW};
use crate::ci::text::read;

/// The tool's manifest, as committed, which holds the release's table.
const MANIFEST: &str = include_str!("../../../../Cargo.toml");

/// The keys of a row of the release that are no archive.
const ROW_KEYS: [&str; 2] = ["version", "programs"];

/// Returns each tool and triple that a job of the release's workflow, whose
/// text is `text`, fetches, by its `env`: each name of `TOOLS`, for its
/// `TRIPLE`, once its text is read; or the sentence that refuses its text.
pub(crate) fn fetched(text: &str) -> Result<BTreeSet<(String, String)>, String> {
    let document = read(FILE, text)?;
    let jobs = document.get("jobs").and_then(Value::as_object);
    let mut fetched = BTreeSet::new();
    for job in jobs.into_iter().flat_map(|jobs| jobs.values()) {
        let text = |key: &str| job.pointer(&format!("/env/{key}")).and_then(Value::as_str);
        if let (Some(tools), Some(triple)) = (text("TOOLS"), text("TRIPLE")) {
            for tool in tools.split_whitespace() {
                fetched.insert((tool.to_owned(), triple.to_owned()));
            }
        }
    }
    Ok(fetched)
}

/// Returns each tool and triple that the release's table of `manifest`
/// holds an archive for.
fn archived(manifest: &str) -> BTreeSet<(String, String)> {
    let mut archived = BTreeSet::new();
    let Ok(document) = DeTable::parse(manifest) else {
        return archived;
    };
    let mut rows = document.get_ref();
    for key in ["package", "metadata", "release-archives"] {
        let Some(DeValue::Table(inner)) = rows.get(key).map(toml::Spanned::get_ref) else {
            return archived;
        };
        rows = inner;
    }
    for (tool, row) in rows {
        let DeValue::Table(row) = row.get_ref() else {
            continue;
        };
        for triple in row.keys().map(|key| key.get_ref().as_ref()) {
            if !ROW_KEYS.contains(&triple) {
                archived.insert((tool.get_ref().to_string(), triple.to_owned()));
            }
        }
    }
    archived
}

/// Each tool that a job of the release fetches has an archive for that
/// job's triple, and each archive of the release's table is one that a job
/// fetches.
///
/// Scenario: the committed workflow is parsed, and each job's `TOOLS` and
/// `TRIPLE` read; the release's table of this crate's manifest is read by a
/// parser of TOML, each row's tables of a triple among them.
///
/// Expected behavior:
/// - the jobs fetch cargo-about, dist and zig on Linux x86-64, and dist on
///   Linux arm64, on macOS for both architectures and on Windows x64;
/// - the table holds an archive for exactly those, no tool or triple more
///   and none less.
#[test]
fn each_tool_that_a_job_fetches_has_an_archive_for_its_triple_and_no_archive_more() {
    let fetched = fetched(WORKFLOW);
    let archived = archived(MANIFEST);
    let expected: BTreeSet<(String, String)> = [
        ("cargo-about", "x86_64-unknown-linux-gnu"),
        ("dist", "aarch64-apple-darwin"),
        ("dist", "aarch64-unknown-linux-gnu"),
        ("dist", "x86_64-apple-darwin"),
        ("dist", "x86_64-pc-windows-msvc"),
        ("dist", "x86_64-unknown-linux-gnu"),
        ("zig", "x86_64-unknown-linux-gnu"),
    ]
    .iter()
    .map(|(tool, triple)| ((*tool).to_owned(), (*triple).to_owned()))
    .collect();

    assert_eq!(fetched, Ok(expected));
    assert_eq!(Ok(archived), fetched);
}
