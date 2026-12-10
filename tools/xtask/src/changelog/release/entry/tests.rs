// SPDX-License-Identifier: MIT OR Apache-2.0
//! The form of a release's entry: its text, its line of JSON, and each fault
//! that its reader refuses.

use super::{Change, Entry, Fault, json, read, written};
use crate::changelog::release::version::Version;

/// Returns the entry of `0.2.0`, of 1 December 2026, with two changes: one
/// that breaks and names two surfaces, and one whose text holds a quote and
/// a backslash.
fn entry() -> Entry {
    Entry {
        version: Version {
            major: 0,
            minor: 2,
            patch: 0,
            alpha: None,
        },
        day: "2026-12-01".to_owned(),
        changes: vec![
            Change {
                name: "drop-a-field".to_owned(),
                kind: "removed".to_owned(),
                breaks: true,
                surfaces: vec!["output.v1".to_owned(), "ordy describe".to_owned()],
                text: "The line loses `fix`.".to_owned(),
            },
            Change {
                name: "quote".to_owned(),
                kind: "fixed".to_owned(),
                breaks: false,
                surfaces: vec!["registry.v1".to_owned()],
                text: "A \"quoted\" word and a \\ are kept.".to_owned(),
            },
        ],
    }
}

/// The text of the entry of [`entry`], as the page of the part gives it.
const TEXT: &str = concat!(
    "# SPDX-",
    "License-Identifier: MIT OR Apache-2.0\n",
    "version = \"0.2.0\"\n",
    "day = \"2026-12-01\"\n",
    "\n",
    "[[change]]\n",
    "name = \"drop-a-field\"\n",
    "kind = \"removed\"\n",
    "breaks = true\n",
    "surfaces = [\"output.v1\", \"ordy describe\"]\n",
    "text = \"The line loses `fix`.\"\n",
    "\n",
    "[[change]]\n",
    "name = \"quote\"\n",
    "kind = \"fixed\"\n",
    "breaks = false\n",
    "surfaces = [\"registry.v1\"]\n",
    "text = \"A \\\"quoted\\\" word and a \\\\ are kept.\"\n",
);

/// An entry is written as the licence's line, its version, its day, and one table for each change.
///
/// Scenario: the entry of `0.2.0` with two changes is written; then an entry of `0.1.1` that gathered no file.
///
/// Expected behavior:
/// - the first text is the one written out here: the licence's line, `version`, `day`, and a table `[[change]]` for each change with its name and its four keys, a quote and a backslash each escaped;
/// - the second is the licence's line, `version` and `day`, and no table.
#[test]
fn an_entry_is_written_as_its_version_its_day_and_one_table_for_each_change() {
    let none = Entry {
        version: Version {
            major: 0,
            minor: 1,
            patch: 1,
            alpha: None,
        },
        day: "2026-11-28".to_owned(),
        changes: Vec::new(),
    };

    assert_eq!(written(&entry()), TEXT);
    assert_eq!(
        written(&none),
        concat!(
            "# SPDX-",
            "License-Identifier: MIT OR Apache-2.0\nversion = \"0.1.1\"\nday = \"2026-11-28\"\n"
        )
    );
}

/// An entry's text reads back to the same entry.
///
/// Scenario: the text written out for the entry of `0.2.0` is read under the name `0.2.0.toml`; then the text that is written for an entry whose change's text holds a tab and the character U+007F; then the text written for the same entry as the alpha `0.2.0-alpha.1`, under the name `0.2.0-alpha.1.toml`, and under the name `0.2.0.toml`.
///
/// Expected behavior:
/// - the first reads as the entry of `0.2.0`, with its two changes;
/// - the second reads back to the entry that was written, the tab and the character kept;
/// - the alpha's text states `version = "0.2.0-alpha.1"`, and reads back to the alpha under its own name, and under the name of its release not at all.
#[test]
fn an_entry_s_text_reads_back_to_the_same_entry() {
    let mut control = entry();
    control.changes[0].text = "A tab\tand \u{7f} are kept.".to_owned();
    let mut alpha = entry();
    alpha.version.alpha = Some(1);

    assert_eq!(read("0.2.0.toml", TEXT), Ok(entry()));
    assert_eq!(read("0.2.0.toml", &written(&control)), Ok(control));
    assert!(written(&alpha).contains("\nversion = \"0.2.0-alpha.1\"\n"));
    assert_eq!(
        read("0.2.0-alpha.1.toml", &written(&alpha)),
        Ok(alpha.clone())
    );
    assert!(read("0.2.0.toml", &written(&alpha)).is_err());
}

/// An entry is one line of JSON: the form's version, the release's version and day, and each change.
///
/// Scenario: the entry of `0.2.0` with two changes is given as JSON, and the line is read back as a JSON value.
///
/// Expected behavior:
/// - the text holds no line feed, and opens with the form's version, the release's version and its day, in that order;
/// - the value is the one written out here: `format_version` 1, `version`, `day`, and `changes`, each with its `name`, `kind`, `breaks`, `surfaces` and `text`.
#[test]
fn an_entry_is_one_line_of_json() {
    let line = json(&entry());

    assert!(!line.contains('\n'));
    assert!(line.starts_with(
        "{\"format_version\":1,\"version\":\"0.2.0\",\"day\":\"2026-12-01\",\"changes\":[{\"name\":\"drop-a-field\",\"kind\":\"removed\",\"breaks\":true,\"surfaces\":[\"output.v1\",\"ordy describe\"],\"text\":"
    ));
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&line).ok(),
        Some(serde_json::json!({
            "format_version": 1,
            "version": "0.2.0",
            "day": "2026-12-01",
            "changes": [
                {
                    "name": "drop-a-field",
                    "kind": "removed",
                    "breaks": true,
                    "surfaces": ["output.v1", "ordy describe"],
                    "text": "The line loses `fix`."
                },
                {
                    "name": "quote",
                    "kind": "fixed",
                    "breaks": false,
                    "surfaces": ["registry.v1"],
                    "text": "A \"quoted\" word and a \\ are kept."
                }
            ]
        }))
    );
}

/// The line of JSON holds no character that ends a line for some reader.
///
/// Scenario: an entry whose first change's text holds U+2028 and U+2029 is given as JSON, and the line is read back as a JSON value.
///
/// Expected behavior:
/// - the line holds neither character, and holds each as its escape, `\u2028` and `\u2029`;
/// - read back, the change's text is the one that was given, with both characters.
#[test]
fn the_line_of_json_holds_no_character_that_ends_a_line() {
    let mut entry = entry();
    entry.changes[0].text = "One\u{2028}two\u{2029}three.".to_owned();

    let line = json(&entry);

    assert!(!line.contains(['\u{2028}', '\u{2029}', '\n']));
    assert!(line.contains("One\\u2028two\\u2029three."));
    let read: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(read["changes"][0]["text"], "One\u{2028}two\u{2029}three.");
}

/// Holds that the entry's text holds `old`, and returns the fault of that text with `old` replaced by `new`, read under `name`.
fn assert_planted_fault(name: &str, old: &str, new: &str) -> Option<Fault> {
    assert!(TEXT.contains(old), "{old}");
    read(name, &TEXT.replacen(old, new, 1)).err()
}

/// Returns the line and the first six words of a fault.
fn head(fault: Option<Fault>) -> Option<(u32, String)> {
    fault.map(|fault| {
        let words: Vec<&str> = fault.why.split(' ').take(6).collect();
        (fault.line, words.join(" "))
    })
}

/// An entry whose top does not have its form does not read, and the fault says what is wrong.
///
/// Scenario: the text of the entry of `0.2.0` is read with one thing altered each time: no licence's line; a line that is no TOML; a key that an entry does not hold; a version of two numbers; the file named for another version; a day that the calendar lacks; `change` given as a text.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the entry's text;
/// - each is a fault, at line 1 but for the line that is no TOML, at line 5, the key, at line 5, and `change`, at line 4;
/// - the faults open, in turn: `The entry's first line is not`, `The entry is not TOML that`, ``An entry has no key `released`.``, `The entry states no `version` that`, the same again, `The entry states no `day` of`, and ``The entry's `change` is not a``.
#[test]
fn an_entry_whose_top_has_not_its_form_does_not_read() {
    let named = "0.2.0.toml";

    assert_eq!(
        head(assert_planted_fault(named, "# SPDX-", "# ")),
        Some((1, "The entry's first line is not".to_owned()))
    );
    assert_eq!(
        head(assert_planted_fault(
            named,
            "\n[[change]]\nname = \"drop",
            "\n= = =\n[[change]]\nname = \"drop"
        )),
        Some((5, "The entry is not TOML that".to_owned()))
    );
    assert_eq!(
        head(assert_planted_fault(
            named,
            "\n[[change]]\nname = \"drop",
            "\nreleased = true\n[[change]]\nname = \"drop"
        )),
        Some((5, "An entry has no key `released`.".to_owned()))
    );
    assert_eq!(
        head(assert_planted_fault(
            named,
            "version = \"0.2.0\"",
            "version = \"0.2\""
        )),
        Some((1, "The entry states no `version` that".to_owned()))
    );
    assert_eq!(
        head(assert_planted_fault("0.2.1.toml", "day", "day")),
        Some((1, "The entry states no `version` that".to_owned()))
    );
    assert_eq!(
        head(assert_planted_fault(named, "2026-12-01", "2026-12-32")),
        Some((1, "The entry states no `day` of".to_owned()))
    );
    assert_eq!(
        head(read(
            named,
            concat!(
                "# SPDX-",
                "License-Identifier: MIT OR Apache-2.0\nversion = \"0.2.0\"\nday = \"2026-12-01\"\nchange = \"none\"\n"
            )
        )
        .err()),
        Some((4, "The entry's `change` is not a".to_owned()))
    );
}

/// A change of an entry that could not have been a change's file does not read, and neither do changes out of the order of their names.
///
/// Scenario: the text of the entry of `0.2.0` is read with one thing altered each time in its first change: a name with a capital; a kind that is none; `breaks` as a text; `surfaces` empty; a surface that is a number; a surface that is empty; a surface of two lines; a text of two lines; a key more; a key missing. Then with its two changes given the same name, and with the second named before the first.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the entry's text;
/// - each of the ten first is the fault `A change of the entry does`, at line 5, where the change's table starts;
/// - each of the two last is the fault `The entry's changes are not in`, at line 1.
#[test]
fn a_change_that_could_not_have_been_a_change_s_file_does_not_read() {
    let named = "0.2.0.toml";
    let change = Some((5, "A change of the entry does".to_owned()));
    let order = Some((1, "The entry's changes are not in".to_owned()));

    for (old, new) in [
        ("name = \"drop-a-field\"", "name = \"Drop-a-field\""),
        ("kind = \"removed\"", "kind = \"gone\""),
        ("breaks = true", "breaks = \"true\""),
        (
            "surfaces = [\"output.v1\", \"ordy describe\"]",
            "surfaces = []",
        ),
        (
            "surfaces = [\"output.v1\", \"ordy describe\"]",
            "surfaces = [1]",
        ),
        (
            "surfaces = [\"output.v1\", \"ordy describe\"]",
            "surfaces = [\"\"]",
        ),
        (
            "surfaces = [\"output.v1\", \"ordy describe\"]",
            "surfaces = [\"a\\nb\"]",
        ),
        (
            "text = \"The line loses `fix`.\"",
            "text = \"Two\\nlines.\"",
        ),
        ("breaks = true", "breaks = true\nmore = 1"),
        ("breaks = true\n", ""),
    ] {
        assert_eq!(head(assert_planted_fault(named, old, new)), change, "{new}");
    }
    assert_eq!(
        head(assert_planted_fault(
            named,
            "name = \"quote\"",
            "name = \"drop-a-field\""
        )),
        order
    );
    assert_eq!(
        head(assert_planted_fault(
            named,
            "name = \"quote\"",
            "name = \"a\""
        )),
        order
    );
}
