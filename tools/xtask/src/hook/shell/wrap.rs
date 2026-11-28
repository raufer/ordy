// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words that only wrap a program, each with its shape: which of its
//! options take the next word as their value, which give a shell a command
//! line, and which words of its own stand before the command.
//!
//! After a wrapping word the program is the first word that is neither its
//! option, an option's value, nor one of its own words: `echo`, in
//! `time echo git push`. An option that the shape does not list is read as
//! one that takes no value. `xargs` is one of them by the command that the
//! line writes after it: the words that it adds from its input when it
//! runs are not on the line. The command that `find` runs ends where
//! `find` ends it (`ended`).
//!
//! A script that the line runs wraps the words after it too, since a script
//! may run its arguments, as a helper does that makes a command act under
//! another account. A shell that is given a script is read by
//! [`given`]. A script that is run by its own name is known by its name's
//! ending, a `.` and the name of a shell, and the command is what follows
//! its own leading options ([`past_scripts`]); a value of such an option
//! is taken for the program, so a command of git or of cargo behind it is
//! not found. A call of `gh` is looked for at every later place, as the
//! head of the guard says.

/// Says where the command stands after a wrapping word's options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own {
    /// After this many words of the wrapper's own: a duration, a file.
    Words(usize),
    /// After the wrapper's own word and this many more, as in
    /// `run <toolchain>`; with another first word it runs nothing.
    After(&'static str, usize),
    /// After each of these words, wherever it stands, up to the word that
    /// ends its command (`ended`): `-exec`.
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
pub const WRAPPERS: [Wrapper; 37] = [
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
    word(
        "xargs",
        &[
            "-a",
            "--arg-file",
            "-d",
            "--delimiter",
            "-E",
            "-I",
            "-J",
            "-L",
            "-n",
            "--max-args",
            "-P",
            "--max-procs",
            "-R",
            "-S",
            "-s",
            "--max-chars",
            "--process-slot-var",
        ],
        0,
    ),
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
            for (at, mark) in rest
                .iter()
                .enumerate()
                .filter(|(_, word)| marks.contains(word))
            {
                let after = rest.get(at + 1..).unwrap_or_default();
                runs.commands.push(ended(mark, after));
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

/// Returns the words of the command that `mark`, one of `find`'s words
/// that run a command, is given in `after`: those before the word `;`,
/// which ends the command, or before a `+` that stands right after `{}`,
/// which ends the command of `-exec` and of `-execdir` alone; and every
/// word where neither stands.
fn ended<'a>(mark: &str, after: &'a [&'a str]) -> &'a [&'a str] {
    let gathers = mark.starts_with("-exec");
    let mut before = "";
    let end = after.iter().position(|word| {
        let ends = *word == ";" || (gathers && *word == "+" && before == "{}");
        before = word;
        ends
    });
    after.get(..end.unwrap_or(after.len())).unwrap_or_default()
}

/// The options of a shell that take the next word as their value.
const OF_A_SHELL: [&str; 6] = ["-o", "+o", "-O", "+O", "--rcfile", "--init-file"];

/// How many places after a shell's options a command may start at: the
/// first word, the word after it, and the word after that.
const PLACES: usize = 3;

/// Returns each run of words that a shell may run as a command of their
/// own, given the words after the shell: from the first word that is no
/// option of the shell and no option's value, from the word after it, and
/// from the word after that. The first is where the arguments of a script
/// start that the shell reads from standard input; the second, where those
/// of a script file start, and the name that the text after `-c` is given;
/// the third, where the arguments of that text start.
#[must_use]
pub fn given<'a>(rest: &'a [&'a str]) -> Vec<&'a [&'a str]> {
    let words = operands(rest);
    (0..PLACES)
        .filter_map(|at| words.get(at..))
        .filter(|command| !command.is_empty())
        .collect()
}

/// Returns the words after a shell from the first that is no option of the
/// shell and no option's value: its script, or the text after `-c`, and
/// what that is given.
#[must_use]
pub fn operands<'a>(rest: &'a [&'a str]) -> &'a [&'a str] {
    let mut words = rest.iter().enumerate();
    let mut first = rest.len();
    while let Some((at, word)) = words.next() {
        if OF_A_SHELL.contains(word) {
            words.next();
        } else if !word.starts_with(['-', '+']) {
            first = at;
            break;
        }
    }
    rest.get(first..).unwrap_or_default()
}

/// Returns `words` from the first word that is no script run by its own
/// name and none of the options that follow one: what such scripts are
/// given to run, however many of them stand in a row.
#[must_use]
pub fn past_scripts<'a>(mut words: &'a [&'a str]) -> &'a [&'a str] {
    while let Some((first, rest)) = words.split_first() {
        let name = first.rsplit('/').next().unwrap_or(first);
        if !is_script(&name.to_ascii_lowercase()) {
            break;
        }
        words = past_options(rest);
    }
    words
}

/// Whether `name`, a word's last part in small letters, names a script of a
/// shell by its ending: a `.` and one of [`SHELLS`](super::SHELLS).
fn is_script(name: &str) -> bool {
    super::SHELLS.iter().any(|shell| {
        name.strip_suffix(shell)
            .is_some_and(|stem| stem.ends_with('.'))
    })
}

/// Returns `rest` from its first word that is no option: a word that opens
/// with a dash and holds more.
fn past_options<'a>(rest: &'a [&'a str]) -> &'a [&'a str] {
    let options = rest
        .iter()
        .take_while(|word| word.len() > 1 && word.starts_with('-'))
        .count();
    rest.get(options..).unwrap_or_default()
}
