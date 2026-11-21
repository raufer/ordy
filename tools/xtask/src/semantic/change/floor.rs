// SPDX-License-Identifier: MIT OR Apache-2.0
//! A floor under what perch read of a file's tests.
//!
//! perch reads no unit inside the call of a macro: a test that
//! `proptest!` wraps, or that a `macro_rules!` makes, is judged by no
//! rule, and a rule of tests cannot fail on reading none, since a covered
//! file may hold none. So the run counts, in the file's own text, the
//! lines that open a test ([`opens`]), and where a rule of tests or of
//! methods read fewer units than that, a note names the file with both
//! counts ([`note`]). The note changes no exit: such a test is held by
//! review.
//!
//! The count is a floor made from the text, line by line, in the safe
//! direction: a line of a string that reads as one counts too, and only
//! adds a note. The reader of syntax gives the true count in its place.

use std::path::Path;

use crate::semantic::ask::{Put, Question};
use crate::semantic::perch::Ruled;
use crate::semantic::rules::Each;

/// Returns how many lines of `text`, the text of the file at `path`, open
/// a test: in Python, a line that opens `def test_` or `async def test_`;
/// in any other file, a line that opens an attribute whose path ends in
/// `test`, or a `cfg_attr` that gives one.
#[must_use]
pub fn opens(path: &str, text: &str) -> u32 {
    let python = Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "py");
    let count = text
        .lines()
        .map(str::trim_start)
        .filter(|line| {
            if python {
                line.starts_with("def test_") || line.starts_with("async def test_")
            } else {
                line.strip_prefix("#[").is_some_and(attributed)
            }
        })
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Whether `attribute`, what follows `#[` on its line, makes a test: its
/// path ends in `test`, or it is a `cfg_attr` one of whose attributes, the
/// arguments after its first, has such a path.
fn attributed(attribute: &str) -> bool {
    let path = |text: &str| -> bool {
        let named = text.trim_start().split(['(', ')', ']', ' ', '=']).next();
        named.is_some_and(|named| named.rsplit("::").next() == Some("test"))
    };
    match attribute.strip_prefix("cfg_attr(") {
        Some(arguments) => arguments.split(',').skip(1).any(path),
        None => path(attribute),
    }
}

/// Returns the note of a file whose text opens more tests than perch read
/// units of it under a rule of tests or of methods: `ruled` is what the
/// rule of `put` was answered for `question`. `None` for a rule of whole
/// files, and where perch read as many units as the text opens tests.
#[must_use]
pub fn note(question: &Question<'_>, put: &Put<'_>, ruled: &Ruled) -> Option<String> {
    let opens = opens(&question.path, &question.text);
    (put.rule.each != Each::File && opens > ruled.read).then(|| {
        format!(
            "`{}` holds {opens} line(s) that open a test, and perch read {} unit(s) of it under `{}`: the rest are judged by no rule. A test that a macro makes is not read, and is held by review.",
            question.path, ruled.read, put.rule.id
        )
    })
}

#[cfg(test)]
mod tests {
    use super::opens;

    /// Each line that opens a test is counted, in Rust and in Python.
    ///
    /// Scenario: a Rust text holds five lines that open a test: `#[test]`,
    /// the same four spaces in, `#[tokio::test]`, `#[rstest::test(flavor)]`
    /// and a `cfg_attr` that gives `test` after its condition; and four
    /// lines that do not: an attribute whose path only opens like `test`, a
    /// `cfg_attr` whose condition alone is `test`, `#[test]` in a comment,
    /// and a function named for a test. A Python text holds two: a `def`
    /// and an `async def` that open `test_`, the second inside a class; and
    /// two that do not: a helper, and a `def` in a comment.
    ///
    /// Expected behavior:
    /// - the Rust text counts 5;
    /// - the Python text counts 2;
    /// - the Rust text read as a Python file counts 0, and the Python text
    ///   read as a Rust file counts 0: each language has its own lines.
    #[test]
    fn each_line_that_opens_a_test_is_counted_in_rust_and_in_python() {
        let rust = "#[test]\nfn a() {}\nmod m {\n    #[test]\n    fn b() {}\n}\n#[tokio::test]\nasync fn c() {}\n#[rstest::test(flavor)]\nfn d() {}\n#[cfg_attr(feature = \"slow\", test)]\nfn e() {}\n#[testing]\nfn f() {}\n#[cfg_attr(test, allow(dead_code))]\nfn g() {}\n// #[test]\nfn test_h() {}\n";
        let python = "def test_a() -> None:\n    pass\n\nclass TestB:\n    async def test_b(self) -> None:\n        pass\n\ndef helper_test_c() -> None:\n    pass\n# def test_d() -> None:\n";

        assert_eq!(opens("crates/a/src/lib.rs", rust), 5);
        assert_eq!(opens("python/tests/test_a.py", python), 2);
        assert_eq!(opens("python/tests/test_a.py", rust), 0);
        assert_eq!(opens("crates/a/src/lib.rs", python), 0);
    }
}
