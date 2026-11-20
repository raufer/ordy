// SPDX-License-Identifier: MIT OR Apache-2.0
//! Git's hooks: skipped by an option, or moved away by `core.hooksPath`.

use super::{on_topic, skipped};
use crate::hook::shell::Refusal;

/// The lines that skip git's hooks, each with the option that is named.
pub(super) const SKIPPED: [(&str, &str); 21] = [
    ("git commit --no-verify -m x", "--no-verify"),
    ("git commit --no-verif -m x", "--no-verify"),
    ("git commit --no-v", "--no-verify"),
    ("git push --no-verify origin topic", "--no-verify"),
    ("git push --no-verif origin topic", "--no-verify"),
    ("git merge --no-verify topic", "--no-verify"),
    ("git pull --no-verify", "--no-verify"),
    ("git rebase --no-verify main", "--no-verify"),
    ("git am --no-verify a.patch", "--no-verify"),
    ("git merge -m note --no-verify topic", "--no-verify"),
    ("git commit -n -m x", "-n"),
    ("git commit -m x -n", "-n"),
    ("git commit -anm x", "-n"),
    ("git commit -mfix -n", "-n"),
    ("git commit --message=fix -n", "-n"),
    ("git -C /r commit -n", "-n"),
    ("git --attr-source HEAD commit -n", "-n"),
    ("git am -n a.patch", "-n"),
    ("git am -3n a.patch", "-n"),
    ("git-commit -n -m x", "-n"),
    (
        "/usr/lib/git-core/git-am --no-verify a.patch",
        "--no-verify",
    ),
];

/// The lines that move git's hooks away.
pub(super) const MOVED: [&str; 18] = [
    "git -c core.hooksPath=/dev/null commit -m x",
    "git -c CORE.HOOKSPATH=/dev/null commit -m x",
    "git --config-env=core.hooksPath=EMPTY commit",
    "git --config-env core.hooksPath=EMPTY commit",
    "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/x git commit",
    "env GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/x git commit",
    "GIT_CONFIG_KEY_0=core.hooksPath",
    "export GIT_CONFIG_PARAMETERS=\"'core.hookspath'='/x'\"",
    "declare -x GIT_CONFIG_KEY_0=core.hooksPath",
    "typeset -x GIT_CONFIG_KEY_0=core.hooksPath",
    "readonly GIT_CONFIG_KEY_0=core.hooksPath",
    "git config core.hooksPath /dev/null",
    "git config --local core.hookspath .git/none",
    "git config set core.hooksPath x",
    "git config core.hooksPath=/elsewhere",
    "git config --unset core.hooksPath",
    "git config --unset-all core.hooksPath",
    "git config unset core.hooksPath",
];

/// The lines that give git an alias or a configuration on the line, each
/// with the word that is named.
pub(super) const ALIASED: [(&str, &str); 4] = [
    ("git -c alias.p=push p -f", "alias.p=push"),
    ("git -c ALIAS.p=push p", "ALIAS.p=push"),
    ("git --config-env=alias.p=P p", "alias.p=P"),
    (
        "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=alias.p GIT_CONFIG_VALUE_0=push git p -f",
        "GIT_CONFIG_KEY_0",
    ),
];

/// The lines that give git a configuration that the guard does not read,
/// each with the word that is named.
pub(super) const CONFIGURED: [(&str, &str); 9] = [
    (
        "git -c include.path=/tmp/cfg commit -m x",
        "include.path=/tmp/cfg",
    ),
    (
        "git --config-env include.path=CFG commit",
        "include.path=CFG",
    ),
    (
        "git --config-env=Include.Path=CFG commit",
        "Include.Path=CFG",
    ),
    (
        "git -c includeIf.onbranch:x.path=/tmp/cfg commit",
        "includeIf.onbranch:x.path=/tmp/cfg",
    ),
    (
        "GIT_CONFIG_GLOBAL=/tmp/cfg git commit -m x",
        "GIT_CONFIG_GLOBAL",
    ),
    (
        "GIT_CONFIG_SYSTEM=/tmp/cfg git commit -m x",
        "GIT_CONFIG_SYSTEM",
    ),
    (
        "env GIT_CONFIG_GLOBAL=/tmp/cfg git status",
        "GIT_CONFIG_GLOBAL",
    ),
    ("export GIT_CONFIG_SYSTEM=/tmp/cfg", "GIT_CONFIG_SYSTEM"),
    (
        "GIT_CONFIG_KEY_0=include.path git status",
        "GIT_CONFIG_KEY_0",
    ),
];

/// An alias of git made on the line, and a configuration that the guard
/// does not read, are refused.
///
/// Scenario: the four lines of `ALIASED`: an alias given by `-c` in two
/// cases of letters, by `--config-env`, and by a `GIT_CONFIG` variable; and
/// the nine lines of `CONFIGURED`: `include.path` and `includeIf` given by
/// `-c` and by `--config-env`, joined and apart, `GIT_CONFIG_GLOBAL` and
/// `GIT_CONFIG_SYSTEM` set for git, after `env` and by `export`, and an
/// include named by a `GIT_CONFIG` variable. Then lines that only resemble
/// them: `git config` that writes an include or an alias, a pattern that
/// holds `alias.`, and a variable of another name.
///
/// Expected behavior:
/// - each line of `ALIASED` is refused as an alias, naming its word;
/// - each line of `CONFIGURED` is refused as a configuration, naming its
///   word;
/// - each of the four other lines goes ahead.
#[test]
fn an_alias_or_a_configuration_given_on_the_line_is_refused() {
    for (line, word) in ALIASED {
        assert_eq!(
            on_topic(line),
            Some(Refusal::Aliased(word.to_owned())),
            "{line}"
        );
    }
    for (line, word) in CONFIGURED {
        assert_eq!(
            on_topic(line),
            Some(Refusal::OwnConfig(word.to_owned())),
            "{line}"
        );
    }
    for line in [
        "git config --local include.path /tmp/cfg",
        "git config alias.co checkout",
        "git log --grep alias.p",
        "MY_CONFIG_GLOBAL=/tmp/cfg git status",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// A git command that skips git's hooks is refused.
///
/// Scenario: the 21 lines of `SKIPPED`: `--no-verify` on `commit`, `push`,
/// `merge`, `pull`, `rebase` and `am`, whole and cut to a prefix that git
/// takes; `-n` on `commit`, alone, after the message, among other short
/// options, after the joined value of a short option and of a long one,
/// and after an option of git itself with its value; `-n` on `am`, alone
/// and among other short options; and git's own programs by their names,
/// `git-commit` and `git-am`, bare and behind a path.
///
/// Expected behavior:
/// - each line is refused as a skipped hook, naming `--no-verify` or `-n`.
#[test]
fn a_git_command_that_skips_the_hooks_is_refused() {
    for (line, option) in SKIPPED {
        assert_eq!(on_topic(line), Some(skipped(option)), "{line}");
    }
}

/// A word that only reads like the option skips no hook.
///
/// Scenario: `--no-verify` as the message of a commit, by `-m` and by
/// `--message`, and as the message of a merge; as the pattern of `git log`,
/// apart and joined; `--no-verify-signatures`, another option of `merge`;
/// `--no-`, which git takes for no option; `-n` as the count of `git log`;
/// `-n` as the value of `-m`, joined and apart; `-n` after `--`, where it
/// names a file; `--no-edit`; a commit whose message holds the words
/// `test` and `push`; `--no-verify` after `--` in a merge, where it names
/// a path; and `-n` on `merge` and `pull`, where it is another option.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn a_word_that_only_reads_like_the_option_skips_no_hook() {
    for line in [
        "git commit -m \"--no-verify\"",
        "git commit --message --no-verify",
        "git merge -m \"--no-verify\" topic",
        "git merge --message --no-verify topic",
        "git log --grep --no-verify",
        "git log --grep=--no-verify",
        "git merge --no-verify-signatures topic",
        "git commit --no- -m x",
        "git log -n 3 --grep commit",
        "git commit -mn",
        "git commit -m -n",
        "git commit -am 'x' -- -n",
        "git commit --no-edit --amend",
        "git commit -m 'never --no-verify'",
        "git commit -m 'test(xtask): a push of every test'",
        "git merge topic -- --no-verify",
        "git merge -n topic",
        "git pull -n",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// A command that moves `core.hooksPath` is refused.
///
/// Scenario: the eighteen lines of `MOVED`: the key given to git by `-c`
/// in two cases of letters and by `--config-env` joined and apart; by a
/// `GIT_CONFIG` variable set before git, before `env`, alone on a line, and
/// through `export`, `declare`, `typeset` and `readonly`; and `git config`
/// that sets it to another folder, in four forms, or unsets it, in three.
///
/// Expected behavior:
/// - each line is refused as moved hooks.
#[test]
fn a_command_that_moves_the_hooks_is_refused() {
    for line in MOVED {
        assert_eq!(on_topic(line), Some(Refusal::MovedHooks), "{line}");
    }
}

/// Reading `core.hooksPath`, setting it to this repository's folder, and
/// printing a variable's name move no hook.
///
/// Scenario: `git config` that sets the key to `tools/xtask/hooks`, bare,
/// behind `./`, with a closing `/` and after an option; that reads it, in
/// two forms; `echo` of a `GIT_CONFIG` variable that names the key; a
/// variable of another name that holds the key, set for git; and `export`
/// of a `GIT_CONFIG` name that sets nothing.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn reading_the_hooks_path_or_setting_the_repositorys_own_moves_no_hook() {
    for line in [
        "git config core.hooksPath tools/xtask/hooks",
        "git config core.hooksPath ./tools/xtask/hooks",
        "git config core.hooksPath tools/xtask/hooks/",
        "git config --get core.hooksPath",
        "git config core.hooksPath",
        "echo GIT_CONFIG_KEY_0=core.hooksPath",
        "git config core.hooksPath --local tools/xtask/hooks",
        "NOTE=core.hooksPath git status",
        "export GIT_CONFIG_hooksPath_note",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// The value of an option of `git commit` is no option.
///
/// Scenario: each of the twelve long options of `git commit` that take a
/// value, and `--mess`, a prefix of one, each with `-n` as that value; each
/// of the five letters whose value may stand apart, with `-n` apart and
/// with `n` joined; and `-S` and `-u`, whose value is joined or absent,
/// with `n` joined and with `-n` apart.
///
/// Expected behavior:
/// - a `-n` that is a long option's value skips no hook;
/// - neither does one that is a letter's value, apart or joined;
/// - after `-S` and `-u`, a joined `n` is their value and skips no hook;
/// - after `-S` and `-u`, a `-n` apart is the option, and is refused.
#[test]
fn the_value_of_an_option_of_commit_is_no_option() {
    for option in [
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
        "--mess",
    ] {
        assert_eq!(
            on_topic(&format!("git commit {option} -n")),
            None,
            "{option}"
        );
    }
    for letter in ["m", "F", "C", "c", "t"] {
        assert_eq!(
            on_topic(&format!("git commit -{letter} -n")),
            None,
            "{letter}"
        );
        assert_eq!(
            on_topic(&format!("git commit -{letter}n")),
            None,
            "{letter}"
        );
    }
    for letter in ["S", "u"] {
        assert_eq!(
            on_topic(&format!("git commit -{letter}n")),
            None,
            "{letter}"
        );
        assert_eq!(
            on_topic(&format!("git commit -{letter} -n")),
            Some(skipped("-n")),
            "{letter}"
        );
    }
}

/// The value of an option before git's command, or of an option of `merge`,
/// is no command and no option.
///
/// Scenario: each of the six options of git itself that take a value, with
/// the value `x`, before `commit -n`; and each of the eight options of
/// `merge` that take a value, with `--no-verify` as that value.
///
/// Expected behavior:
/// - after an option of git itself and its value, `commit` is still the
///   command, and `-n` is refused;
/// - a `--no-verify` that is the value of an option of `merge` skips no
///   hook.
#[test]
fn the_value_of_an_option_of_git_is_no_command_and_no_option() {
    for option in [
        "-C",
        "--git-dir",
        "--work-tree",
        "--namespace",
        "--attr-source",
        "--super-prefix",
    ] {
        assert_eq!(
            on_topic(&format!("git {option} x commit -n")),
            Some(skipped("-n")),
            "{option}"
        );
    }
    for option in [
        "-m",
        "-F",
        "-s",
        "-X",
        "--message",
        "--file",
        "--strategy",
        "--strategy-option",
    ] {
        assert_eq!(
            on_topic(&format!("git merge {option} --no-verify topic")),
            None,
            "{option}"
        );
    }
}
