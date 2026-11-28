// SPDX-License-Identifier: MIT OR Apache-2.0
//! The commands of `gh` that merge a pull request, approve one or dismiss a
//! review by hand: a change reaches `main` by `cargo xtask land` alone, and
//! an approval and a dismissal are a person's.
//!
//! | Refused | The command lines |
//! |---|---|
//! | a merge | `gh pr merge`, at once or armed with `--auto`, unless it turns an armed merge off or prints its help; `gh api` with a write to a path that ends in `pulls/<n>/merge` or `pulls/<n>/merge-async`; `gh api graphql` with a query that names `mergePullRequest`, `enablePullRequestAutoMerge` or `enqueuePullRequest` |
//! | an approval | `gh pr review` with `--approve` or `-a`; `gh api` with a write to a path that ends in `pulls/<n>/reviews` or `pulls/<n>/reviews/<id>/events` and an `event` of `APPROVE`, in a field, in the body or in the path's own query part; `gh api graphql` with a query that names `addPullRequestReview` or `submitPullRequestReview` and gives the event `APPROVE` |
//! | a dismissal | `gh api` with a write to a path that ends in `pulls/<n>/reviews/<id>/dismissals`; `gh api graphql` with a query that names `dismissPullRequestReview`, or that names one of the two mutations of a review and gives the event `DISMISS` |
//! | a call that the guard cannot read | one of these three commands with an option that the guard cannot place, with a word beside the one pull request or the one path, or with a query or a body that the line names and does not hold, or that is more than the calls of one line are given to read, where the call could be one of the three above |
//!
//! The guard reads a call of `gh` that names one of three commands, `pr
//! merge`, `pr review` and `api`, and of such a call it refuses what it
//! cannot read: within those words it is no reader that passes what it
//! does not know. Every other command of `gh` goes ahead unread.
//!
//! `gh pr merge` goes ahead in two forms alone: with `--disable-auto`, which
//! the manual of `gh` says disables auto-merge, and with `--help` or `-h`;
//! beside one of them it may hold `--repo` or `-R` with a value and one
//! word that names the pull request ([`merge`]).
//!
//! The words of a command may stand anywhere after `gh`, between options,
//! and the guard cannot tell whether the word after an option is that
//! option's value before it knows the command. So it looks for a command
//! wherever its words may stand ([`names`]), and refuses a line that way
//! even where `gh` itself would not run it. An option is then read by its
//! name, long or short, as the manual of `gh` gives it, with its value
//! after `=`, as the next word, or as the rest of a cluster of short
//! options ([`read`]).
//!
//! [`api`] says how a path, a query and a body are read.

mod api;
mod document;
mod path;

use crate::hook::shell::Refusal;
use crate::hook::shell::feeds::Feeds;

/// Holds the options that the guard knows for one command of `gh`: those
/// that the manual of `gh` gives for it, and `-h`, which the guard reads
/// as `--help`.
pub(super) struct Options {
    /// Those that take no value.
    pub(super) flags: &'static [&'static str],
    /// Those that take one: after `=`, as the rest of a cluster of short
    /// options, or as the next word.
    pub(super) valued: &'static [&'static str],
}

/// The options with which `gh pr merge` merges nothing: `--disable-auto`,
/// which turns an armed merge off, the help, and the repository.
const STANDS_DOWN: Options = Options {
    flags: &["--disable-auto", "--help", "-h"],
    valued: &["-R", "--repo"],
};

/// The options of `gh pr merge` with one of which it merges nothing.
const STANDS: [&str; 3] = ["--disable-auto", "--help", "-h"];

/// The options of `gh pr review`, beside the two that approve.
const REVIEW: Options = Options {
    flags: &["-c", "--comment", "-r", "--request-changes", "--help", "-h"],
    valued: &["-b", "--body", "-F", "--body-file", "-R", "--repo"],
};

/// The options of `gh pr review` that approve.
const APPROVES: [&str; 2] = ["--approve", "-a"];

/// How many words that are no option a command of two words holds at most:
/// its own two, and the pull request.
const WORDS: usize = 3;

/// Holds the words of a command of `gh`, read as its options and the rest.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Read<'a> {
    /// Each option by its name, `--approve` or `-a`, with its value where
    /// it is given one after `=` or takes one.
    pub(super) options: Vec<(String, Option<&'a str>)>,
    /// The words that are no option and no option's value, the words of
    /// the command itself among them.
    pub(super) rest: Vec<&'a str>,
    /// Whether an option stands among the words that the guard cannot
    /// place: one that the table does not hold, one that takes a value and
    /// has none, or one that takes none and is given one.
    pub(super) unplaced: bool,
}

impl<'a> Read<'a> {
    /// Returns each value that an option of `names` was given, in order.
    pub(super) fn values(&self, names: &[&str]) -> Vec<&'a str> {
        self.options
            .iter()
            .filter(|(name, _)| names.contains(&name.as_str()))
            .filter_map(|(_, value)| *value)
            .collect()
    }

    /// Whether an option of `names` stands among the words.
    pub(super) fn holds(&self, names: &[&str]) -> bool {
        self.options
            .iter()
            .any(|(name, _)| names.contains(&name.as_str()))
    }
}

/// Judges a call of `gh`: the words after `gh`, and what the lines in hand
/// feed on standard input.
pub(super) fn judge(rest: &[&str], fed: &Feeds) -> Option<Refusal> {
    let merged = names(rest, &["pr", "merge"]).then(|| merge(rest));
    let reviewed = names(rest, &["pr", "review"]).then(|| review(rest));
    merged
        .flatten()
        .or(reviewed.flatten())
        .or_else(|| names(rest, &["api"]).then(|| api::judge(rest, fed))?)
}

/// Whether the word is an option: it opens with a dash.
fn is_option(word: &str) -> bool {
    word.starts_with('-')
}

/// Whether `words` may name the command `path`, word after word: each word
/// of the path stands where the next word of a command may, which is the
/// first word that is no option, or, where that word follows an option
/// and so may be its value, a later one on the same terms. A word that is
/// empty is passed over, as it is by the program that `gh` finds its
/// command with.
///
/// The rest of the path is looked for after the first place that holds the
/// path's word, and after the last place where a command's word may stand,
/// and after no place between: what follows a place between is a part of
/// what follows the first. So the words are read a number of times that
/// the path's length bounds, however many they are.
fn names(words: &[&str], path: &[&str]) -> bool {
    let Some((wanted, deeper)) = path.split_first() else {
        return true;
    };
    let mut value = false;
    let mut tried = false;
    for (at, word) in words.iter().enumerate() {
        if word.is_empty() {
            continue;
        }
        if is_option(word) {
            value = true;
            continue;
        }
        let last = !value;
        if word == wanted && (last || !tried) {
            if names(words.get(at + 1..).unwrap_or_default(), deeper) {
                return true;
            }
            tried = true;
        }
        if last {
            return false;
        }
        value = false;
    }
    false
}

/// Returns `words` read as the options of `known` and the rest. After
/// `--`, every word is of the rest.
pub(super) fn read<'a>(words: &[&'a str], known: &Options) -> Read<'a> {
    let mut found = Read::default();
    let mut words = words.iter().copied();
    while let Some(word) = words.next() {
        if word == "--" {
            found.rest.extend(words.by_ref());
        } else if let Some(long) = word.strip_prefix("--") {
            let (name, given) = match long.split_once('=') {
                Some((name, given)) => (format!("--{name}"), Some(given)),
                None => (word.to_owned(), None),
            };
            let takes = known.valued.contains(&name.as_str());
            let value = if takes {
                given.or_else(|| words.next())
            } else {
                given
            };
            let flag = known.flags.contains(&name.as_str()) && given.is_none();
            found.unplaced |= !(flag || takes && value.is_some());
            found.options.push((name, value));
        } else if is_option(word) {
            for (at, letter) in word.char_indices().skip(1) {
                let name = format!("-{letter}");
                let after = word.get(at + letter.len_utf8()..).unwrap_or_default();
                let takes = known.valued.contains(&name.as_str());
                let given = after.strip_prefix('=');
                let value = match given {
                    None if takes && after.is_empty() => words.next(),
                    None if takes => Some(after),
                    given => given,
                };
                let flag = known.flags.contains(&name.as_str()) && given.is_none();
                found.unplaced |= !(flag || takes && value.is_some());
                found.options.push((name, value));
                if takes || given.is_some() {
                    break;
                }
            }
            found.unplaced |= word.len() == 1;
        } else {
            found.rest.push(word);
        }
    }
    found
}

/// Judges the words after `gh` that name `pr merge`: a merge by hand,
/// unless they turn an armed merge off or print the command's help and
/// hold nothing beside that but the repository and one pull request; with
/// anything else beside it, the call is unread.
fn merge(words: &[&str]) -> Option<Refusal> {
    let read = read(words, &STANDS_DOWN);
    let stands = read
        .options
        .iter()
        .any(|(name, value)| value.is_none() && STANDS.contains(&name.as_str()));
    if !stands {
        Some(Refusal::MergedByHand)
    } else if read.unplaced {
        Some(Refusal::UnreadOption)
    } else {
        (read.rest.len() > WORDS).then_some(Refusal::UnreadWord)
    }
}

/// Judges the words after `gh` that name `pr review`: an approval by hand
/// where an approving option stands among them, and an unread call where
/// an option cannot be placed or a word stands beside the pull request.
fn review(words: &[&str]) -> Option<Refusal> {
    let read = read(words, &REVIEW);
    if read.holds(&APPROVES) {
        Some(Refusal::ApprovedByHand)
    } else if read.unplaced {
        Some(Refusal::UnreadOption)
    } else {
        (read.rest.len() > WORDS).then_some(Refusal::UnreadWord)
    }
}
