// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dismissals: `// perch: ignore[ID] -- why` above a unit in Rust, the
//! same after `#` in Python.
//!
//! A dismissal is a comment line of its own, read from the file's text. It
//! stands above its unit with no blank line between: in the unbroken run of
//! lines that ends on the line before the unit's, its doc comment and its
//! attributes among them. A dismissal of a rule that is asked of whole
//! files stands in the file's opening run of lines, before its first blank
//! line.
//!
//! The reason is what follows ` -- `. A dismissal without one dismisses
//! nothing; [`super::dismiss`] says what each becomes.

/// What opens a dismissal, after the comment's own sign.
const OPENS: &str = "perch: ignore[";

/// Holds one dismissal, as its line states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The id of the rule it dismisses.
    pub rule: String,
    /// Why, when it says.
    pub reason: Option<String>,
    /// Its line, counted from 1.
    pub line: u32,
}

/// Returns the dismissal that `line` states, if it is one.
fn mark(line: &str, number: u32) -> Option<Mark> {
    let comment = line.trim_start();
    if !(comment.starts_with("//") || comment.starts_with('#')) {
        return None;
    }
    let said = comment.trim_start_matches(['/', '#', '!']).trim_start();
    let (rule, rest) = said.strip_prefix(OPENS)?.split_once(']')?;
    let reason = rest
        .trim_start()
        .strip_prefix("--")
        .map(str::trim)
        .filter(|reason| !reason.is_empty());
    Some(Mark {
        rule: rule.trim().to_owned(),
        reason: reason.map(str::to_owned),
        line: number,
    })
}

/// Returns the dismissals above the unit at `line` of `text`: those of the
/// unbroken run of lines that ends on the line before it.
#[must_use]
pub fn above(text: &str, line: u32) -> Vec<Mark> {
    let lines: Vec<&str> = text.lines().collect();
    let before = usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX);
    let mut marks: Vec<Mark> = lines
        .iter()
        .enumerate()
        .take(before)
        .rev()
        .take_while(|(_, line)| !line.trim().is_empty())
        .filter_map(|(index, line)| mark(line, numbered(index)))
        .collect();
    marks.reverse();
    marks
}

/// Returns the dismissals of the opening run of lines of `text`: those
/// before its first blank line.
#[must_use]
pub fn opening(text: &str) -> Vec<Mark> {
    text.lines()
        .enumerate()
        .take_while(|(_, line)| !line.trim().is_empty())
        .filter_map(|(index, line)| mark(line, numbered(index)))
        .collect()
}

/// The number of the line at `index`, counted from 1.
fn numbered(index: usize) -> u32 {
    u32::try_from(index + 1).unwrap_or(u32::MAX)
}

/// Returns the comment sign of the file at `path`: `#` for Python, `//`
/// for any other.
#[must_use]
pub fn sign(path: &str) -> &'static str {
    if std::path::Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "py")
    {
        "#"
    } else {
        "//"
    }
}

#[cfg(test)]
mod tests {
    use super::{Mark, above, opening, sign};

    const RUST: &str = "use a::b;\n\n// perch: ignore[TEST-005.outcomes] -- the list names the guard on the count\n/// One sentence.\n///\n/// Scenario: given.\n#[test]\nfn first() {}\n\n// perch: ignore[TEST-005.outcomes]\n#[test]\nfn second() {}\n\n// perch: ignore[LAYER-API] -- far above\n\n#[test]\nfn third() {}\n";

    const PYTHON: &str = "# SPDX-License-Identifier: MIT OR Apache-2.0\n# perch: ignore[LANG-001.python] -- a word of the upstream library\n\"\"\"A file.\"\"\"\n\n# perch: ignore[TEST-005.outcomes] --   the body asserts through a helper  \n@decorated\ndef test_one() -> None:\n    pass\n";

    /// A dismissal above a unit is read with its rule and its reason.
    ///
    /// Scenario: a Rust text holds a dismissal with a reason on line 3,
    /// above the doc comment and the attribute of the unit on line 8; a
    /// Python text holds one on line 5, above a decorator and the unit on
    /// line 7, with spaces around its reason.
    ///
    /// Expected behavior:
    /// - the Rust unit has one dismissal, of `TEST-005.outcomes`, on line 3,
    ///   with its reason;
    /// - the Python unit has one, on line 5, its reason without the spaces
    ///   around it.
    #[test]
    fn a_dismissal_above_a_unit_is_read_with_its_rule_and_its_reason() {
        assert_eq!(
            above(RUST, 8),
            [Mark {
                rule: "TEST-005.outcomes".to_owned(),
                reason: Some("the list names the guard on the count".to_owned()),
                line: 3,
            }]
        );
        assert_eq!(
            above(PYTHON, 7),
            [Mark {
                rule: "TEST-005.outcomes".to_owned(),
                reason: Some("the body asserts through a helper".to_owned()),
                line: 5,
            }]
        );
    }

    /// A dismissal with no reason is read as one that gives none.
    ///
    /// Scenario: the Rust text holds `// perch: ignore[TEST-005.outcomes]`
    /// alone on line 10, above the unit on line 12.
    ///
    /// Expected behavior:
    /// - the unit has one dismissal, on line 10, with no reason.
    #[test]
    fn a_dismissal_with_no_reason_is_read_as_one_that_gives_none() {
        assert_eq!(
            above(RUST, 12),
            [Mark {
                rule: "TEST-005.outcomes".to_owned(),
                reason: None,
                line: 10,
            }]
        );
    }

    /// A blank line ends what stands above a unit.
    ///
    /// Scenario: the Rust text holds a dismissal on line 14, a blank line,
    /// and then the unit on line 17 under its attribute; the unit on line 1
    /// has no line above it.
    ///
    /// Expected behavior:
    /// - the unit on line 17 has no dismissal;
    /// - the unit on line 1 has none.
    #[test]
    fn a_blank_line_ends_what_stands_above_a_unit() {
        assert_eq!(above(RUST, 17), []);
        assert_eq!(above(RUST, 1), []);
    }

    /// A file's dismissals are those of its opening run of lines.
    ///
    /// Scenario: the Python text opens with its licence line and a
    /// dismissal on line 2, and holds another after its first blank line;
    /// the Rust text opens with a line of code, and a blank line after it.
    ///
    /// Expected behavior:
    /// - the Python file has one dismissal, of `LANG-001.python`, on line 2;
    /// - the Rust file has none.
    #[test]
    fn a_file_s_dismissals_are_those_of_its_opening_run_of_lines() {
        assert_eq!(
            opening(PYTHON),
            [Mark {
                rule: "LANG-001.python".to_owned(),
                reason: Some("a word of the upstream library".to_owned()),
                line: 2,
            }]
        );
        assert_eq!(opening(RUST), []);
    }

    /// The comment sign is `#` in Python and `//` in any other file.
    ///
    /// Scenario: the sign is asked for a Python path, a Rust path and a
    /// path with no extension.
    ///
    /// Expected behavior:
    /// - `python/tests/test_version.py` gives `#`;
    /// - `src/lib.rs` and `Makefile` give `//`.
    #[test]
    fn the_comment_sign_is_a_hash_in_python_and_two_slashes_elsewhere() {
        assert_eq!(sign("python/tests/test_version.py"), "#");
        assert_eq!(sign("src/lib.rs"), "//");
        assert_eq!(sign("Makefile"), "//");
    }
}
