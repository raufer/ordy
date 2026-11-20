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

    /// Reads the delimiter of a here-document, its quotes taken off: it ends
    /// at a blank or an operator that no quote holds.
    fn delimiter(&mut self) -> String {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.at += 1;
        }
        let mut delimiter = String::new();
        let mut quote = None;
        while let Some(character) = self.peek() {
            match (quote, character) {
                (Some(open), close) if open == close => quote = None,
                (None, ' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')' | '<' | '>') => break,
                (None, '\'' | '"') => quote = Some(character),
                (None, '\\') => {}
                (Some(_) | None, kept) => delimiter.push(kept),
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
mod tests;
