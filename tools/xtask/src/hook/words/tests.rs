// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a command line, on lines as an agent writes them.

use super::{TooDeep, commands};

fn read(text: &str) -> Vec<Vec<String>> {
    commands(text).expect("the line nests no deeper than the reader follows")
}

fn command(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

/// A line is cut into its simple commands at each operator.
///
/// Scenario: one line holds five commands, joined by `&&`, `;`, `|`, `||`
/// and a line feed.
///
/// Expected behavior:
/// - each command is returned with its own words, in order;
/// - no operator is a word.
#[test]
fn a_line_is_cut_at_each_operator() {
    assert_eq!(
        read("cd a && git status; ls | wc -l || true\necho done"),
        [
            command(&["cd", "a"]),
            command(&["git", "status"]),
            command(&["ls"]),
            command(&["wc", "-l"]),
            command(&["true"]),
            command(&["echo", "done"]),
        ]
    );
}

/// Quotes make one word of what they hold, and are taken off.
///
/// Scenario: a single-quoted text with an operator and a double quote in
/// it, a double-quoted text with an escaped quote and a line feed, a
/// backslash before a blank, and an empty pair of quotes.
///
/// Expected behavior:
/// - each quoted text is one word, without its quotes;
/// - the operator and the line feed inside quotes end no command;
/// - the empty pair of quotes is an empty word.
#[test]
fn quotes_make_one_word_and_are_taken_off() {
    assert_eq!(
        read("git commit -m 'a; b \" c' \"say \\\"hi\\\"\nthere\" a\\ b ''"),
        [command(&[
            "git",
            "commit",
            "-m",
            "a; b \" c",
            "say \"hi\"\nthere",
            "a b",
            "",
        ])]
    );
}

/// The commands that a line substitutes are commands of their own.
///
/// Scenario: `$(…)` outside quotes, `$(…)` inside double quotes, and
/// backticks, each holding a command; then a subshell.
///
/// Expected behavior:
/// - each substituted command is returned, before the command that holds
///   it ends;
/// - the word that held a substitution keeps a `$` in its place;
/// - a single-quoted `$(…)` is text, and substitutes nothing.
#[test]
fn a_substituted_command_is_a_command_of_its_own() {
    assert_eq!(
        read("echo $(git push -f) \"x $(git commit -n) y\" `ls -a` '$(rm z)'"),
        [
            command(&["git", "push", "-f"]),
            command(&["git", "commit", "-n"]),
            command(&["ls", "-a"]),
            command(&["echo", "$", "x $ y", "$", "$(rm z)"]),
        ]
    );
    assert_eq!(
        read("(cd a; git push) && ls"),
        [
            command(&["cd", "a"]),
            command(&["git", "push"]),
            command(&["ls"])
        ]
    );
}

/// A here-document's body is no command, whatever it holds.
///
/// Scenario: a commit whose message is a here-document inside `$(…)`,
/// with a line that reads as a forced push, then one more command; and a
/// `<<-` body whose end is indented with a tab.
///
/// Expected behavior:
/// - the body's lines are not returned as commands;
/// - `cat`, the commit and the command after it are returned.
#[test]
fn the_body_of_a_here_document_is_no_command() {
    let line = "git commit -m \"$(cat <<'EOF'\nfix: refuse\ngit push --force\nEOF\n)\" && ls";
    assert_eq!(
        read(line),
        [
            command(&["cat"]),
            command(&["git", "commit", "-m", "$"]),
            command(&["ls"]),
        ]
    );
    assert_eq!(
        read("cat <<-END\n\tgit push -f\n\tEND\nls"),
        [command(&["cat"]), command(&["ls"])]
    );
}

/// A redirection and the file it names are no words.
///
/// Scenario: a push whose output goes to a file named like a branch, with
/// `2>&1` before its last option; a here-string; and `&>`.
///
/// Expected behavior:
/// - the file, the descriptor's number and the operator are left out;
/// - `2>&1` ends no command, so the option after it stays with the push;
/// - neither does `&>`, so the option after its file stays with `ls`.
#[test]
fn a_redirection_and_its_file_are_no_words() {
    assert_eq!(
        read("git push origin topic > main 2>&1 --force"),
        [command(&["git", "push", "origin", "topic", "--force"])]
    );
    assert_eq!(
        read("cat <<< main && ls &> log"),
        [command(&["cat"]), command(&["ls"])]
    );
    assert_eq!(read("ls &> log -a"), [command(&["ls", "-a"])]);
}

/// Inside double quotes a backslash escapes four characters, and stays
/// before any other.
///
/// Scenario: one double-quoted word that holds `\"`, `\\`, `\$`, a
/// backslash before a backtick, and `\d`.
///
/// Expected behavior:
/// - each of the four is the character alone, and the backtick opens no
///   command;
/// - `\d` keeps its backslash.
#[test]
fn inside_double_quotes_a_backslash_escapes_four_characters() {
    assert_eq!(
        read("echo \"a\\\"b\\\\c\\$d\\`e\\d\""),
        [command(&["echo", "a\"b\\c$d`e\\d"])]
    );
}

/// A here-document's delimiter ends at a blank or an operator.
///
/// Scenario: `cat <<E`, then each of a blank, a tab, `;`, `&`, `|`, `(`,
/// `)`, `<` and `>`, then more of the line, a body of one line, the
/// delimiter `E` and one more command.
///
/// Expected behavior:
/// - for each, the body is no command, and the command after the
///   delimiter is the last one read.
#[test]
fn a_here_documents_delimiter_ends_at_a_blank_or_an_operator() {
    for end in [' ', '\t', ';', '&', '|', '(', ')', '<', '>'] {
        let read = read(&format!("cat <<E{end}true\nbody\nE\nls"));

        assert_eq!(read.last(), Some(&command(&["ls"])), "{end:?}");
        assert!(!read.contains(&command(&["body"])), "{end:?}");
    }
}

/// A quoted delimiter may hold a blank, and a backslash before a delimiter
/// is taken off; each still ends its body.
///
/// Scenario: a here-document whose delimiter is `A B`, in double quotes and
/// in single quotes, with a body of one line and a forced push after it;
/// then a delimiter written `\E`.
///
/// Expected behavior:
/// - the body is no command;
/// - the push after the delimiter's line is read.
#[test]
fn a_quoted_delimiter_may_hold_a_blank() {
    let read_after = [command(&["cat"]), command(&["git", "push", "-f"])];
    for quote in ['"', '\''] {
        assert_eq!(
            read(&format!("cat <<{quote}A B{quote}\nbody\nA B\ngit push -f")),
            read_after,
            "{quote}"
        );
    }
    assert_eq!(read("cat <<\\E\nbody\nE\ngit push -f"), read_after);
}

/// A comment runs to the end of its line, and `#` inside a word is text.
///
/// Scenario: a command, a comment that names another command, and a word
/// that holds `#`.
///
/// Expected behavior:
/// - the comment is no command;
/// - `a#b` stays one word.
#[test]
fn a_comment_is_no_command() {
    assert_eq!(
        read("ls # git push -f\necho a#b"),
        [command(&["ls"]), command(&["echo", "a#b"])]
    );
}

/// A line that nests deeper than the reader follows is given up.
///
/// Scenario: `$(` opened 32 times, which the reader follows, and 33
/// times, one past its depth.
///
/// Expected behavior:
/// - 32 levels are read, and the command inside is returned;
/// - 33 levels are refused as too deep.
#[test]
fn a_line_nested_too_deep_is_given_up() {
    let nested = |levels: usize| format!("{}ls{}", "$(".repeat(levels), ")".repeat(levels));

    assert_eq!(
        commands(&nested(32)).map(|read| read.first().cloned()),
        Ok(Some(command(&["ls"])))
    );
    assert_eq!(commands(&nested(33)), Err(TooDeep));
}
