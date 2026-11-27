// SPDX-License-Identifier: MIT OR Apache-2.0
//! The commands of `gh` that merge a pull request, approve one or dismiss a
//! review by hand: a change reaches `main` by `cargo xtask land` alone, and
//! an approval and a dismissal are a person's.
//!
//! | Refused | The command lines |
//! |---|---|
//! | a merge | `gh pr merge`, at once or armed with `--auto`, in every form but the two below; `gh api` with a write to a path that ends in `pulls/<n>/merge` or `pulls/<n>/merge-async`; `gh api graphql` with a query that names `mergePullRequest`, `enablePullRequestAutoMerge` or `enqueuePullRequest` |
//! | an approval | `gh pr review` with `--approve` or `-a`; `gh api` with a write to a path that ends in `pulls/<n>/reviews` or `pulls/<n>/reviews/<id>/events` and an `event` of `APPROVE`; `gh api graphql` with a query that names `addPullRequestReview` or `submitPullRequestReview` and holds the word `APPROVE` |
//! | a dismissal | `gh api` with a write to a path that ends in `pulls/<n>/reviews/<id>/dismissals`; `gh api graphql` with a query that names `dismissPullRequestReview` |
//!
//! `gh pr merge` goes ahead in two forms alone: with `--disable-auto`, which
//! turns an armed merge off, and with `--help` or `-h`; beside one of them
//! it may hold `--repo` or `-R` with a value and one word that names the
//! pull request, and nothing else ([`stands_down`]). Every other form is
//! refused, so that no option of the command needs a reading to be safe.
//!
//! The words of a command may stand anywhere after `gh`, between options,
//! and the guard cannot tell whether the word after an option is that
//! option's value before it knows the command. So it looks for a command
//! wherever its words may stand ([`names`]), and refuses a line that way
//! even where `gh` itself would not run it. An option is then read by its
//! name, long or short, as the help of `gh` gives it, with its value after
//! `=`, as the next word, or as the rest of a cluster of short options
//! ([`read`]).
//!
//! What goes ahead: a review that comments or asks for changes, every
//! read, and each other command of `gh`. [`api`] says what of `gh api` is
//! not read.

mod api;

use crate::hook::shell::Refusal;

/// The options of `gh pr merge` that take the next word as their value,
/// among those that the two forms that go ahead may hold.
const NAMED_REPOSITORY: [&str; 2] = ["-R", "--repo"];

/// The options with which `gh pr merge` only prints its help.
const HELP: [&str; 2] = ["--help", "-h"];

/// The option with which `gh pr merge` turns an armed merge off.
const DISARMS: &str = "--disable-auto";

/// The options of `gh pr review` that take the next word as their value.
const REVIEW_VALUED: [&str; 6] = ["-b", "--body", "-F", "--body-file", "-R", "--repo"];

/// The options of `gh pr review` that approve.
const APPROVES: [&str; 2] = ["--approve", "-a"];

/// Holds the words of a command of `gh`, read as its options and the rest.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Read<'a> {
    /// Each option by its name, `--approve` or `-a`, with its value where
    /// it is given one after `=` or takes one.
    pub(super) options: Vec<(String, Option<&'a str>)>,
    /// The words that are no option and no option's value, the words of
    /// the command itself among them.
    pub(super) rest: Vec<&'a str>,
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

/// Judges a command of `gh`: the words after `gh`, and what the command is
/// fed on standard input.
pub(super) fn judge(rest: &[&str], fed: &[String]) -> Option<Refusal> {
    if names(rest, &["pr", "merge"]) && !stands_down(rest) {
        return Some(Refusal::MergedByHand);
    }
    if names(rest, &["pr", "review"]) && read(rest, &REVIEW_VALUED).holds(&APPROVES) {
        return Some(Refusal::ApprovedByHand);
    }
    if names(rest, &["api"]) {
        return api::judge(rest, fed);
    }
    None
}

/// Whether the word is an option: it opens with a dash.
fn is_option(word: &str) -> bool {
    word.starts_with('-')
}

/// Whether `words` may name the command `path`, word after word: each word
/// of the path stands where the next word of a command may, which is the
/// first word that is no option, or, where that word follows an option
/// and so may be its value, a later one on the same terms.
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

/// Returns `words` read as options and the rest, `valued` being the options
/// that take the next word as their value. An option that `valued` does
/// not list takes none. After `--`, every word is of the rest.
pub(super) fn read<'a>(words: &[&'a str], valued: &[&str]) -> Read<'a> {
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
            let value = match given {
                None if valued.contains(&name.as_str()) => words.next(),
                given => given,
            };
            found.options.push((name, value));
        } else if is_option(word) {
            for (at, letter) in word.char_indices().skip(1) {
                let name = format!("-{letter}");
                let after = word.get(at + letter.len_utf8()..).unwrap_or_default();
                let takes = valued.contains(&name.as_str());
                let value = match after.strip_prefix('=') {
                    Some(given) => Some(given),
                    None if takes && after.is_empty() => words.next(),
                    None if takes => Some(after),
                    None => None,
                };
                found.options.push((name, value));
                if takes || after.starts_with('=') {
                    break;
                }
            }
        } else {
            found.rest.push(word);
        }
    }
    found
}

/// Whether the words after `gh`, which name `pr merge`, merge nothing: they
/// turn an armed merge off or print the command's help, and hold nothing
/// beside that but `--repo` or `-R` with a value and one word more than
/// the command's own two.
fn stands_down(words: &[&str]) -> bool {
    let read = read(words, &NAMED_REPOSITORY);
    let known = read.options.iter().all(|(name, value)| {
        if NAMED_REPOSITORY.contains(&name.as_str()) {
            value.is_some()
        } else {
            value.is_none() && (name == DISARMS || HELP.contains(&name.as_str()))
        }
    });
    let stands = read.holds(&[DISARMS]) || read.holds(&HELP);
    known && stands && read.rest.len() <= 3
}
