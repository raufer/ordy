// SPDX-License-Identifier: MIT OR Apache-2.0
//! The test that decides whether a command line is judged at all, made on
//! its text with no reading of its grammar, so that the shim can make the
//! same test in `sh` before it starts this program.
//!
//! The text is taken plain: a backslash before a line feed joins the two
//! lines, and every other backslash and every quote is taken off. It is then
//! cut into words at [`BLANKS`] and at [`BREAKS`]. A program ([`PROGRAMS`]) is
//! named by a word alone or as the last part of a path, in any case of
//! letters. The line is judged when its words hold all that one refusal
//! needs:
//!
//! - `git` and `push`;
//! - `git` and a word that opens with `--no-v`;
//! - `git`, `commit` and a short option with an `n`: one dash, then letters
//!   with an `n` among them;
//! - `cargo` and one of `test`, `t` and `nextest`;
//! - `cargo` or `xtask`, with `verify` and `--all`;
//!
//! or when the text names `hookspath`, in any case of letters. So a line
//! that holds `-n` for another program, as `tail -n 20` does, or `test` in
//! the message of a commit, is not judged.

/// The blanks at which the plain text is cut into words.
pub const BLANKS: [char; 4] = [' ', '\t', '\n', '\r'];

/// The other characters at which it is cut.
pub const BREAKS: [char; 13] = [
    ';', '|', '&', '(', ')', '{', '}', '`', '<', '>', ',', ':', '$',
];

/// The programs that a judged line names.
pub const PROGRAMS: [&str; 3] = ["git", "cargo", "xtask"];

/// Whether `word` is a short option with an `n` among its letters, as `-n`
/// and `-an` are.
fn short_with_n(word: &str) -> bool {
    word.starts_with('-') && !word.starts_with("--") && word.contains('n')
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
    let words: Vec<&str> = plain
        .split(|character| BLANKS.contains(&character) || BREAKS.contains(&character))
        .collect();
    let names = |program: &str| {
        words.iter().any(|word| {
            let last = word.rsplit('/').next().unwrap_or(word);
            last.eq_ignore_ascii_case(program)
        })
    };
    let holds = |wanted: &str| words.contains(&wanted);
    let [git, cargo, xtask] = PROGRAMS.map(names);
    let skips = words.iter().any(|word| word.starts_with("--no-v"))
        || (holds("commit") && words.iter().any(|word| short_with_n(word)));
    (git && (holds("push") || skips))
        || (cargo && (holds("test") || holds("t") || holds("nextest")))
        || ((cargo || xtask) && holds("verify") && holds("--all"))
}
