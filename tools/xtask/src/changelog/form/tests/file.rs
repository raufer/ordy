// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change's file whole, and the faults of the file itself: its name, its
//! first line, and a text that is not TOML or cannot be read.

use super::given::{KEYS, LINE, PATH, assert_planted, faults, faults_at};
use crate::changelog::form::{Read, Said, file_name, read, unread, well_named};

/// A file that has its form gives no finding, and says what its four keys
/// hold.
///
/// Scenario: a file named in lower-case words, with the licence line first
/// and the four keys, is read; then the same file with each of the six kinds
/// that the page lists, with `breaks` true, and with two surfaces, the first
/// at line 5 and the second at line 6.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - the first has no fault, and says `added`, `false`, the one surface
///   `importa describe`, at line 4, and its text;
/// - each of the six kinds has no fault, and is the kind that the file says;
/// - `breaks = true` has no fault, and the file says `true`;
/// - the file of two surfaces has no fault, and names both in the order it
///   lists them, at lines 5 and 6.
#[test]
fn a_file_that_has_its_form_gives_no_finding_and_says_what_its_four_keys_hold() {
    let whole = read(PATH, &assert_planted("added", "added"));

    assert_eq!(
        whole,
        Read {
            said: Said {
                kind: Some("added".to_owned()),
                breaks: Some(false),
                surfaces: vec!["importa describe".to_owned()],
                text: Some("`importa describe` prints the command tree.".to_owned()),
            },
            lines: vec![4],
            faults: Vec::new(),
        }
    );
    for kind in [
        "added",
        "changed",
        "deprecated",
        "removed",
        "fixed",
        "security",
    ] {
        let read = read(PATH, &assert_planted("added", kind));
        assert_eq!(read.faults, Vec::new(), "{kind}");
        assert_eq!(read.said.kind.as_deref(), Some(kind));
    }
    let breaking = read(PATH, &assert_planted("false", "true"));
    assert_eq!(breaking.faults, Vec::new());
    assert_eq!(breaking.said.breaks, Some(true));
    let two = read(
        PATH,
        &assert_planted(
            "[\"importa describe\"]",
            "[\n  \"output.v1\",\n  \"importa describe\",\n]",
        ),
    );
    assert_eq!(two.faults, Vec::new());
    assert_eq!(two.said.surfaces, ["output.v1", "importa describe"]);
    assert_eq!(two.lines, [5, 6]);
}

/// A name is lower-case words joined by `-` and ended with `.toml`.
///
/// Scenario: five names are asked about, of one word, of several, with
/// digits, and with each end of the two ranges of characters; then sixteen
/// more, with an upper-case letter at the start and at the end, an
/// underscore, a space, a dot, an empty word in the middle, at the start and
/// at the end, the four characters just outside the two ranges, another
/// ending, no ending, an ending after the ending, and no stem.
///
/// Expected behavior:
/// - each of the first five is well named;
/// - none of the sixteen is.
#[test]
fn a_name_is_lower_case_words_joined_by_hyphens_and_ended_with_toml() {
    for name in [
        "describe.toml",
        "describe-command.toml",
        "format-version-2.toml",
        "az-09.toml",
        "2.toml",
    ] {
        assert!(well_named(name), "{name}");
    }
    for name in [
        "Describe-command.toml",
        "describe-commanD.toml",
        "describe_command.toml",
        "describe command.toml",
        "describe.command.toml",
        "describe--command.toml",
        "-describe.toml",
        "describe-.toml",
        "describe`.toml",
        "describe{.toml",
        "describe/.toml",
        "describe:.toml",
        "describe-command.tml",
        "describe-command",
        "describe-command.toml.txt",
        ".toml",
    ] {
        assert!(!well_named(name), "{name}");
    }
}

/// A change's file is what lies directly under `changes/` and does not open
/// with a dot.
///
/// Scenario: the name of a change's file is asked of a file directly under
/// `changes/`, of a Markdown file there, of a file whose name opens with a
/// dot, of a file in a folder under `changes/`, of the folder itself with
/// and without its `/`, of a file in a folder whose name opens alike, of a
/// file at the root whose name opens alike, and of a file elsewhere.
///
/// Expected behavior:
/// - the file directly under `changes/` gives its name, and so does the
///   Markdown file, which is held to the form like any other;
/// - the other seven give none.
#[test]
fn a_change_s_file_is_what_lies_directly_under_changes_and_does_not_open_with_a_dot() {
    assert_eq!(
        file_name("changes/describe-command.toml"),
        Some("describe-command.toml")
    );
    assert_eq!(file_name("changes/README.md"), Some("README.md"));
    for path in [
        "changes/.gitkeep",
        "changes/old/describe-command.toml",
        "changes/",
        "changes",
        "changes-old/describe-command.toml",
        "changes-old.toml",
        "docs/versioning.md",
    ] {
        assert_eq!(file_name(path), None, "{path}");
    }
}

/// A file whose name is not of the form is one finding at its first line.
///
/// Scenario: a file that has its form in everything but its name,
/// `Describe-Command.toml`.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - one `CHANGE-001` finding at line 1, which names the file's name and
///   says how to rename it.
#[test]
fn a_file_whose_name_is_not_of_the_form_is_one_finding_at_its_first_line() {
    assert_eq!(
        faults_at(
            "changes/Describe-Command.toml",
            &assert_planted("added", "added")
        ),
        [
            "[CHANGE-001] changes/Describe-Command.toml:1: The name `Describe-Command.toml` is not lower-case words joined by `-` and ended with `.toml`. — fix: Rename the file for the change, in lower-case letters and digits, with `-` between its words and `.toml` at its end."
        ]
    );
}

/// A file whose first line is not the licence line is one finding there.
///
/// Scenario: four files are read: one with its four keys and no licence
/// line; one with the licence line second, under a comment; one whose first
/// line names another licence; and an empty file.
///
/// Expected behavior:
/// - each of the first three is one finding at line 1, which gives the line
///   that the file must open with;
/// - the empty file has five findings, that one among them.
#[test]
fn a_file_whose_first_line_is_not_the_licence_line_is_one_finding_there() {
    let finding = format!(
        "[CHANGE-001] changes/describe-command.toml:1: The file's first line is not `{LINE}`. — fix: Put that line first, exactly as it is written here, and the four keys below it."
    );

    assert_eq!(faults(KEYS), [finding.as_str()]);
    assert_eq!(
        faults(&format!("# A change.\n{LINE}\n{KEYS}")),
        [finding.as_str()]
    );
    assert_eq!(
        faults(&format!(
            "{}\n{KEYS}",
            LINE.replace("MIT OR Apache-2.0", "MIT")
        )),
        [finding.as_str()]
    );
    assert_eq!(faults("").len(), 5);
    assert!(faults("").contains(&finding));
}

/// A file that is not TOML is one finding at the faulty line.
///
/// Scenario: a file whose third line gives `breaks` no value.
///
/// Expected behavior:
/// - each text that the scenario replaces stands in the four keys;
/// - there is one finding;
/// - it is at line 3, and says that the file is not TOML that can be read;
/// - its fix says to correct the TOML at that line;
/// - the file says nothing: no kind, no surface, no text.
#[test]
fn a_file_that_is_not_toml_is_one_finding_at_the_faulty_line() {
    let text = assert_planted("breaks = false", "breaks =");

    let found = faults(&text);

    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with(
            "[CHANGE-001] changes/describe-command.toml:3: The file is not TOML that can be read: "
        ),
        "{found:?}"
    );
    assert!(
        found[0].ends_with(" — fix: Correct the TOML at this line."),
        "{found:?}"
    );
    assert_eq!(read(PATH, &text).said, Said::default());
}

/// Five faults of one file are five findings, in the order of their lines.
///
/// Scenario: a file with no licence line, a kind that is none of the six at
/// line 1, `breaks` as a text at line 2, a list of surfaces that is empty at
/// line 3, and a text with no full stop at line 4.
///
/// Expected behavior:
/// - there are five findings, each a `CHANGE-001` of the file, at lines 1,
///   1, 2, 3 and 4.
#[test]
fn five_faults_of_one_file_are_five_findings_in_the_order_of_their_lines() {
    let found = faults("kind = \"new\"\nbreaks = \"no\"\nsurfaces = []\ntext = \"A change\"\n");

    let heads: Vec<&str> = found
        .iter()
        .filter_map(|line| line.split(": ").next())
        .collect();
    assert_eq!(
        heads,
        [
            "[CHANGE-001] changes/describe-command.toml:1",
            "[CHANGE-001] changes/describe-command.toml:1",
            "[CHANGE-001] changes/describe-command.toml:2",
            "[CHANGE-001] changes/describe-command.toml:3",
            "[CHANGE-001] changes/describe-command.toml:4",
        ]
    );
}

/// What lies under `changes/` and cannot be read is one finding at its
/// first line.
///
/// Scenario: the finding for a path under `changes/` that is no file of
/// text is asked for.
///
/// Expected behavior:
/// - it is a `CHANGE-001` finding at line 1 of the path, which names the
///   path and says that everything directly under `changes/` is a change's
///   file.
#[test]
fn what_lies_under_changes_and_cannot_be_read_is_one_finding_at_its_first_line() {
    assert_eq!(
        unread("changes/old").to_string(),
        "[CHANGE-001] changes/old:1: `changes/old` is not a file of UTF-8 text, so it is no change's file. — fix: Write it as a TOML file in UTF-8, or remove it; everything directly under `changes/` is a change's file."
    );
}

/// What a file says, as a reader reads it, sets aside the spacing and the
/// case of its text and the order of its surfaces, and nothing else.
///
/// Scenario: a file of the kind `changed` that does not break, which names
/// `output.v1` and then `importa describe`, and whose text is `  The Line
/// gains\ta  field. `, is asked what it says as a reader reads it; then the
/// same is asked of that file with another kind, with `breaks` true, with
/// one surface less, and with one word of its text changed.
///
/// Expected behavior:
/// - the text reads `the line gains a field.`: in lower case, each run of
///   white space as one space, and none at its ends;
/// - the surfaces read `importa describe` and then `output.v1`, in the
///   order of their spelling;
/// - the kind and `breaks` read as they are;
/// - each of the four other files reads otherwise than the first.
#[test]
fn what_a_file_says_as_a_reader_reads_it_sets_aside_spacing_case_and_order() {
    let said = Said {
        kind: Some("changed".to_owned()),
        breaks: Some(false),
        surfaces: vec!["output.v1".to_owned(), "importa describe".to_owned()],
        text: Some("  The Line gains\ta  field. ".to_owned()),
    };

    let read = said.as_read();

    assert_eq!(
        read,
        Said {
            kind: Some("changed".to_owned()),
            breaks: Some(false),
            surfaces: vec!["importa describe".to_owned(), "output.v1".to_owned()],
            text: Some("the line gains a field.".to_owned()),
        }
    );
    let others = [
        Said {
            kind: Some("fixed".to_owned()),
            ..said.clone()
        },
        Said {
            breaks: Some(true),
            ..said.clone()
        },
        Said {
            surfaces: vec!["output.v1".to_owned()],
            ..said.clone()
        },
        Said {
            text: Some("The line gains one field.".to_owned()),
            ..said.clone()
        },
    ];
    for other in others {
        assert_ne!(other.as_read(), read, "{other:?}");
    }
}
