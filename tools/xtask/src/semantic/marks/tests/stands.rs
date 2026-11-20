// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a dismissal stands: directly above its unit, and nowhere else.

use crate::semantic::marks::{Mark, above, all, opening};

/// A dismissal of `R-1` on `line`, with the reason `why`.
fn dismissal(line: u32) -> Mark {
    Mark {
        rule: "R-1".to_owned(),
        reason: Some("why".to_owned()),
        line,
    }
}

/// A dismissal reaches the one unit directly below it, and no other.
///
/// Scenario: the members are three texts. In the first, a dismissal stands
/// inside the body of one test, on line 3, and the next test follows the
/// body's closing brace with no blank line, on line 6. In the second, one
/// dismissal on line 1 stands above three tests in a row with no blank line
/// between them, on lines 3, 5 and 7. In the third, a line of code stands
/// between the dismissal on line 1 and the unit on line 3.
///
/// Expected behavior:
/// - in the first, the test on line 6 has no dismissal;
/// - in the second, the test on line 3 has the dismissal, and the tests on
///   lines 5 and 7 have none;
/// - in the third, the unit has none.
#[test]
fn a_dismissal_reaches_the_one_unit_directly_below_it_and_no_other() {
    let body =
        "#[test]\nfn first() {\n    // perch: ignore[R-1] -- why\n}\n#[test]\nfn second() {}\n";
    let row = "// perch: ignore[R-1] -- why\n#[test]\nfn first() {}\n#[test]\nfn second() {}\n#[test]\nfn third() {}\n";
    let code = "// perch: ignore[R-1] -- why\nconst LIMIT: u32 = 3;\nfn unit() {}\n";

    assert_eq!(above(body, 6), []);
    assert_eq!(above(row, 3), [dismissal(1)]);
    assert_eq!(above(row, 5), []);
    assert_eq!(above(row, 7), []);
    assert_eq!(above(code, 3), []);
}

/// Comment lines and attributes may stand between a dismissal and its unit.
///
/// Scenario: a Rust unit on line 6 has, above it, a dismissal on line 1, a
/// plain comment, two lines of doc comment and an attribute; a Python unit
/// on line 4 has a dismissal on line 1, a comment and a decorator.
///
/// Expected behavior:
/// - the Rust unit has its dismissal;
/// - the Python unit has its dismissal;
/// - a unit that is placed at its first attribute, line 5 in Rust and line
///   3 in Python, has the same dismissal as at its own line;
/// - so has one placed at its decorator, line 1, whose dismissal stands
///   under the decorator, on line 2.
#[test]
fn comment_lines_and_attributes_may_stand_between_a_dismissal_and_its_unit() {
    let rust = "// perch: ignore[R-1] -- why\n// A plain comment.\n/// One sentence.\n///\n#[test]\nfn unit() {}\n";
    let python = "# perch: ignore[R-1] -- why\n# A comment.\n@decorated\ndef test_unit() -> None:\n    pass\n";

    assert_eq!(above(rust, 6), [dismissal(1)]);
    assert_eq!(above(python, 4), [dismissal(1)]);
    assert_eq!(above(rust, 5), [dismissal(1)]);
    assert_eq!(above(python, 3), [dismissal(1)]);
    let under = "@decorated\n# perch: ignore[R-1] -- why\ndef test_unit() -> None:\n    pass\n";
    assert_eq!(above(under, 1), [dismissal(2)]);
}

/// An attribute that spans lines ends what stands above it, and a
/// dismissal under it is read.
///
/// Scenario: a unit on line 6 has an attribute over lines 2 to 5 above it.
/// In one text the dismissal stands above the attribute, on line 1; in the
/// other it stands under the attribute, directly above the unit, which is
/// then on line 6 and the attribute on lines 1 to 4.
///
/// Expected behavior:
/// - the dismissal above the attribute is not the unit's: the lines inside
///   the attribute are neither comments nor attributes of one line;
/// - the dismissal under the attribute is the unit's.
#[test]
fn an_attribute_that_spans_lines_ends_what_stands_above_it() {
    let over =
        "// perch: ignore[R-1] -- why\n#[cfg_attr(\n    test,\n    ignore\n)]\nfn unit() {}\n";
    let under =
        "#[cfg_attr(\n    test,\n    ignore\n)]\n// perch: ignore[R-1] -- why\nfn unit() {}\n";

    assert_eq!(above(over, 6), []);
    assert_eq!(above(under, 6), [dismissal(5)]);
}

/// Every dismissal of a file is read, wherever it stands.
///
/// Scenario: a text holds four dismissals: on line 1, among the comment
/// lines that open it; on line 5, inside a body; on line 8, above nothing
/// but a blank line; and on line 10, as the file's last line. A fifth line,
/// line 3, holds the words of a dismissal after code.
///
/// Expected behavior:
/// - the four are read, on lines 1, 5, 8 and 10;
/// - the line that holds code before the words is no dismissal;
/// - the file's opening holds the first alone.
#[test]
fn every_dismissal_of_a_file_is_read_wherever_it_stands() {
    let text = "// perch: ignore[R-1] -- why\n\nlet x = 1; // perch: ignore[R-1] -- why\nfn unit() {\n    // perch: ignore[R-1] -- why\n}\n\n// perch: ignore[R-1] -- why\n\n// perch: ignore[R-1] -- why\n";

    assert_eq!(
        all(text),
        [dismissal(1), dismissal(5), dismissal(8), dismissal(10)]
    );
    assert_eq!(opening(text), [dismissal(1)]);
}

/// The opening of a file is its comment lines before any other line.
///
/// Scenario: the members are two texts. The first opens with a comment, a
/// line of code and then a dismissal, with no blank line among them. The
/// second opens with a blank line, and then a dismissal.
///
/// Expected behavior:
/// - neither has a dismissal in its opening.
#[test]
fn the_opening_of_a_file_is_its_comment_lines_before_any_other_line() {
    let after_code = "// A file.\nuse a::b;\n// perch: ignore[R-1] -- why\n";
    let after_blank = "\n// perch: ignore[R-1] -- why\n";

    assert_eq!(opening(after_code), []);
    assert_eq!(opening(after_blank), []);
}

/// A dismissal with nothing after its dashes gives no reason.
///
/// Scenario: the members are four lines above a unit on line 2: the
/// dismissal ends at its dashes; spaces alone follow the dashes; words
/// follow the bracket with no dashes; and one word follows the dashes.
///
/// Expected behavior:
/// - the first three give no reason;
/// - the fourth gives its one word.
#[test]
fn a_dismissal_with_nothing_after_its_dashes_gives_no_reason() {
    let reason = |line: &str| {
        let marks = above(&format!("{line}\nfn unit() {{}}\n"), 2);
        assert_eq!(marks.len(), 1, "{line}");
        marks.into_iter().next().and_then(|mark| mark.reason)
    };

    assert_eq!(reason("// perch: ignore[R-1] --"), None);
    assert_eq!(reason("// perch: ignore[R-1] --   "), None);
    assert_eq!(reason("// perch: ignore[R-1] because"), None);
    assert_eq!(
        reason("// perch: ignore[R-1] -- why"),
        Some("why".to_owned())
    );
}
