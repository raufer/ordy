// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each key of a change's file holds: a kind, a boolean, a list of
//! surfaces and a text of one line.

use super::{PATH, but, faults, table};
use crate::changelog::form::read;
use crate::changelog::surfaces;

/// A kind that is none of the six is a finding at the key.
///
/// Scenario: files whose `kind`, at line 2, is `fix`, `Added`, an empty
/// text, and a number.
///
/// Expected behavior:
/// - each text is one finding at line 2, which names what was given;
/// - the number is one finding at line 2, which says that `kind` is not a
///   text.
#[test]
fn a_kind_that_is_none_of_the_six_is_a_finding_at_the_key() {
    let fix = "Give `kind` one of `added`, `changed`, `deprecated`, `removed`, `fixed` and `security`, as a text.";

    for kind in ["fix", "Added", ""] {
        assert_eq!(
            faults(&but("\"added\"", &format!("\"{kind}\""))),
            [format!(
                "[CHANGE-001] changes/describe-command.toml:2: `kind` is `{kind}`, which is no kind of change. — fix: {fix}"
            )]
        );
    }
    assert_eq!(
        faults(&but("\"added\"", "1")),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:2: `kind` is not a text. — fix: {fix}"
        )]
    );
}

/// A `breaks` that is not a boolean is a finding at the key.
///
/// Scenario: files whose `breaks`, at line 3, is the text `false`, the
/// number 0, and a list.
///
/// Expected behavior:
/// - each is one finding at line 3, which says that `breaks` is neither
///   `true` nor `false`.
#[test]
fn a_breaks_that_is_not_a_boolean_is_a_finding_at_the_key() {
    for breaks in ["\"false\"", "0", "[false]"] {
        assert_eq!(
            faults(&but("breaks = false", &format!("breaks = {breaks}"))),
            [
                "[CHANGE-001] changes/describe-command.toml:3: `breaks` is neither `true` nor `false`. — fix: Give `breaks` `true` when the change breaks a stable surface, and `false` when it does not, with no quotes."
            ],
            "{breaks}"
        );
    }
}

/// `surfaces` that is not a list of one name at least is a finding at the
/// key.
///
/// Scenario: files whose `surfaces`, at line 4, is a text, and an empty
/// list; and a file whose list holds a name and a number, the number at
/// line 6.
///
/// Expected behavior:
/// - the text is one finding at line 4, which says that it is not a list,
///   and the file names no surface;
/// - the empty list is one finding at line 4, which says that it names no
///   surface;
/// - the number is one finding at line 6, and the file still names the
///   surface beside it.
#[test]
fn surfaces_that_is_not_a_list_of_one_name_at_least_is_a_finding_at_the_key() {
    let fix = "Give `surfaces` a list of the surfaces that the change touches, one at least, each by its name in `tools/xtask/surfaces.toml`.";
    let listed = "[\"importa describe\"]";

    let text = read(PATH, &but(listed, "\"importa describe\""), &table());
    assert_eq!(
        text.faults
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:4: `surfaces` is not a list. — fix: {fix}"
        )]
    );
    assert_eq!(text.surfaces, Vec::<String>::new());
    assert_eq!(
        faults(&but(listed, "[]")),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:4: `surfaces` names no surface. — fix: {fix}"
        )]
    );
    let mixed = read(
        PATH,
        &but(listed, "[\n  \"importa describe\",\n  7,\n]"),
        &table(),
    );
    assert_eq!(
        mixed
            .faults
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:6: `surfaces` holds an entry that is not a text. — fix: {fix}"
        )]
    );
    assert_eq!(mixed.surfaces, ["importa describe"]);
}

/// A surface that the table does not hold is a finding at the name, which
/// gives the nearest row.
///
/// Scenario: a file whose list holds a row of the table at line 5 and
/// `output.v2` at line 6; and a file that names `output.v1`, held to a table
/// with no row.
///
/// Expected behavior:
/// - the first is one finding at line 6, which names `output.v2`, the table,
///   and `output.v1` as the nearest surface; the file names both;
/// - the second is one finding at line 4, which says that the table holds
///   no row and where a row is added.
#[test]
fn a_surface_that_the_table_does_not_hold_is_a_finding_that_gives_the_nearest_row() {
    let listed = "[\"importa describe\"]";

    let unknown = read(
        PATH,
        &but(listed, "[\n  \"importa describe\",\n  \"output.v2\",\n]"),
        &table(),
    );
    assert_eq!(
        unknown
            .faults
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        [
            "[CHANGE-001] changes/describe-command.toml:6: `surfaces` names `output.v2`, which is no surface of `tools/xtask/surfaces.toml`. — fix: Name the surface as the table spells it; the nearest is `output.v1`."
        ]
    );
    assert_eq!(unknown.surfaces, ["importa describe", "output.v2"]);

    let empty = surfaces::read("tools/xtask/surfaces.toml", "").expect("the table reads");
    let none = read(PATH, &but(listed, "[\"output.v1\"]"), &empty);
    assert_eq!(
        none.faults
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        [
            "[CHANGE-001] changes/describe-command.toml:4: `surfaces` names `output.v1`, which is no surface of `tools/xtask/surfaces.toml`. — fix: Add the surface's row to `tools/xtask/surfaces.toml` and to the table of `docs/versioning.md`; the table holds no row."
        ]
    );
}

/// A `text` that is not one line ended with a full stop is a finding at the
/// key.
///
/// Scenario: files whose `text`, at line 5, runs over two lines in a text of
/// several lines; holds an escaped line feed, and an escaped carriage
/// return; ends with no full stop, with a question mark, and with a space
/// after its full stop; is empty; is a number; and runs over two lines with
/// no full stop at its end.
///
/// Expected behavior:
/// - each text of two lines is one finding at line 5, which says that it
///   runs over more than one line;
/// - each text with no full stop at its end is one finding at line 5, which
///   says so;
/// - the number is one finding, which says that `text` is not a text;
/// - the last has both findings, the full stop's first.
#[test]
fn a_text_that_is_not_one_line_ended_with_a_full_stop_is_a_finding_at_the_key() {
    let fix =
        "Give `text` one sentence for a person, as a text on one line that ends with a full stop.";
    let given = |text: &str| {
        faults(&but(
            "\"`importa describe` prints the command tree.\"",
            text,
        ))
    };
    let lines = format!(
        "[CHANGE-001] changes/describe-command.toml:5: `text` runs over more than one line. — fix: {fix}"
    );
    let stop = format!(
        "[CHANGE-001] changes/describe-command.toml:5: `text` does not end with a full stop. — fix: {fix}"
    );

    for text in [
        "\"\"\"One.\nTwo.\"\"\"",
        "\"One.\\nTwo.\"",
        "\"One.\\rTwo.\"",
    ] {
        assert_eq!(given(text), [lines.as_str()], "{text}");
    }
    for text in ["\"One\"", "\"One?\"", "\"One. \"", "\"\""] {
        assert_eq!(given(text), [stop.as_str()], "{text}");
    }
    assert_eq!(
        given("7"),
        [format!(
            "[CHANGE-001] changes/describe-command.toml:5: `text` is not a text. — fix: {fix}"
        )]
    );
    assert_eq!(given("\"One.\\nTwo\""), [stop, lines]);
}
