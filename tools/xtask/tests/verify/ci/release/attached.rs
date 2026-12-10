// SPDX-License-Identifier: MIT OR Apache-2.0
//! The release entry that the job `publish` attaches as JSON. Its script
//! reads the committed `releases/<version>.toml` with Python's own reader
//! of TOML, so that no program that the run built runs in that job, and
//! writes the one line that `cargo xtask release` prints of the same entry:
//! this file holds the script to the command's form, key for key.

use xtask::changelog::release::entry::{self, Change, Entry, FORMAT};
use xtask::changelog::release::version::Version;

use super::scripts::publish::GATHER_WHAT_IS_PUBLISHED_AND_REFUSE_A_VERSION_THAT_IS_NO_ALPHA_OR_WHOSE_TAG_STANDS as GATHER;

/// Returns each key of the JSON line `line`, in the order that it states
/// them: each text in quotes that a `:` follows. The line holds no text
/// that ends with `":`.
fn keys(line: &str) -> Vec<String> {
    line.match_indices("\":")
        .filter_map(|(end, _)| {
            let before = line.get(..end)?;
            let start = before.rfind('"')?;
            before.get(start + 1..).map(str::to_owned)
        })
        .collect()
}

/// The line that the publishing job attaches is built as the command builds
/// it: the form's version, then the release's version, its day and its
/// changes, each change with its name and its four keys in the command's
/// order, as compact JSON that keeps every character but the two that end
/// a line for some readers.
///
/// Scenario: an entry of `0.1.0-alpha.1`, of 10 December 2026, with one
/// change, is given as the command gives it; the keys of that line are read
/// in their order, and the script that gathers what is published is read.
///
/// Expected behavior:
/// - the command's line states the form's version, the version, the day and
///   the changes, and each change its name, kind, breaks, surfaces and text;
/// - the script builds the object of those four keys in that order, the
///   form's version being the command's, `FORMAT`;
/// - it takes each change's five keys in that order;
/// - it writes compact JSON with every character kept, and escapes U+2028
///   and U+2029 as the command does.
#[test]
fn the_entry_that_the_release_attaches_is_the_line_that_the_command_prints() {
    let given = Entry {
        version: Version {
            major: 0,
            minor: 1,
            patch: 0,
            alpha: Some(1),
        },
        day: "2026-12-10".to_owned(),
        changes: vec![Change {
            name: "check-command".to_owned(),
            kind: "added".to_owned(),
            breaks: false,
            surfaces: vec!["ordy check".to_owned()],
            text: "`ordy check` checks a change.".to_owned(),
        }],
    };
    let keys = keys(&entry::json(&given));
    let (top, change) = keys.split_at(4);

    assert_eq!(top, ["format_version", "version", "day", "changes"]);
    assert_eq!(change, ["name", "kind", "breaks", "surfaces", "text"]);
    assert!(GATHER.contains(&format!(
        "{{\"{}\": {FORMAT}, \"{}\": entry[\"{}\"], \"{}\": entry[\"{}\"], \"{}\": changes}}",
        top[0], top[1], top[1], top[2], top[2], top[3]
    )));
    assert!(GATHER.contains(&format!("for key in (\"{}\")", change.join("\", \""))));
    assert!(GATHER.contains("ensure_ascii=False,\n    separators=(\",\", \":\"),"));
    assert!(GATHER.contains(r#".replace("\u2028", "\\u2028").replace("\u2029", "\\u2029")"#));
}
