// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads a shell command line as text: its simple commands, each as its
//! words with the quotes taken off. Nothing is expanded and nothing is run.
//!
//! A simple command ends at `;`, `&`, `|`, a line feed or a parenthesis. The
//! commands inside `$(…)`, backticks and a subshell are read as commands of
//! their own, wherever they stand, a double-quoted word included. A variable
//! stays as its text, `$NAME`. A redirection is no word, and neither is the
//! file it names; the body of a here-document is text that no command of the
//! line runs, and is skipped.

/// How deep `$(…)`, backticks and subshells may nest before the line is
/// given up as unread.
const DEPTH: usize = 32;

/// Says that a command line nests deeper than this reader follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooDeep;

/// Names where a list of commands ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Until {
    /// At the end of the text.
    End,
    /// At the `)` that closes `$(` or a subshell.
    Paren,
    /// At the closing backtick.
    Backtick,
}

/// Holds a here-document whose body starts after the next line feed.
struct Heredoc {
    /// The line that ends the body.
    delimiter: String,
    /// Whether leading tabs are taken off each line, as `<<-` asks.
    tabs: bool,
}

/// Holds the command being read: its words so far, and the word in hand.
#[derive(Default)]
struct Command {
    words: Vec<String>,
    word: Option<String>,
    /// Whether the next word is the file of a redirection, and so no word.
    target: bool,
}

impl Command {
    fn push(&mut self, character: char) {
        self.word.get_or_insert_with(String::new).push(character);
    }

    fn end_word(&mut self) {
        if let Some(word) = self.word.take() {
            if self.target {
                self.target = false;
            } else {
                self.words.push(word);
            }
        }
    }
}

struct Reader {
    characters: Vec<char>,
    at: usize,
    done: Vec<Vec<String>>,
    pending: Vec<Heredoc>,
}

/// Returns every simple command of `text`, in the order each one ends.
///
/// # Errors
///
/// Returns [`TooDeep`] when the line nests deeper than 32 levels.
pub fn commands(text: &str) -> Result<Vec<Vec<String>>, TooDeep> {
    let mut reader = Reader {
        characters: text.chars().collect(),
        at: 0,
        done: Vec::new(),
        pending: Vec::new(),
    };
    reader.list(Until::End, 0)?;
    Ok(reader.done)
}

impl Reader {
    fn next(&mut self) -> Option<char> {
        let character = self.characters.get(self.at).copied();
        if character.is_some() {
            self.at += 1;
        }
        character
    }

    fn peek(&self) -> Option<char> {
        self.characters.get(self.at).copied()
    }

    fn eat(&mut self, wanted: char) -> bool {
        let found = self.peek() == Some(wanted);
        if found {
            self.at += 1;
        }
        found
    }

    fn end_command(&mut self, command: &mut Command) {
        command.end_word();
        command.target = false;
        if !command.words.is_empty() {
            self.done.push(std::mem::take(&mut command.words));
        }
    }

    /// Reads commands until `until`, each into `done`.
    fn list(&mut self, until: Until, depth: usize) -> Result<(), TooDeep> {
        if depth > DEPTH {
            return Err(TooDeep);
        }
        let mut command = Command::default();
        while let Some(character) = self.next() {
            match character {
                '\\' => match self.next() {
                    Some('\n') | None => {}
                    Some(escaped) => command.push(escaped),
                },
                '\'' => self.single(&mut command),
                '"' => self.double(&mut command, depth)?,
                '$' if self.eat('(') => {
                    self.list(Until::Paren, depth + 1)?;
                    command.push('$');
                }
                '`' if until == Until::Backtick => break,
                '`' => {
                    self.list(Until::Backtick, depth + 1)?;
                    command.push('$');
                }
                ')' if until == Until::Paren => break,
                '(' => {
                    self.end_command(&mut command);
                    self.list(Until::Paren, depth + 1)?;
                }
                '&' if self.peek() == Some('>') => command.end_word(),
                ';' | '|' | '&' | ')' => self.end_command(&mut command),
                '\n' => {
                    self.end_command(&mut command);
                    self.skip_bodies();
                }
                '<' | '>' => self.redirection(character, &mut command),
                '#' if command.word.is_none() => self.skip_line(),
                ' ' | '\t' | '\r' => command.end_word(),
                other => command.push(other),
            }
        }
        self.end_command(&mut command);
        Ok(())
    }

    /// Reads the rest of a single-quoted text into the word in hand.
    fn single(&mut self, command: &mut Command) {
        command.word.get_or_insert_with(String::new);
        while let Some(character) = self.next() {
            if character == '\'' {
                break;
            }
            command.push(character);
        }
    }

    /// Reads the rest of a double-quoted text into the word in hand, and the
    /// commands it substitutes into `done`.
    fn double(&mut self, command: &mut Command, depth: usize) -> Result<(), TooDeep> {
        command.word.get_or_insert_with(String::new);
        while let Some(character) = self.next() {
            match character {
                '"' => break,
                '\\' => match self.next() {
                    Some('\n') | None => {}
                    Some(escaped @ ('"' | '\\' | '$' | '`')) => command.push(escaped),
                    Some(kept) => {
                        command.push('\\');
                        command.push(kept);
                    }
                },
                '$' if self.eat('(') => {
                    self.list(Until::Paren, depth + 1)?;
                    command.push('$');
                }
                '`' => {
                    self.list(Until::Backtick, depth + 1)?;
                    command.push('$');
                }
                other => command.push(other),
            }
        }
        Ok(())
    }

    /// Reads a redirection's operator. The file it names is the next word,
    /// which is then no word of the command; a here-document's delimiter is
    /// kept for the line feed that starts its body.
    fn redirection(&mut self, first: char, command: &mut Command) {
        let numbered = command.word.as_ref().is_some_and(|word| {
            !word.is_empty() && word.chars().all(|digit| digit.is_ascii_digit())
        });
        if numbered {
            command.word = None;
        }
        command.end_word();
        if first == '<' && self.eat('<') {
            if self.eat('<') {
                command.target = true;
                return;
            }
            let tabs = self.eat('-');
            let delimiter = self.delimiter();
            self.pending.push(Heredoc { delimiter, tabs });
            return;
        }
        while matches!(self.peek(), Some('>' | '|' | '&')) {
            self.at += 1;
        }
        command.target = true;
    }

    /// Reads the delimiter of a here-document, its quotes taken off.
    fn delimiter(&mut self) -> String {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.at += 1;
        }
        let mut delimiter = String::new();
        while let Some(character) = self.peek() {
            match character {
                ' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')' | '<' | '>' => break,
                '\'' | '"' | '\\' => {}
                kept => delimiter.push(kept),
            }
            self.at += 1;
        }
        delimiter
    }

    /// Skips the body of each here-document that the line just ended opened.
    fn skip_bodies(&mut self) {
        for heredoc in std::mem::take(&mut self.pending) {
            loop {
                let mut line = String::new();
                let mut ended = true;
                while let Some(character) = self.next() {
                    if character == '\n' {
                        ended = false;
                        break;
                    }
                    line.push(character);
                }
                let line = if heredoc.tabs {
                    line.trim_start_matches('\t')
                } else {
                    line.as_str()
                };
                if ended || line == heredoc.delimiter {
                    break;
                }
            }
        }
    }

    /// Skips a comment, up to the line feed that ends it.
    fn skip_line(&mut self) {
        while self.peek().is_some_and(|character| character != '\n') {
            self.at += 1;
        }
    }
}

#[cfg(test)]
mod tests {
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
    /// - `2>&1` ends no command, so the option after it stays with the push.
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
}
