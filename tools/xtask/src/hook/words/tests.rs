// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a command line, on lines as an agent writes them.

use super::{Simple, TooDeep, commands};

/// The commands of `text`, each whole.
fn whole(text: &str) -> Vec<Simple> {
    commands(text).expect("the line nests no deeper than the reader follows")
}

/// The words of each command of `text`.
fn read(text: &str) -> Vec<Vec<String>> {
    whole(text).into_iter().map(|simple| simple.words).collect()
}

/// One command's words, as the reader gives them.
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

    assert_eq!(read(&nested(32)).first(), Some(&command(&["ls"])));
    assert_eq!(commands(&nested(33)), Err(TooDeep));
}

/// What a command is fed by a here-document or a here-string is kept beside
/// its words.
///
/// Scenario: `bash` fed a here-document with a quoted delimiter, then one
/// more command; and `sh -s` fed a here-string.
///
/// Expected behavior:
/// - `bash` holds its one word, and the body as what it is fed;
/// - the command after the body is read;
/// - `sh -s` holds its two words, and the here-string's text as what it is
///   fed.
#[test]
fn what_a_command_is_fed_is_kept_beside_its_words() {
    assert_eq!(
        whole("bash <<'EOF'\ngit push --force\nEOF\nls"),
        [
            Simple {
                words: command(&["bash"]),
                fed: vec!["git push --force\n".to_owned()],
            },
            Simple {
                words: command(&["ls"]),
                fed: Vec::new(),
            },
        ]
    );
    assert_eq!(
        whole("sh -s <<< 'git push -f'"),
        [Simple {
            words: command(&["sh", "-s"]),
            fed: vec!["git push -f".to_owned()],
        }]
    );
}

/// Each here-document feeds the command that opened it, whichever of the
/// line's commands that is.
///
/// Scenario: one line of three commands, of which the first and the second
/// each open a here-document and the third opens none, with the two bodies
/// on the lines after it; then a subshell whose inner command opens a
/// here-document, with a command before the subshell and one after it.
///
/// Expected behavior:
/// - the first command is fed the first body, the second the second, and
///   the third nothing;
/// - the command inside the subshell is fed its body, and the commands
///   around it nothing.
#[test]
fn each_here_document_feeds_the_command_that_opened_it() {
    let fed = |text: &str| -> Vec<(String, Vec<String>)> {
        let commands = whole(text).into_iter();
        commands
            .map(|simple| (simple.words.join(" "), simple.fed))
            .collect()
    };
    let none = Vec::new;

    assert_eq!(
        fed("cat <<A; tac <<B; wc -l\nfirst\nA\nsecond\nB\n"),
        [
            ("cat".to_owned(), vec!["first\n".to_owned()]),
            ("tac".to_owned(), vec!["second\n".to_owned()]),
            ("wc -l".to_owned(), none()),
        ]
    );
    assert_eq!(
        fed("date; (sort <<A); uname\nb\na\nA\n"),
        [
            ("date".to_owned(), none()),
            ("sort".to_owned(), vec!["b\na\n".to_owned()]),
            ("uname".to_owned(), none()),
        ]
    );
}

/// The body of a here-document is expanded by the shell unless its delimiter
/// is quoted, and the commands it substitutes are read.
///
/// Scenario: `cat` with a here-document whose body is `$(git push --force)`,
/// once with the delimiter bare and once with it quoted.
///
/// Expected behavior:
/// - with the bare delimiter, the push is read as a command, after `cat`;
/// - with the quoted delimiter, `cat` alone is read.
#[test]
fn an_unquoted_here_documents_body_is_expanded() {
    assert_eq!(
        read("cat <<EOF > note.txt\n$(git push --force)\nEOF"),
        [command(&["cat"]), command(&["git", "push", "--force"])]
    );
    assert_eq!(
        read("cat <<'EOF' > note.txt\n$(git push --force)\nEOF"),
        [command(&["cat"])]
    );
}

/// In `$'…'` a backslash escapes the quote, and `$` before a quote is no
/// part of the word.
///
/// Scenario: `$'it\'s'` before a second command; then a program written
/// `$'git'` and one written `$"git"`.
///
/// Expected behavior:
/// - the escaped quote ends no text, so the second command is read;
/// - the program of each of the other two lines is `git`.
#[test]
fn a_dollar_quoted_text_escapes_its_quote() {
    assert_eq!(
        read("echo $'it\\'s'; git push --force"),
        [
            command(&["echo", "it's"]),
            command(&["git", "push", "--force"])
        ]
    );
    assert_eq!(read("$'git' push"), [command(&["git", "push"])]);
    assert_eq!(read("$\"git\" push"), [command(&["git", "push"])]);
}

/// An arithmetic expression opens no here-document, and the commands it
/// substitutes are read.
///
/// Scenario: `$((1 << 4))` before a second line; `(( x << 2 ))` before a
/// second line; `$(( $(git push -f) + 1 ))`; and `$((1 + 2))` with two more
/// words after it on the same line.
///
/// Expected behavior:
/// - the second line of each of the first two is read as a command;
/// - the command substituted inside the third is read;
/// - the words after the fourth belong to its command: the expression ends
///   at its second `)` and not at its first.
#[test]
fn an_arithmetic_expression_opens_no_here_document() {
    assert_eq!(
        read("x=$((1 << 4))\ngit push --force"),
        [command(&["x=$"]), command(&["git", "push", "--force"])]
    );
    assert_eq!(read("(( x << 2 ))\nls"), [command(&["ls"])]);
    assert_eq!(
        read("echo $(( $(git push -f) + 1 ))"),
        [command(&["git", "push", "-f"]), command(&["echo", "$"])]
    );
    assert_eq!(
        read("echo $((1 + 2)) git push"),
        [command(&["echo", "$", "git", "push"])]
    );
}

/// Inside backticks a comment ends at the backtick that closes them.
///
/// Scenario: a backticked command that ends with a comment, then `&&` and a
/// second command.
///
/// Expected behavior:
/// - the backticked command is read without its comment;
/// - the command after the backticks is read.
#[test]
fn inside_backticks_a_comment_ends_at_the_closing_backtick() {
    assert_eq!(
        read("echo `date #x` && git push --force"),
        [
            command(&["date"]),
            command(&["echo", "$"]),
            command(&["git", "push", "--force"]),
        ]
    );
}

/// Only a word of digits before a redirection is a descriptor's number.
///
/// Scenario: `echo a1> log b`, where the word before `>` holds a letter.
///
/// Expected behavior:
/// - `a1` stays a word of the command, and the file is left out.
#[test]
fn only_a_word_of_digits_is_a_descriptors_number() {
    assert_eq!(read("echo a1> log b"), [command(&["echo", "a1", "b"])]);
}

/// A here-string opens no here-document.
///
/// Scenario: `cat <<< main`, a line feed, and one more command.
///
/// Expected behavior:
/// - `cat` is fed the word, which is no word of it;
/// - the command on the next line is read, and is no body.
#[test]
fn a_here_string_opens_no_here_document() {
    assert_eq!(
        whole("cat <<< main\nls"),
        [
            Simple {
                words: command(&["cat"]),
                fed: vec!["main".to_owned()],
            },
            Simple {
                words: command(&["ls"]),
                fed: Vec::new(),
            },
        ]
    );
}

/// `<<-` ends a body at its delimiter behind a tab, and not behind spaces.
///
/// Scenario: a `<<-END` body whose first line is the delimiter behind two
/// spaces and whose second is the delimiter behind a tab, then one more
/// command.
///
/// Expected behavior:
/// - the line behind spaces does not end the body, so it is no command;
/// - the line behind a tab ends it, and the command after it is read.
#[test]
fn a_dashed_here_document_ends_at_its_delimiter_behind_a_tab_and_not_behind_spaces() {
    assert_eq!(
        read("cat <<-END\n  END\n\tEND\nls"),
        [command(&["cat"]), command(&["ls"])]
    );
}

/// A carriage return is a blank.
///
/// Scenario: two lines that each end with a carriage return before the line
/// feed.
///
/// Expected behavior:
/// - the last word of each line holds no carriage return.
#[test]
fn a_carriage_return_is_a_blank() {
    assert_eq!(
        read("ls -a\r\ngit status\r"),
        [command(&["ls", "-a"]), command(&["git", "status"])]
    );
}
