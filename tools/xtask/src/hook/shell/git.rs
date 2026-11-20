// SPDX-License-Identifier: MIT OR Apache-2.0
//! The git commands that skip git's hooks, move them away, give git a
//! configuration or an alias on the line, write to `main` or force a push.
//!
//! A long option is read as git reads it: by its name, or by a prefix of it.
//! Where a prefix could be two options git refuses the command itself, so
//! reading it as either one refuses nothing that would have run otherwise.

use crate::hook::shell::{HOOKS, Refusal, abbreviates, includes};

/// The options before git's command that take the next word as their value.
const BEFORE: [&str; 6] = [
    "-C",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--attr-source",
    "--super-prefix",
];

/// The commands that take `--no-verify`, beside `commit` and `push`.
const VERIFIED: [&str; 4] = ["merge", "pull", "rebase", "am"];

/// The options of those commands that take the next word as their value.
const MERGE_VALUES: [&str; 8] = [
    "-m",
    "-F",
    "-s",
    "-X",
    "--message",
    "--file",
    "--strategy",
    "--strategy-option",
];

/// Judges a git command: the words after `git`.
pub(super) fn judge(rest: &[&str], branch: Option<&str>) -> Option<Refusal> {
    let mut words = rest.iter().copied();
    let mut command = None;
    while let Some(word) = words.next() {
        match word {
            "-c" | "--config-env" => {
                if let Some(refusal) = words.next().and_then(configured) {
                    return Some(refusal);
                }
            }
            option if BEFORE.contains(&option) => {
                words.next();
            }
            option if option.starts_with('-') => {
                let given = option.strip_prefix("--config-env=");
                if let Some(refusal) = given.and_then(configured) {
                    return Some(refusal);
                }
            }
            other => {
                command = Some(other);
                break;
            }
        }
    }
    let rest: Vec<&str> = words.collect();
    match command? {
        "commit" => commit(&rest),
        "push" | "send-pack" => push(&rest, branch),
        "config" => config(&rest),
        other if VERIFIED.contains(&other) => {
            let options = options(&rest, &MERGE_VALUES);
            if options.iter().copied().any(skips) {
                Some(Refusal::SkippedHook("--no-verify".to_owned()))
            } else if other == "am"
                && options
                    .iter()
                    .any(|word| short(word).is_some_and(|cluster| cluster.contains('n')))
            {
                Some(Refusal::SkippedHook("-n".to_owned()))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Returns the refusal that a key given to git on the line earns, alone or
/// before `=`: `core.hooksPath`, a file of configuration that git includes,
/// or an alias.
fn configured(given: &str) -> Option<Refusal> {
    let key = given.split_once('=').map_or(given, |(key, _)| key);
    let key = key.to_ascii_lowercase();
    if names_hooks(given) {
        Some(Refusal::MovedHooks)
    } else if includes(&key) {
        Some(Refusal::OwnConfig(given.to_owned()))
    } else if key.starts_with("alias.") {
        Some(Refusal::Aliased(given.to_owned()))
    } else {
        None
    }
}

/// Whether the text names the key `core.hooksPath`, which git reads in any
/// case, alone or before `=`.
fn names_hooks(text: &str) -> bool {
    let key = text.split_once('=').map_or(text, |(key, _)| key);
    key.eq_ignore_ascii_case("core.hookspath")
}

/// Whether the word is `--no-verify`, or a prefix of it that no other option
/// of these commands shares.
fn skips(word: &str) -> bool {
    abbreviates(word, "--no-verify", "--no-v".len())
}

/// The words before `--` that are no value of one of `valued`, the short
/// options that take the next word.
fn options<'a>(rest: &[&'a str], valued: &[&str]) -> Vec<&'a str> {
    let mut kept = Vec::new();
    let mut words = rest.iter().copied().take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        kept.push(word);
        if valued.contains(&word) {
            words.next();
        }
    }
    kept
}

/// The long options of `git commit` that take the next word as their value.
const COMMIT_VALUES: [&str; 12] = [
    "--author",
    "--cleanup",
    "--date",
    "--file",
    "--fixup",
    "--message",
    "--pathspec-from-file",
    "--reedit-message",
    "--reuse-message",
    "--squash",
    "--template",
    "--trailer",
];

/// Whether the word is one of `valued`, or a prefix of one, written without
/// its value: the next word is then the value.
fn takes_next(word: &str, valued: &[&str]) -> bool {
    !word.contains('=') && valued.iter().any(|option| abbreviates(word, option, 3))
}

/// Judges `git commit`: `--no-verify`, or `-n` alone or among other short
/// options, skips the hooks. The value of an option is no option, and what
/// follows `--` names files.
fn commit(rest: &[&str]) -> Option<Refusal> {
    let mut words = rest.iter().copied().take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        if skips(word) {
            return Some(Refusal::SkippedHook("--no-verify".to_owned()));
        }
        if takes_next(word, &COMMIT_VALUES) {
            words.next();
        } else if let Some(cluster) = short(word) {
            // After one of these letters, the rest of the word is its value;
            // when nothing follows it, the next word is.
            let (flags, value) =
                cluster
                    .find(['m', 'F', 'C', 'c', 't', 'S', 'u'])
                    .map_or((cluster, None), |at| {
                        let (flags, value) = cluster.split_at(at);
                        (flags, Some(value))
                    });
            if flags.contains('n') {
                return Some(Refusal::SkippedHook("-n".to_owned()));
            }
            if value.is_some_and(|value| value.len() == 1 && !value.starts_with(['S', 'u'])) {
                words.next();
            }
        }
    }
    None
}

/// The letters of a word of short options, such as `anm` of `-anm`.
fn short(word: &str) -> Option<&str> {
    word.strip_prefix('-')
        .filter(|cluster| !cluster.is_empty() && !cluster.starts_with('-'))
}

/// The long options of `git push` that take the next word as their value.
const PUSH_VALUES: [&str; 4] = ["--push-option", "--repo", "--receive-pack", "--exec"];

/// The long options of `git push` that force it.
const FORCES: [&str; 4] = [
    "--force",
    "--force-with-lease",
    "--force-if-includes",
    "--mirror",
];

/// Holds what the words of `git push` ask for.
#[derive(Default)]
struct Push<'a> {
    /// The remote, then each branch or pattern named.
    named: Vec<&'a str>,
    /// Whether every branch is pushed: `--all` or `--branches`.
    every_branch: bool,
    /// Whether the tags are pushed: `--tags`, which pushes no branch that
    /// is not named.
    tags: bool,
}

/// Judges `git push`: a skipped hook, a forced push, then a push to `main`.
fn push(rest: &[&str], branch: Option<&str>) -> Option<Refusal> {
    let mut asked = Push::default();
    let mut words = rest.iter().copied();
    while let Some(word) = words.next() {
        if word == "--" {
            asked.named.extend(words.by_ref());
        } else if skips(word) {
            return Some(Refusal::SkippedHook("--no-verify".to_owned()));
        } else if FORCES.iter().any(|option| abbreviates(word, option, 3)) {
            let written = word.split_once('=').map_or(word, |(written, _)| written);
            return Some(Refusal::ForcedPush(written.to_owned()));
        } else if abbreviates(word, "--all", 3) || abbreviates(word, "--branches", 3) {
            asked.every_branch = true;
        } else if abbreviates(word, "--tags", 4) {
            asked.tags = true;
        } else if takes_next(word, &PUSH_VALUES) {
            words.next();
        } else if let Some(cluster) = short(word) {
            let flags = cluster.split('o').next().unwrap_or(cluster);
            if flags.contains('f') {
                return Some(Refusal::ForcedPush("-f".to_owned()));
            }
            if flags.len() < cluster.len() && cluster.ends_with('o') {
                words.next();
            }
        } else if !word.starts_with('-') {
            asked.named.push(word);
        }
    }
    destination(&asked, branch)
}

/// Judges where a push writes, once no word of it forces it.
fn destination(asked: &Push, branch: Option<&str>) -> Option<Refusal> {
    let branches = asked.named.get(1..).unwrap_or_default();
    if let Some(forced) = branches.iter().find(|named| named.starts_with('+')) {
        return Some(Refusal::ForcedPush((*forced).to_owned()));
    }
    if asked.every_branch || branches.iter().any(|named| holds_main(written(named))) {
        return Some(Refusal::PushToMain);
    }
    let checked_out = (branches.is_empty() && !asked.tags)
        || branches
            .iter()
            .any(|named| matches!(written(named), "HEAD" | "@"));
    if !checked_out {
        return None;
    }
    match branch {
        Some("main") => Some(Refusal::PushToMain),
        Some(_) => None,
        None => Some(Refusal::PushUnnamed),
    }
}

/// The branch that a word of `git push` writes to: what follows its last
/// `:`, else the word itself, without `refs/heads/` or `heads/`.
fn written(named: &str) -> &str {
    let to = named.rsplit(':').next().unwrap_or(named);
    let to = to.strip_prefix("refs/").unwrap_or(to);
    to.strip_prefix("heads/").unwrap_or(to)
}

/// Whether a destination is `main`, or a pattern with one `*` that holds it.
fn holds_main(to: &str) -> bool {
    match to.split_once('*') {
        None => to == "main",
        Some((before, after)) => {
            "main".len() >= before.len() + after.len()
                && "main".starts_with(before)
                && "main".ends_with(after)
        }
    }
}

/// Judges `git config`: setting `core.hooksPath` to anything but [`HOOKS`],
/// or unsetting it, moves the hooks. Reading it does not.
fn config(rest: &[&str]) -> Option<Refusal> {
    let at = rest.iter().position(|word| names_hooks(word))?;
    let unsets = rest
        .iter()
        .any(|word| matches!(*word, "--unset" | "--unset-all" | "unset"));
    let value = rest
        .get(at + 1..)
        .unwrap_or_default()
        .iter()
        .find(|word| !word.starts_with('-'));
    let inline = rest
        .get(at)
        .and_then(|word| word.split_once('='))
        .map(|(_, value)| value);
    let moved = value.copied().or(inline).is_some_and(|value| {
        let folder = value.strip_prefix("./").unwrap_or(value);
        folder.strip_suffix('/').unwrap_or(folder) != HOOKS
    });
    (unsets || moved).then_some(Refusal::MovedHooks)
}
