// SPDX-License-Identifier: MIT OR Apache-2.0
//! The test that decides whether a command line is judged at all, made on
//! its text with no reading of its grammar, so that the shim can make the
//! same test in `sh` before it starts this program.
//!
//! The text is taken plain: a backslash before a line feed joins the two
//! lines, and every other backslash and every quote is taken off. It is then
//! cut into words at [`BLANKS`] and at [`BREAKS`]. The line is judged when one
//! word names a program ([`PROGRAMS`], alone or as the last part of a path,
//! in any case of letters) and the words hold what a refusal needs: one
//! word of [`needed`], or `verify` and `--all` together; or when the text
//! names `hookspath`, in any case of letters.

/// The blanks at which the plain text is cut into words.
pub const BLANKS: [char; 4] = [' ', '\t', '\n', '\r'];

/// The other characters at which it is cut.
pub const BREAKS: [char; 13] = [
    ';', '|', '&', '(', ')', '{', '}', '`', '<', '>', ',', ':', '$',
];

/// The programs that a judged line names.
pub const PROGRAMS: [&str; 3] = ["git", "cargo", "xtask"];

/// Returns whether `word` alone is one that a refusal needs: `push`; `test`,
/// `t` and `nextest`; a word that opens with `--no-v`; or one dash and then
/// letters with an `n` among them.
#[must_use]
pub fn needed(word: &str) -> bool {
    matches!(word, "push" | "test" | "t" | "nextest")
        || word.starts_with("--no-v")
        || (word.starts_with('-') && !word.starts_with("--") && word.contains('n'))
}

/// Returns whether `text` is judged: the test that the shim makes on the
/// harness's input before it starts this program, so that a command the
/// guard would pass starts none.
#[must_use]
pub fn judged(text: &str) -> bool {
    if text.to_ascii_lowercase().contains("hookspath") {
        return true;
    }
    let plain: String = text
        .replace("\\\n", "")
        .chars()
        .filter(|character| !matches!(character, '\\' | '\'' | '"'))
        .collect();
    let (mut names, mut needs, mut verify, mut all) = (false, false, false, false);
    for word in plain.split(|character| BLANKS.contains(&character) || BREAKS.contains(&character))
    {
        let last = word.rsplit('/').next().unwrap_or(word).to_ascii_lowercase();
        names = names || PROGRAMS.contains(&last.as_str());
        needs = needs || needed(word);
        verify = verify || word == "verify";
        all = all || word == "--all";
    }
    names && (needs || (verify && all))
}
