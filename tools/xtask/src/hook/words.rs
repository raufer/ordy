// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads a shell command line as text: its simple commands, each as its
//! words with the quotes taken off. Nothing is expanded and nothing is run.
//!
//! A simple command ends at `;`, `&`, `|`, a line feed or a parenthesis. The
//! commands inside `$(…)`, backticks and a subshell are read as commands of
//! their own, wherever they stand: in a double-quoted word, in `$((…))`, and
//! in the body of a here-document whose delimiter is not quoted, which the
//! shell expands. A variable stays as its text, `$NAME`. A redirection is no
//! word, and neither is the file it names. What a command is fed on standard
//! input by a here-document or a here-string is kept beside its words
//! ([`Simple::fed`]), since a shell runs it; and every such text of a line
//! is kept for the line as well ([`Line::fed`]), whichever command it
//! feeds and whether or not that command holds a word, since what a
//! group or a subshell is fed is read by a command inside it.

use std::collections::BTreeMap;

/// How deep `$(…)`, backticks and subshells may nest before the line is
/// given up as unread.
const DEPTH: usize = 32;

/// Says that a command line nests deeper than this reader follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooDeep;

/// Holds one simple command of a line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Simple {
    /// Its words, in order, the quotes taken off.
    pub words: Vec<String>,
    /// Each text it is fed on standard input: the body of a here-document,
    /// or the word of a here-string.
    pub fed: Vec<String>,
}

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

/// Names what the next word of a command is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Next {
    /// A word of the command.
    #[default]
    Word,
    /// The file of a redirection, which is no word.
    File,
    /// The text of a here-string, which the command is fed.
    Fed,
}

/// Holds a here-document whose body starts after the next line feed.
struct Heredoc {
    /// The command that opened it, by its number.
    owner: usize,
    /// The line that ends the body.
    delimiter: String,
    /// Whether leading tabs are taken off each line, as `<<-` asks.
    tabs: bool,
    /// Whether the delimiter was quoted, so that the shell expands nothing.
    quoted: bool,
}

/// Holds the command being read: its number, what it holds so far, and the
/// word in hand.
#[derive(Default)]
struct Command {
    number: usize,
    simple: Simple,
    word: Option<String>,
    next: Next,
}

impl Command {
    fn push(&mut self, character: char) {
        self.word.get_or_insert_with(String::new).push(character);
    }

    fn end_word(&mut self) {
        if let Some(word) = self.word.take() {
            match std::mem::take(&mut self.next) {
                Next::Word => self.simple.words.push(word),
                Next::File => {}
                Next::Fed => self.simple.fed.push(word),
            }
        }
    }
}

struct Reader {
    characters: Vec<char>,
    at: usize,
    /// How many commands were begun, which numbers the next one.
    begun: usize,
    done: Vec<(usize, Simple)>,
    /// Where in `done` each command stands, by its number, so that the
    /// owner of a here-document is found without a search.
    places: BTreeMap<usize, usize>,
    pending: Vec<Heredoc>,
    /// Every text that the line feeds a command, in the order each is read.
    fed: Vec<String>,
}

/// Holds a command line as it is read: its simple commands, and every text
/// that it feeds on standard input.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    /// Its simple commands, in the order each one ends.
    pub commands: Vec<Simple>,
    /// Each body of a here-document and each word of a here-string, in the
    /// order each is read, whichever command it feeds.
    pub fed: Vec<String>,
}

/// Returns every simple command of `text`, in the order each one ends.
///
/// # Errors
///
/// Returns [`TooDeep`] when the line nests deeper than 32 levels.
pub fn commands(text: &str) -> Result<Vec<Simple>, TooDeep> {
    read(text).map(|line| line.commands)
}

/// Returns `text` read as a line: its simple commands, and every text that
/// it feeds on standard input.
///
/// # Errors
///
/// Returns [`TooDeep`] when the line nests deeper than 32 levels.
pub fn read(text: &str) -> Result<Line, TooDeep> {
    let mut reader = Reader {
        characters: text.chars().collect(),
        at: 0,
        begun: 0,
        done: Vec::new(),
        places: BTreeMap::new(),
        pending: Vec::new(),
        fed: Vec::new(),
    };
    reader.list(Until::End, 0)?;
    Ok(Line {
        commands: reader.done.into_iter().map(|(_, simple)| simple).collect(),
        fed: reader.fed,
    })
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

    fn begin(&mut self) -> Command {
        self.begun += 1;
        Command {
            number: self.begun,
            ..Command::default()
        }
    }

    /// Ends the command in hand, and begins the next one in its place.
    fn end_command(&mut self, command: &mut Command) {
        command.end_word();
        let ended = std::mem::replace(command, self.begin());
        self.fed.extend(ended.simple.fed.iter().cloned());
        if !ended.simple.words.is_empty() {
            self.places.insert(ended.number, self.done.len());
            self.done.push((ended.number, ended.simple));
        }
    }

    /// Reads commands until `until`, each into `done`.
    fn list(&mut self, until: Until, depth: usize) -> Result<(), TooDeep> {
        if depth > DEPTH {
            return Err(TooDeep);
        }
        let mut command = self.begin();
        while let Some(character) = self.next() {
            match character {
                '\\' => match self.next() {
                    Some('\n') | None => {}
                    Some(escaped) => command.push(escaped),
                },
                '\'' => self.single(&mut command),
                '"' => self.double(&mut command, depth, Some('"'))?,
                '$' if self.eat('\'') => self.ansi(&mut command),
                '$' if self.peek() == Some('"') => {}
                '$' if self.eat('(') => {
                    self.substituted(depth)?;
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
                    self.substituted(depth)?;
                }
                '&' if self.peek() == Some('>') => command.end_word(),
                ';' | '|' | '&' | ')' => self.end_command(&mut command),
                '\n' => {
                    self.end_command(&mut command);
                    self.bodies(depth)?;
                }
                '<' | '>' => self.redirection(character, &mut command),
                '#' if command.word.is_none() => self.skip_comment(until),
                ' ' | '\t' | '\r' => command.end_word(),
                other => command.push(other),
            }
        }
        self.end_command(&mut command);
        Ok(())
    }

    /// Reads what follows `$(` or `(`: an arithmetic expression when one
    /// more `(` follows, else a list of commands.
    fn substituted(&mut self, depth: usize) -> Result<(), TooDeep> {
        if self.eat('(') {
            self.arithmetic(depth)
        } else {
            self.list(Until::Paren, depth + 1)
        }
    }

    /// Reads an arithmetic expression up to the `))` that closes it. Its
    /// `<<` shifts and opens no here-document; the commands it substitutes
    /// are read.
    fn arithmetic(&mut self, depth: usize) -> Result<(), TooDeep> {
        let mut open = 2_usize;
        while let Some(character) = self.next() {
            match character {
                '$' if self.eat('(') => {
                    if self.eat('(') {
                        open += 2;
                    } else {
                        self.list(Until::Paren, depth + 1)?;
                    }
                }
                '`' => self.list(Until::Backtick, depth + 1)?,
                '(' => open += 1,
                ')' => {
                    open -= 1;
                    if open == 0 {
                        break;
                    }
                }
                _ => {}
            }
        }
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

    /// Reads the rest of a `$'…'` text into the word in hand: a backslash
    /// escapes the character after it, a quote included.
    fn ansi(&mut self, command: &mut Command) {
        command.word.get_or_insert_with(String::new);
        while let Some(character) = self.next() {
            match character {
                '\'' => break,
                '\\' => match self.next() {
                    Some('n') => command.push('\n'),
                    Some('t') => command.push('\t'),
                    Some(escaped) => command.push(escaped),
                    None => {}
                },
                other => command.push(other),
            }
        }
    }

    /// Reads a text that the shell expands into the word in hand, and the
    /// commands it substitutes into `done`: the rest of a double-quoted text,
    /// up to `close`, or with no `close` a here-document's body to its end.
    fn double(
        &mut self,
        command: &mut Command,
        depth: usize,
        close: Option<char>,
    ) -> Result<(), TooDeep> {
        command.word.get_or_insert_with(String::new);
        while let Some(character) = self.next() {
            match character {
                quote if Some(quote) == close => break,
                '\\' => match self.next() {
                    Some('\n') | None => {}
                    Some(escaped @ ('"' | '\\' | '$' | '`')) => command.push(escaped),
                    Some(kept) => {
                        command.push('\\');
                        command.push(kept);
                    }
                },
                '$' if self.eat('(') => {
                    self.substituted(depth)?;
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
    /// which is then no word of the command; a here-string's word is kept as
    /// what the command is fed, and a here-document's delimiter for the line
    /// feed that starts its body.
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
                command.next = Next::Fed;
                return;
            }
            let tabs = self.eat('-');
            let (delimiter, quoted) = self.delimiter();
            self.pending.push(Heredoc {
                owner: command.number,
                delimiter,
                tabs,
                quoted,
            });
            return;
        }
        while matches!(self.peek(), Some('>' | '|' | '&')) {
            self.at += 1;
        }
        command.next = Next::File;
    }

    /// Reads the delimiter of a here-document, its quotes taken off, and
    /// whether any part of it was quoted: it ends at a blank or an operator
    /// that no quote holds.
    fn delimiter(&mut self) -> (String, bool) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.at += 1;
        }
        let mut delimiter = String::new();
        let mut quote = None;
        let mut quoted = false;
        while let Some(character) = self.peek() {
            match (quote, character) {
                (Some(open), close) if open == close => quote = None,
                (None, ' ' | '\t' | '\n' | ';' | '&' | '|' | '(' | ')' | '<' | '>') => break,
                (None, '\'' | '"') => {
                    quote = Some(character);
                    quoted = true;
                }
                (None, '\\') => quoted = true,
                (Some(_) | None, kept) => delimiter.push(kept),
            }
            self.at += 1;
        }
        (delimiter, quoted)
    }

    /// Reads the body of each here-document that the line just ended opened:
    /// it is what its command is fed, and where its delimiter was not quoted
    /// the commands it substitutes are read too.
    fn bodies(&mut self, depth: usize) -> Result<(), TooDeep> {
        for heredoc in std::mem::take(&mut self.pending) {
            let mut body = String::new();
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
                let read = if heredoc.tabs {
                    line.trim_start_matches('\t')
                } else {
                    line.as_str()
                };
                if read == heredoc.delimiter {
                    break;
                }
                body.push_str(read);
                body.push('\n');
                if ended {
                    break;
                }
            }
            if !heredoc.quoted {
                self.expanded(&body, depth)?;
            }
            self.fed.push(body.clone());
            let place = self.places.get(&heredoc.owner).copied();
            if let Some((_, owner)) = place.and_then(|at| self.done.get_mut(at)) {
                owner.fed.push(body);
            }
        }
        Ok(())
    }

    /// Reads the commands that `body` substitutes, as the shell expands it.
    fn expanded(&mut self, body: &str, depth: usize) -> Result<(), TooDeep> {
        let outer = std::mem::replace(&mut self.characters, body.chars().collect());
        let at = std::mem::replace(&mut self.at, 0);
        let read = self.double(&mut Command::default(), depth, None);
        self.characters = outer;
        self.at = at;
        self.pending.clear();
        read
    }

    /// Skips a comment, up to the line feed that ends it, or inside
    /// backticks up to the backtick that closes them.
    fn skip_comment(&mut self, until: Until) {
        while self.peek().is_some_and(|character| {
            character != '\n' && !(until == Until::Backtick && character == '`')
        }) {
            self.at += 1;
        }
    }
}

#[cfg(test)]
mod tests;
