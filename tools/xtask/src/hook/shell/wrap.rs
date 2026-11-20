// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words that only wrap a program, each with its shape: which of its
//! options take the next word as their value, which give a shell a command
//! line, and which words of its own stand before the command.
//!
//! After a wrapping word the program is the first word that is neither its
//! option, an option's value, nor one of its own words: `echo`, in
//! `time echo git push`. An option that the shape does not list is read as
//! one that takes no value.

/// Says where the command stands after a wrapping word's options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own {
    /// After this many words of the wrapper's own: a duration, a file.
    Words(usize),
    /// After the wrapper's own word and this many more, as in
    /// `run <toolchain>`; with another first word it runs nothing.
    After(&'static str, usize),
    /// After each of these words, wherever it stands: `-exec`.
    Each(&'static [&'static str]),
    /// The rest, joined by blanks, is a command line that a shell is given.
    Line,
}

/// Holds the shape of one wrapping word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wrapper {
    /// The word.
    pub name: &'static str,
    /// Its options that take the next word as their value.
    pub valued: &'static [&'static str],
    /// Its options whose value is a command line of its own.
    pub lines: &'static [&'static str],
    /// Where its command stands.
    pub own: Own,
}

/// A wrapping word whose command follows its options and `own` words.
const fn word(name: &'static str, valued: &'static [&'static str], own: usize) -> Wrapper {
    shaped(name, valued, &[], Own::Words(own))
}

/// A wrapping word of any shape.
const fn shaped(
    name: &'static str,
    valued: &'static [&'static str],
    lines: &'static [&'static str],
    own: Own,
) -> Wrapper {
    Wrapper {
        name,
        valued,
        lines,
        own,
    }
}

/// The wrapping words, by name.
pub const WRAPPERS: [Wrapper; 36] = [
    word("!", &[], 0),
    word("arch", &["-arch", "-d", "-e"], 0),
    word("builtin", &[], 0),
    word("caffeinate", &["-t", "-w"], 0),
    word("chrt", &["-T", "-P", "-D"], 1),
    word("command", &[], 0),
    shaped("direnv", &[], &[], Own::After("exec", 1)),
    word("do", &[], 0),
    word("doas", &["-u", "-C"], 0),
    word("elif", &[], 0),
    word("else", &[], 0),
    shaped(
        "env",
        &["-u", "--unset", "-C", "--chdir", "-P"],
        &["-S", "--split-string"],
        Own::Words(0),
    ),
    word("exec", &["-a"], 0),
    shaped(
        "find",
        &[],
        &[],
        Own::Each(&["-exec", "-execdir", "-ok", "-okdir"]),
    ),
    shaped(
        "flock",
        &["-w", "--wait", "--timeout", "-E", "--conflict-exit-code"],
        &["-c", "--command"],
        Own::Words(1),
    ),
    word("function", &[], 1),
    word("gtimeout", &["-s", "--signal", "-k", "--kill-after"], 1),
    word("if", &[], 0),
    word(
        "ionice",
        &["-c", "--class", "-n", "--classdata", "-p", "--pid"],
        0,
    ),
    word("nice", &["-n", "--adjustment"], 0),
    word("nohup", &[], 0),
    shaped("rustup", &[], &[], Own::After("run", 1)),
    shaped("script", &["-t", "-T"], &["-c", "--command"], Own::Words(1)),
    word("setsid", &[], 0),
    word(
        "stdbuf",
        &["-i", "--input", "-o", "--output", "-e", "--error"],
        0,
    ),
    word(
        "sudo",
        &[
            "-u", "--user", "-g", "--group", "-h", "--host", "-p", "--prompt", "-C", "-D",
            "--chdir", "-R", "--chroot", "-T", "-r", "--role", "-t", "--type", "-U",
        ],
        0,
    ),
    word("taskset", &[], 1),
    word("then", &[], 0),
    word("time", &["-o", "--output", "-f", "--format"], 0),
    word("timeout", &["-s", "--signal", "-k", "--kill-after"], 1),
    word("unbuffer", &[], 0),
    word("until", &[], 0),
    shaped("watch", &["-n", "--interval"], &[], Own::Line),
    word("while", &[], 0),
    word("xcrun", &["--sdk", "-sdk", "--toolchain", "-toolchain"], 0),
    word("{", &[], 0),
];

/// Holds what a wrapping word runs.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Runs<'a> {
    /// The words of each command that it starts.
    pub commands: Vec<&'a [&'a str]>,
    /// Each command line that it gives a shell.
    pub lines: Vec<String>,
}

/// Returns what `wrapper` runs, given the words after it.
#[must_use]
pub fn runs<'a>(wrapper: &Wrapper, rest: &'a [&'a str]) -> Runs<'a> {
    let mut runs = Runs::default();
    let (mut own, mut first) = match wrapper.own {
        Own::Words(own) => (own, None),
        Own::After(first, more) => (more + 1, Some(first)),
        Own::Line => (0, None),
        Own::Each(marks) => {
            for (at, _) in rest
                .iter()
                .enumerate()
                .filter(|(_, word)| marks.contains(word))
            {
                runs.commands.extend(rest.get(at + 1..));
            }
            return runs;
        }
    };
    let mut words = rest.iter().copied().enumerate();
    let mut starts = rest.len();
    while let Some((at, word)) = words.next() {
        if wrapper.lines.contains(&word) {
            runs.lines
                .extend(words.next().map(|(_, line)| line.to_owned()));
        } else if wrapper.valued.contains(&word) {
            words.next();
        } else if word.len() > 1 && word.starts_with('-') {
            // An option that takes no value, `--` among them.
        } else if own > 0 {
            if first.take().is_some_and(|first| first != word) {
                return runs;
            }
            own -= 1;
        } else {
            starts = at;
            break;
        }
    }
    let command = rest.get(starts..).unwrap_or_default();
    if command.is_empty() {
        return runs;
    }
    if wrapper.own == Own::Line {
        runs.lines.push(command.join(" "));
    } else {
        runs.commands.push(command);
    }
    runs
}
