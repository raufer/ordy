// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a stage asks of the machine, as one value: run a program, read, write,
//! list and remove files, read a variable, read the clock, read standard
//! input, hold a lock, say where a path leads.
//!
//! [`OsSystem`] is the machine itself. The crate's tests pass a fake, so that
//! no test starts a program, touches a file or reads the time.

use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// Holds one program to run: what, with which arguments, where, and with which
/// variables added to the environment it inherits, and which taken from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    /// The program, as found on `PATH`, or a path to it.
    pub program: String,
    /// The arguments, in order.
    pub args: Vec<String>,
    /// The directory it runs in.
    pub cwd: PathBuf,
    /// Variables set for this program alone.
    pub env: Vec<(String, String)>,
    /// Variables of the environment it inherits that this program starts
    /// without. A variable that `env` sets is set all the same.
    pub unset: Vec<String>,
}

impl Invocation {
    /// Returns an invocation of `program` with `args`, run in `cwd`.
    #[must_use]
    pub fn new(program: &str, args: &[&str], cwd: &Path) -> Self {
        Self {
            program: program.to_owned(),
            args: args.iter().map(|arg| (*arg).to_owned()).collect(),
            cwd: cwd.to_path_buf(),
            env: Vec::new(),
            unset: Vec::new(),
        }
    }

    /// Returns this invocation with one more variable set.
    #[must_use]
    pub fn with_env(mut self, name: &str, value: &str) -> Self {
        self.env.push((name.to_owned(), value.to_owned()));
        self
    }

    /// Returns this invocation, started without one more variable of the
    /// environment it inherits.
    #[must_use]
    pub fn without_env(mut self, name: &str) -> Self {
        self.unset.push(name.to_owned());
        self
    }

    /// Returns the command line as a person would type it, the program named
    /// without its folder.
    #[must_use]
    pub fn shown(&self) -> String {
        let mut words = vec![self.name()];
        words.extend(self.args.iter().cloned());
        words.join(" ")
    }

    /// Returns the program and the words before its first option, such as
    /// `cargo nextest run`: the command's name.
    #[must_use]
    pub fn short(&self) -> String {
        let mut words = vec![self.name()];
        words.extend(
            self.args
                .iter()
                .take_while(|arg| !arg.starts_with('-'))
                .cloned(),
        );
        words.join(" ")
    }

    /// Returns the program's name, without its folder.
    #[must_use]
    pub fn name(&self) -> String {
        Path::new(&self.program).file_name().map_or_else(
            || self.program.clone(),
            |name| name.to_string_lossy().into_owned(),
        )
    }
}

/// Holds what a program that ran left behind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    /// The exit code; `None` when a signal ended the program.
    pub code: Option<i32>,
    /// Its standard output, decoded as UTF-8 with replacement.
    pub stdout: String,
    /// Its standard error, decoded the same way.
    pub stderr: String,
}

impl Output {
    /// Returns whether the program exited with code 0.
    #[must_use]
    pub fn succeeded(&self) -> bool {
        self.code == Some(0)
    }

    /// Returns what a tool last said: the last line of standard error that
    /// opens with `error`, else its last line with text, else standard
    /// output's last line with text.
    #[must_use]
    pub fn last_words(&self) -> String {
        let last = |text: &str, wanted: fn(&str) -> bool| {
            text.lines()
                .rev()
                .map(str::trim)
                .find(|line| !line.is_empty() && wanted(line))
                .map(str::to_owned)
        };
        last(&self.stderr, |line| line.starts_with("error"))
            .or_else(|| last(&self.stderr, |_| true))
            .or_else(|| last(&self.stdout, |_| true))
            .unwrap_or_default()
    }
}

/// Names why a program did not start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// No program of that name is on `PATH`.
    NotFound,
    /// The program exists and could not start; the text is the system's reason.
    Refused(String),
}

/// What a stage may ask of the machine. The one value that every stage gets.
pub trait System: Sync {
    /// Runs a program to its end and returns what it printed.
    ///
    /// # Errors
    ///
    /// Returns [`RunError`] when the program could not start.
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError>;

    /// Returns a file's text.
    ///
    /// # Errors
    ///
    /// Returns the system's reason when the file cannot be read.
    fn read(&self, path: &Path) -> Result<String, String>;

    /// Removes a file; a file that does not exist is already removed.
    ///
    /// # Errors
    ///
    /// Returns the system's reason when the file exists and stays.
    fn remove(&self, path: &Path) -> Result<(), String>;

    /// Writes `text` to a file, making the folders above it first.
    ///
    /// # Errors
    ///
    /// Returns the system's reason when the file cannot be written.
    fn write(&self, path: &Path, text: &str) -> Result<(), String>;

    /// Returns the entries of a directory, sorted; none when it cannot be read.
    fn list(&self, directory: &Path) -> Vec<PathBuf>;

    /// Returns a variable of the environment this program was started with.
    fn var(&self, name: &str) -> Option<String>;

    /// Returns the time now, for the notes that say how long a stage took.
    fn now(&self) -> Instant;

    /// Returns everything this program was given on standard input. A
    /// machine that does not say how gives none.
    ///
    /// # Errors
    ///
    /// Returns the system's reason when it cannot be read.
    fn input(&self) -> Result<String, String> {
        Err("this machine gives no standard input".to_owned())
    }

    /// Returns the exclusive lock on the file at `path`, held until the value
    /// is dropped, or `None` when another holder kept it for all of `wait`.
    /// It never waits longer than `wait`. A machine that does not say how
    /// holds no lock, and says so: it never gives one that locks nothing.
    ///
    /// # Errors
    ///
    /// Returns the system's reason when the file cannot be made or locked.
    fn lock(&self, _path: &Path, _wait: Duration) -> Result<Option<Box<dyn Send>>, String> {
        Err("this machine holds no lock".to_owned())
    }

    /// Returns where `path` leads: absolute, every link followed, every `.`
    /// and `..` taken out, and each part that exists in the case the volume
    /// stores it in. A part that does not exist yet is kept as written. A
    /// machine that does not say how cannot tell, and says so.
    ///
    /// # Errors
    ///
    /// Returns the system's reason when the path cannot be followed.
    fn canonical(&self, _path: &Path) -> Result<PathBuf, String> {
        Err("this machine cannot say where a path leads".to_owned())
    }
}

/// The machine itself: programs, files, the environment and the clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsSystem;

impl System for OsSystem {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        let output = command(invocation).output().map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                RunError::NotFound
            } else {
                RunError::Refused(error.to_string())
            }
        })?;
        Ok(Output {
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        std::fs::read_to_string(path).map_err(|error| error.to_string())
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        std::fs::write(path, text).map_err(|error| error.to_string())
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return Vec::new();
        };
        // An entry that cannot be read is left out, as the documented answer
        // for a directory that cannot be read is no entry at all.
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .collect();
        paths.sort();
        paths
    }

    fn var(&self, name: &str) -> Option<String> {
        // A value that is not Unicode cannot name a program or a directory
        // that a command line is built from, so it counts as unset.
        std::env::var(name).ok()
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the tool's one clock: every stage reads the time through `System`"
    )]
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn input(&self) -> Result<String, String> {
        io::read_to_string(io::stdin()).map_err(|error| error.to_string())
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the tool's one wait: the lock is tried again after a pause, until the time given"
    )]
    fn lock(&self, path: &Path, wait: Duration) -> Result<Option<Box<dyn Send>>, String> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)
            .map_err(|error| error.to_string())?;
        let started = self.now();
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(Box::new(file))),
                Err(std::fs::TryLockError::WouldBlock) => {}
                Err(std::fs::TryLockError::Error(error)) => return Err(error.to_string()),
            }
            if self.now().saturating_duration_since(started) >= wait {
                return Ok(None);
            }
            std::thread::sleep(LOCK_PAUSE);
        }
    }

    fn canonical(&self, path: &Path) -> Result<PathBuf, String> {
        followed(path)
    }
}

/// Returns where `path` leads on this machine: the longest part of it that
/// exists, as the system resolves it, then the rest as written, less `.` and
/// `..`.
fn followed(path: &Path) -> Result<PathBuf, String> {
    let parts: Vec<Component> = path.components().collect();
    for held in (0..=parts.len()).rev() {
        let (existing, rest) = parts.split_at(held);
        let prefix: PathBuf = existing.iter().collect();
        let start = if prefix.as_os_str().is_empty() {
            Path::new(".")
        } else {
            prefix.as_path()
        };
        match std::fs::canonicalize(start) {
            Ok(mut real) => {
                for part in rest {
                    match part {
                        Component::ParentDir => {
                            real.pop();
                        }
                        Component::Normal(name) => real.push(name),
                        Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
                    }
                }
                return Ok(real);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Err(format!("no part of `{}` exists", path.display()))
}

/// How long [`OsSystem`] pauses between two tries of a lock that is held.
const LOCK_PAUSE: Duration = Duration::from_millis(100);

/// Returns the command that starts `invocation`'s program: in its directory,
/// in the environment this program was started with, less the variables the
/// invocation takes from it, then with those it sets.
fn command(invocation: &Invocation) -> Command {
    let mut command = Command::new(&invocation.program);
    command.args(&invocation.args).current_dir(&invocation.cwd);
    for name in &invocation.unset {
        command.env_remove(name);
    }
    command.envs(invocation.env.iter().map(|(name, value)| (name, value)));
    command
}

#[cfg(test)]
mod tests {
    use super::{Invocation, OsSystem, Output, RunError, System, command};
    use std::ffi::OsStr;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    /// The machine starts a program without the variables that its invocation
    /// takes from the environment, and with those it sets.
    ///
    /// Scenario: an invocation takes `GOLDENS` and `EDITOR` from the
    /// environment, and sets `EDITOR` and `RUSTDOCFLAGS`; the command that
    /// would start it is built, and no program is started.
    ///
    /// Expected behavior:
    /// - the command removes `GOLDENS` from the environment it inherits;
    /// - `EDITOR`, taken and set, is set, and so is `RUSTDOCFLAGS`;
    /// - the command changes no other variable.
    #[test]
    fn a_program_starts_without_the_variables_its_invocation_takes_from_the_environment() {
        let invocation = Invocation::new("cargo", &["test"], Path::new("/r"))
            .with_env("EDITOR", "ed")
            .without_env("GOLDENS")
            .without_env("EDITOR")
            .with_env("RUSTDOCFLAGS", "-D warnings");

        let command = command(&invocation);

        let changed: Vec<(&OsStr, Option<&OsStr>)> = command.get_envs().collect();
        assert_eq!(
            changed,
            [
                (OsStr::new("EDITOR"), Some(OsStr::new("ed"))),
                (OsStr::new("GOLDENS"), None),
                (OsStr::new("RUSTDOCFLAGS"), Some(OsStr::new("-D warnings"))),
            ]
        );
    }

    /// A machine that states no standard input, no lock and no way to follow
    /// a path gives none, and never a lock that locks nothing.
    ///
    /// Scenario: a machine that states only what every machine must, asked
    /// for its standard input, for a lock, and for where a path leads.
    ///
    /// Expected behavior:
    /// - the input is an error that says the machine gives none;
    /// - the lock is an error that says the machine holds none, and neither
    ///   a lock that was had nor one that another holder kept;
    /// - the path is an error that says the machine cannot tell, and never
    ///   the path as written.
    #[test]
    fn a_machine_that_states_none_gives_no_input_no_lock_and_no_path() {
        struct Bare;
        impl System for Bare {
            fn run(&self, _invocation: &Invocation) -> Result<Output, RunError> {
                Err(RunError::NotFound)
            }
            fn read(&self, _path: &Path) -> Result<String, String> {
                Err(String::new())
            }
            fn remove(&self, _path: &Path) -> Result<(), String> {
                Ok(())
            }
            fn write(&self, _path: &Path, _text: &str) -> Result<(), String> {
                Ok(())
            }
            fn list(&self, _directory: &Path) -> Vec<PathBuf> {
                Vec::new()
            }
            fn var(&self, _name: &str) -> Option<String> {
                None
            }
            fn now(&self) -> Instant {
                OsSystem.now()
            }
        }

        assert_eq!(
            Bare.input(),
            Err("this machine gives no standard input".to_owned())
        );
        assert_eq!(
            Bare.lock(Path::new("/l"), Duration::ZERO)
                .map(|held| held.is_some()),
            Err("this machine holds no lock".to_owned())
        );
        assert_eq!(
            Bare.canonical(Path::new("/a/../b")),
            Err("this machine cannot say where a path leads".to_owned())
        );
    }

    /// An invocation is shown as a person would type it, with the program's name alone.
    ///
    /// Scenario: an invocation of `/t/bin/cargo` with the arguments `nextest`, `run` and `--workspace` is shown whole, and then by its command's name.
    ///
    /// Expected behavior:
    /// - shown whole, it is `cargo nextest run --workspace`, the program without its folder;
    /// - its command's name is `cargo nextest run`, the words before its first option.
    #[test]
    fn an_invocation_is_shown_as_typed_with_the_program_s_name() {
        let invocation = Invocation::new(
            "/t/bin/cargo",
            &["nextest", "run", "--workspace"],
            Path::new("/r"),
        );

        assert_eq!(invocation.shown(), "cargo nextest run --workspace");
        assert_eq!(invocation.short(), "cargo nextest run");
    }

    /// The last words of a tool are the last line of its standard error that opens with `error`.
    ///
    /// Scenario: the last words are asked of a program that ended with code 101; its standard error holds `first`, then `` error: no such command: `nextest` ``, a blank line and `help: find a package`, and its standard output holds `out`.
    ///
    /// Expected behavior:
    /// - the last words are `` error: no such command: `nextest` ``: neither the line of help after it, which is the last line with text, nor the line of standard output.
    #[test]
    fn the_last_words_are_the_last_line_with_text() {
        let output = Output {
            code: Some(101),
            stdout: "out\n".to_owned(),
            stderr: "first\nerror: no such command: `nextest`\n\nhelp: find a package\n".to_owned(),
        };

        assert_eq!(output.last_words(), "error: no such command: `nextest`");
    }

    /// With no standard error, the last words come from standard output.
    ///
    /// Scenario: the last words are asked of a program that ended with code 1; its standard error is empty, and its standard output holds the one line `only here`.
    ///
    /// Expected behavior:
    /// - the last words are `only here`.
    #[test]
    fn with_no_standard_error_the_last_words_come_from_standard_output() {
        let output = Output {
            code: Some(1),
            stdout: "only here\n".to_owned(),
            stderr: String::new(),
        };

        assert_eq!(output.last_words(), "only here");
    }
}
