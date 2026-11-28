// SPDX-License-Identifier: MIT OR Apache-2.0
//! The test that decides whether a command line is judged at all, made on
//! its text with no reading of its grammar, so that the shim can make the
//! same test in `sh` before it starts this program.
//!
//! The text is taken plain: a backslash before a line feed joins the two
//! lines, every other backslash is taken off, then every quote, and with it
//! the `$` that opens `$'…'` or `$"…"`. It is then cut into words at
//! [`BLANKS`] and at [`BREAKS`]. A program ([`PROGRAMS`]) is named by a word
//! alone or as the last part of a path, in any case of letters; `git-push`
//! names git and its command, and `cargo-nextest` names cargo. The line is
//! judged when its words hold all that one refusal needs:
//!
//! - `git` and `push` or `send-pack`;
//! - `git` and a word that opens with `--no-v`;
//! - `git`, `commit` or `am`, and a short option with an `n`: one dash, then
//!   letters with an `n` among them;
//! - `git` and a word that holds `alias.`, `include.` or `includeif.`;
//! - `cargo` and one of `test`, `t`, `nextest` and `llvm-cov`;
//! - `cargo` or `xtask`, with `verify` and `--all`;
//! - `gh` and one of `merge`, `review` and `api`;
//!
//! or when a word holds `hookspath`, in any case of letters, or
//! `GIT_CONFIG_GLOBAL` or `GIT_CONFIG_SYSTEM`. So a line that holds `-n` for
//! another program, as `tail -n 20` does, or `test` in the message of a
//! commit, is not judged.

/// The blanks at which the plain text is cut into words.
pub const BLANKS: [char; 4] = [' ', '\t', '\n', '\r'];

/// The other characters at which it is cut.
pub const BREAKS: [char; 13] = [
    ';', '|', '&', '(', ')', '{', '}', '`', '<', '>', ',', ':', '$',
];

/// The programs that a judged line names.
pub const PROGRAMS: [&str; 4] = ["git", "cargo", "xtask", "gh"];

/// Whether `word` is a short option with an `n` among its letters, as `-n`
/// and `-an` are.
fn short_with_n(word: &str) -> bool {
    word.starts_with('-') && !word.starts_with("--") && word.contains('n')
}

/// Returns `text` plain: its joined lines joined, and no backslash, no
/// quote, and no `$` before a quote left in it.
#[must_use]
pub fn plain(text: &str) -> String {
    let unslashed: String = text
        .replace("\\\n", "")
        .chars()
        .filter(|character| *character != '\\')
        .collect();
    unslashed
        .replace("$'", "")
        .replace("$\"", "")
        .chars()
        .filter(|character| !matches!(character, '\'' | '"'))
        .collect()
}

/// Returns whether `text` is judged: the test that the shim makes before it
/// starts this program, on the command of a call, so that a command the
/// guard would pass starts none. A call whose command the shim cannot tell
/// starts the program untested.
#[must_use]
pub fn judged(text: &str) -> bool {
    let taken = plain(text);
    let words: Vec<&str> = taken
        .split(|character| BLANKS.contains(&character) || BREAKS.contains(&character))
        .collect();
    let lasts: Vec<String> = words
        .iter()
        .map(|word| word.rsplit('/').next().unwrap_or(word).to_ascii_lowercase())
        .collect();
    let names = |program: &str| lasts.iter().any(|last| last == program);
    let owns = |command: &str| {
        lasts
            .iter()
            .any(|last| last.strip_prefix("git-") == Some(command))
    };
    let holds = |wanted: &str| words.contains(&wanted);
    let says = |part: &str| {
        words
            .iter()
            .any(|word| word.to_ascii_lowercase().contains(part))
    };
    if says("hookspath")
        || words
            .iter()
            .any(|word| word.contains("GIT_CONFIG_GLOBAL") || word.contains("GIT_CONFIG_SYSTEM"))
    {
        return true;
    }
    let [git, cargo, xtask, gh] = PROGRAMS.map(names);
    let git = git || lasts.iter().any(|last| last.starts_with("git-"));
    let cargo = cargo || names("cargo-nextest");
    let pushes = holds("push") || holds("send-pack") || owns("push") || owns("send-pack");
    let commits = holds("commit") || holds("am") || owns("commit") || owns("am");
    let skips = words.iter().any(|word| word.starts_with("--no-v"))
        || (commits && words.iter().any(|word| short_with_n(word)));
    let configured = says("alias.") || says("include.") || says("includeif.");
    (git && (pushes || skips || configured))
        || (cargo && (holds("test") || holds("t") || holds("nextest") || holds("llvm-cov")))
        || ((cargo || xtask) && holds("verify") && holds("--all"))
        || (gh && (holds("merge") || holds("review") || holds("api")))
}
