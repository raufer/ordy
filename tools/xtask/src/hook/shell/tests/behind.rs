// SPDX-License-Identifier: MIT OR Apache-2.0
//! A command behind a word that runs it: the command that `xargs` is given
//! on the line, the command of `find` up to the word that ends it, and the
//! first call of `gh` among the words that a script is handed.

use super::{forced, on_topic};
use crate::hook::shell::Refusal;

/// The command that `xargs` is given on the line is judged as a command,
/// behind the options of `xargs` and their values.
///
/// Scenario: a list of pull requests piped into `xargs`, which is given a
/// merge by `gh` behind `-n` and its value, behind `-I` and the name that
/// it replaces, and behind a value joined to its option; a list read from
/// a file with `-a`, behind `-P` and its value, given an approving review;
/// a merge by the API with the replaced name in its path; and a forced
/// push behind `-L` and its value. Then what goes ahead: a read of each
/// pull request of a list, and a line in which the words of the merge
/// come from the list itself, which the line does not hold as a command.
///
/// Expected behavior:
/// - each merge is refused as a merge by hand;
/// - the review is refused as an approval by hand;
/// - the push is refused as forced;
/// - the read goes ahead, and so does the line whose command `xargs`
///   builds from its input.
#[test]
fn the_command_that_xargs_is_given_on_the_line_is_judged() {
    for line in [
        "printf '%s\\n' 12 15 | xargs -n 1 gh pr merge --squash",
        "cat ready.txt | xargs -I N gh pr merge N --auto --squash",
        "cat ready.txt | xargs -n1 gh pr merge",
        "echo 15 | xargs -I% gh api -X PUT repos/o/r/pulls/%/merge",
    ] {
        assert_eq!(on_topic(line), Some(Refusal::MergedByHand), "{line}");
    }
    assert_eq!(
        on_topic("xargs -a ready.txt -P 2 -n 1 gh pr review --approve"),
        Some(Refusal::ApprovedByHand)
    );
    assert_eq!(
        on_topic("git branch --list 'old-*' | xargs -L 1 git push -f origin"),
        Some(forced("-f"))
    );
    for line in [
        "cat ready.txt | xargs -n 1 gh api --method GET repos/o/r/pulls",
        "echo merge 15 | xargs gh pr",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// The command that `find` runs ends at the word that ends it for `find`,
/// and that word is no word of the command.
///
/// Scenario: `find` with `-exec` and a command of `gh`, ended by `;` as an
/// escaped and as a quoted word: a read by the API, a query, and a comment
/// from each file found; a review that comments with each file as its
/// body, ended by `+` after `{}`; and a read followed by another test of
/// `find`. Then a merge by the API and an approving review, each ended by
/// `;`, and a merge as the second command of two. Then a `+` that does not
/// stand after `{}`, and one that does behind `-ok`, which `+` does not
/// end.
///
/// Expected behavior:
/// - each read, query and comment goes ahead;
/// - the merges are refused as a merge by hand, and the review as an
///   approval by hand;
/// - a `+` that ends no command is a word of the call, which is refused as
///   holding a word where its command takes none.
#[test]
fn the_command_that_find_runs_ends_at_the_word_that_ends_it() {
    for line in [
        "find . -maxdepth 0 -exec gh api user \\;",
        "find . -maxdepth 0 -exec gh api graphql -f query='query { viewer { login } }' ';'",
        "find notes -name '*.json' -exec gh api repos/o/r/issues/7/comments --input {} \\;",
        "find notes -name '*.md' -exec gh pr review 7 --comment --body-file {} +",
        "find . -maxdepth 0 -exec gh api user \\; -newer stamp",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
    for line in [
        "find . -maxdepth 0 -exec gh api -X PUT repos/o/r/pulls/7/merge \\;",
        "find . -maxdepth 0 -exec gh api user \\; -exec gh api -X PUT repos/o/r/pulls/7/merge \\;",
    ] {
        assert_eq!(on_topic(line), Some(Refusal::MergedByHand), "{line}");
    }
    assert_eq!(
        on_topic("find . -maxdepth 0 -execdir gh pr review 7 --approve ';'"),
        Some(Refusal::ApprovedByHand)
    );
    for line in [
        "find . -maxdepth 0 -exec gh pr review 7 --comment + \\;",
        "find notes -name '*.md' -ok gh pr review 7 --comment --body-file {} + \\;",
    ] {
        assert_eq!(on_topic(line), Some(Refusal::UnreadWord), "{line}");
    }
}

/// Among the words that a script is handed, the first that names `gh`
/// begins the call that is read, and a later one is a word of that call.
///
/// Scenario: a script given to a shell, and one run by its own name, each
/// handed a merge by `gh` whose last word is `gh` again; then each handed
/// a comment whose text, unquoted, ends in the words of a merge by `gh`.
///
/// Expected behavior:
/// - the merge is refused as a merge by hand, behind either script;
/// - the comment goes ahead behind either script: its later `gh` begins no
///   call.
#[test]
fn the_first_gh_among_the_words_of_a_script_begins_the_call_that_is_read() {
    for script in ["sh act.sh note", "./act.sh"] {
        let merge = format!("{script} gh pr merge 41 --subject gh");
        assert_eq!(on_topic(&merge), Some(Refusal::MergedByHand), "{merge}");
        let comment = format!("{script} gh pr comment 41 --body gh pr merge 41");
        assert_eq!(on_topic(&comment), None, "{comment}");
    }
}
