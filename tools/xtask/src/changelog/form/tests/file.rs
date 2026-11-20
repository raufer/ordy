// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change's file whole, and the faults of the file itself: its name, its
//! first line, and a text that is not TOML or cannot be read.

use super::{KEYS, PATH, but, faults, faults_at, table};
use crate::changelog::form::{KINDS, LICENCE, Read, read, unread, well_named};

/// A file that has its form gives no finding, and names its surfaces.
///
/// Scenario: a file named in lower-case words, with the licence line first
/// and the four keys; then the same file with each of the six kinds, with
/// `breaks` true, and with two surfaces.
///
/// Expected behavior:
/// - the first has no fault, and names `importa describe`;
/// - each kind, and `breaks = true`, has no fault;
/// - the file of two surfaces names both, in the order it lists them.
#[test]
fn a_file_that_has_its_form_gives_no_finding_and_names_its_surfaces() {
    let whole = read(PATH, &but("added", "added"), &table());

    assert_eq!(
        whole,
        Read {
            surfaces: vec!["importa describe".to_owned()],
            faults: Vec::new(),
        }
    );
    for kind in KINDS {
        assert_eq!(faults(&but("added", kind)), [""; 0], "{kind}");
    }
    assert_eq!(
        KINDS,
        [
            "added",
            "changed",
            "deprecated",
            "removed",
            "fixed",
            "security"
        ]
    );
    assert_eq!(faults(&but("false", "true")), [""; 0]);
    let two = read(
        PATH,
        &but(
            "[\"importa describe\"]",
            "[\"output.v1\", \"importa describe\"]",
        ),
        &table(),
    );
    assert_eq!(two.faults, Vec::new());
    assert_eq!(two.surfaces, ["output.v1", "importa describe"]);
}

/// A name is lower-case words joined by `-` and ended with `.toml`.
///
/// Scenario: names of one word, of several, with digits, and with each end
/// of the two ranges of characters; then names with an upper-case letter, an
/// underscore, a space, a dot, an empty word, the characters just outside
/// the two ranges, another ending and no stem.
///
/// Expected behavior:
/// - each of the first is well named;
/// - each of the second is not.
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

/// A file whose name is not of the form is one finding at its first line.
///
/// Scenario: a file that has its form in everything but its name,
/// `Describe-Command.toml`.
///
/// Expected behavior:
/// - one `CHANGE-001` finding at line 1, which names the file's name and
///   says how to rename it.
#[test]
fn a_file_whose_name_is_not_of_the_form_is_one_finding_at_its_first_line() {
    assert_eq!(
        faults_at("changes/Describe-Command.toml", &but("added", "added")),
        [
            "[CHANGE-001] changes/Describe-Command.toml:1: The name `Describe-Command.toml` is not lower-case words joined by `-` and ended with `.toml`. — fix: Rename the file for the change, in lower-case letters and digits, with `-` between its words and `.toml` at its end."
        ]
    );
}

/// A file whose first line is not the licence line is one finding there.
///
/// Scenario: a file with its four keys and no licence line; one with the
/// licence line second, under a comment; one whose first line is the
/// licence of another kind; and an empty file's first line.
///
/// Expected behavior:
/// - each of the first three is one finding at line 1, which gives the line
///   that the file must open with;
/// - the empty file has that finding too, beside one for each key it lacks.
#[test]
fn a_file_whose_first_line_is_not_the_licence_line_is_one_finding_there() {
    let finding = format!(
        "[CHANGE-001] changes/describe-command.toml:1: The file's first line is not `{LICENCE}`. — fix: Put that line first, exactly as it is written here, and the four keys below it."
    );

    assert_eq!(faults(KEYS), [finding.as_str()]);
    assert_eq!(
        faults(&format!("# A change.\n{LICENCE}\n{KEYS}")),
        [finding.as_str()]
    );
    assert_eq!(
        faults(&format!(
            "{}\n{KEYS}",
            LICENCE.replace("MIT OR Apache-2.0", "MIT")
        )),
        [finding.as_str()]
    );
    assert_eq!(
        LICENCE,
        concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0")
    );
    assert!(faults("").contains(&finding));
    assert_eq!(faults("").len(), 5);
}

/// A file that is not TOML is one finding at the faulty line.
///
/// Scenario: a file whose third line gives `breaks` no value.
///
/// Expected behavior:
/// - one finding at line 3, which says that the file is not TOML that can
///   be read;
/// - the file names no surface.
#[test]
fn a_file_that_is_not_toml_is_one_finding_at_the_faulty_line() {
    let text = but("breaks = false", "breaks =");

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
    assert_eq!(read(PATH, &text, &table()).surfaces, Vec::<String>::new());
}

/// Each fault of a file is its own finding, in the order of their lines.
///
/// Scenario: a file with no licence line, a kind that is none of the six at
/// line 1, `breaks` as a text at line 2, an unknown surface at line 3 and a
/// text with no full stop at line 4.
///
/// Expected behavior:
/// - five findings, one for each fault, at lines 1, 1, 2, 3 and 4.
#[test]
fn each_fault_of_a_file_is_its_own_finding_in_the_order_of_their_lines() {
    let found =
        faults("kind = \"new\"\nbreaks = \"no\"\nsurfaces = [\"cli\"]\ntext = \"A change\"\n");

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

/// An entry of `changes/` that cannot be read is one finding at its first
/// line.
///
/// Scenario: the finding for an entry that is not a file of text is asked
/// for.
///
/// Expected behavior:
/// - it is a `CHANGE-001` finding at line 1 of the entry, which says that
///   every entry directly under `changes/` is a change's file.
#[test]
fn an_entry_that_cannot_be_read_is_one_finding_at_its_first_line() {
    assert_eq!(
        unread("changes/old").to_string(),
        "[CHANGE-001] changes/old:1: This entry of `changes/` is not a file of UTF-8 text, so it is no change's file. — fix: Write it as a TOML file in UTF-8, or remove it; every entry directly under `changes/` is a change's file."
    );
}
