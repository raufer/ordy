// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fake machine that every test of this binary runs on: it answers each
//! program from a table, and reads files from a list.

mod machine;
pub(crate) mod perch;
mod source;
mod tree;

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use xtask::finding::Exit;
use xtask::system::{Invocation, Output, RunError, System};

use machine::Lock;
pub(crate) use tree::{
    HUBS, LEDGER, MANIFEST, MAP, PYTEST_REPORT, ROOT_MANIFEST, SURFACES, TOOLCHAIN, manifest,
    metadata, toolchain,
};

/// What the fake machine answers to one program.
#[derive(Clone)]
pub(crate) enum Answer {
    Exits(i32, String, String),
    Missing,
}

/// What git prints outside a repository.
pub(crate) const NOT_A_REPOSITORY: &str =
    "fatal: not a git repository (or any of the parent directories): .git\n";

pub(crate) fn exits(code: i32, stdout: &str) -> Answer {
    Answer::Exits(code, stdout.to_owned(), String::new())
}

/// A machine that answers each program from a table, the first key that the
/// command line contains winning, and records every command line it was given.
pub(crate) struct Fake {
    pub(crate) answers: Vec<(String, Answer)>,
    pub(crate) files: Vec<(PathBuf, String)>,
    ran: Mutex<Vec<String>>,
    clock: Instant,
    /// The environment the tool was started with.
    vars: Vec<(String, String)>,
    /// Every program it was asked to start, whole.
    started: Mutex<Vec<Invocation>>,
    /// The folders under which nothing can be written.
    unwritable: Vec<PathBuf>,
    /// Every file it was asked to write, with its text.
    written: Mutex<Vec<(PathBuf, String)>>,
    /// Every file it was asked to remove.
    removed: Mutex<Vec<PathBuf>>,
    /// What the tool finds on standard input; none when it cannot be read.
    input: Option<String>,
    /// What becomes of a lock that the tool asks for.
    lock: Lock,
    /// Each folder that is a link, or a second spelling, with where it
    /// leads; none when the machine cannot follow a path.
    leads: Option<Vec<(PathBuf, PathBuf)>>,
    /// The paths that are symbolic links.
    links: Vec<PathBuf>,
    /// The paths of the files that stand on the machine and that it cannot
    /// read as text.
    unread: Vec<PathBuf>,
    /// The program that runs, as the machine names it.
    executable: PathBuf,
}

/// The instant at which the fake's clock stands still. `Instant` has no other
/// constructor, and the value is never compared with the real time.
#[expect(
    clippy::disallowed_methods,
    reason = "read once, and the fake's clock never moves from it"
)]
fn fixed_instant() -> Instant {
    Instant::now()
}

impl Fake {
    /// A machine on which every tool is as pinned and finds nothing.
    pub(crate) fn clean() -> Self {
        let answers = [
            ("cargo metadata", exits(0, &metadata("0.13.6"))),
            // Outside a git repository: every stage runs.
            (
                "git rev-parse --show-toplevel",
                Answer::Exits(128, String::new(), NOT_A_REPOSITORY.to_owned()),
            ),
            (
                "rustc --version",
                exits(0, "rustc 1.100.0 (0ef1bc386 2026-11-09)\n"),
            ),
            (
                "nextest --version",
                exits(0, "cargo-nextest 0.9.152 (26ebeda79 2026-11-13)\n"),
            ),
            (
                "uv --version",
                exits(0, "uv 0.13.6 (329bf9448 2026-10-26)\n"),
            ),
            ("reuse --version", exits(0, "reuse, version 6.3.0\n")),
            ("deny --version", exits(0, "cargo-deny 0.21.0\n")),
            ("ast-grep --version", exits(0, "ast-grep 0.51.3\n")),
            ("zizmor --version", exits(0, "zizmor 1.32.0\n")),
            ("gitleaks --version", exits(0, "gitleaks version 8.30.1\n")),
            // The lint of the workflows finds nothing: its report holds no finding.
            ("zizmor --offline", exits(0, "[]\n")),
            ("node --version", exits(0, "v22.23.5\n")),
            ("maturin --version", exits(0, "maturin 1.16.0\n")),
            (
                "gh --version",
                exits(
                    0,
                    "gh version 2.92.0 (2026-04-28)\nhttps://github.com/cli/cli/releases/tag/v2.92.0\n",
                ),
            ),
            ("", exits(0, "")),
        ];
        Self {
            answers: answers
                .into_iter()
                .map(|(key, answer)| (key.to_owned(), answer))
                .collect(),
            files: [
                (PathBuf::from(MANIFEST), manifest("0.13.6")),
                (PathBuf::from(TOOLCHAIN), toolchain("1.100.0")),
                (PathBuf::from(ROOT_MANIFEST.0), ROOT_MANIFEST.1.to_owned()),
                (PathBuf::from(MAP.0), MAP.1.to_owned()),
                (PathBuf::from(LEDGER.0), LEDGER.1.to_owned()),
                (PathBuf::from(SURFACES.0), SURFACES.1.to_owned()),
            ]
            .into_iter()
            .chain(
                (HUBS.iter().chain(&perch::PERCH))
                    .map(|(path, text)| (PathBuf::from(path), (*text).to_owned())),
            )
            .collect(),
            ran: Mutex::new(Vec::new()),
            clock: fixed_instant(),
            vars: Vec::new(),
            started: Mutex::new(Vec::new()),
            unwritable: Vec::new(),
            written: Mutex::new(Vec::new()),
            removed: Mutex::new(Vec::new()),
            input: None,
            lock: Lock::Free,
            leads: Some(Vec::new()),
            links: Vec::new(),
            unread: Vec::new(),
            executable: PathBuf::from("/r/target/debug/xtask"),
        }
    }

    /// The same machine, answering `answer` to every command line holding `key`.
    pub(crate) fn answering(mut self, key: &str, answer: Answer) -> Self {
        self.answers.insert(0, (key.to_owned(), answer));
        self
    }

    pub(crate) fn with_file(mut self, path: &str, text: &str) -> Self {
        self.files.insert(0, (PathBuf::from(path), text.to_owned()));
        self
    }

    /// The same machine, holding each file of `recorded`: sections that each
    /// open with `=== <path from the root>`, and hold the file's text.
    pub(crate) fn holding(mut self, recorded: &str) -> Self {
        for section in recorded.split("=== ").skip(1) {
            let (path, text) = section.split_once('\n').unwrap_or((section, ""));
            self = self.with_file(&format!("/r/{path}"), text);
        }
        self
    }

    /// The same machine inside a git repository on `main`, whose change
    /// against `main` is `tracked` (`git diff --name-status -z`) and whose
    /// untracked files are `untracked` (`git ls-files -z`).
    pub(crate) fn in_git(self, tracked: &str, untracked: &str) -> Self {
        self.answering("git rev-parse --show-toplevel", exits(0, "/r\n"))
            .answering("quiet origin/main", exits(1, ""))
            .answering("quiet main", exits(0, "0123456789abcdef0123\n"))
            .answering("git merge-base", exits(0, "0123456789abcdef0123\n"))
            .answering("git diff --name-status", exits(0, tracked))
            .answering("git ls-files", exits(0, untracked))
            // The listing of every tracked path is not that of the untracked
            // files: it names no path, until a test gives it some.
            .answering("git ls-files -z --cached", exits(0, ""))
    }

    /// The same machine, on which nothing under `folder` can be written.
    pub(crate) fn unwritable(mut self, folder: &str) -> Self {
        self.unwritable.push(PathBuf::from(folder));
        self
    }

    /// The text last written to the file at `path`; none when it was not.
    pub(crate) fn written(&self, path: &str) -> Option<String> {
        let written = self.written.lock().ok()?;
        let last = written
            .iter()
            .rev()
            .find(|(file, _)| file == Path::new(path));
        last.map(|(_, text)| text.clone())
    }

    pub(crate) fn ran(&self, key: &str) -> bool {
        self.ran
            .lock()
            .is_ok_and(|ran| ran.iter().any(|line| line.contains(key)))
    }

    /// Every command line it was given that holds `key`.
    pub(crate) fn lines(&self, key: &str) -> Vec<String> {
        self.ran.lock().map_or_else(
            |_| Vec::new(),
            |ran| {
                ran.iter()
                    .filter(|line| line.contains(key))
                    .cloned()
                    .collect()
            },
        )
    }

    /// The same machine, with `name` set to `value` in the environment the
    /// tool is started with.
    pub(crate) fn with_var(mut self, name: &str, value: &str) -> Self {
        self.vars.push((name.to_owned(), value.to_owned()));
        self
    }

    /// What each program whose command line holds `key` found `name` set to,
    /// in the order they were started: what its invocation set, else nothing
    /// when its invocation took the variable away, else what the tool's own
    /// environment holds. A program is matched on its command line alone.
    pub(crate) fn found(&self, key: &str, name: &str) -> Vec<Option<String>> {
        self.started.lock().map_or_else(
            |_| Vec::new(),
            |started| {
                started
                    .iter()
                    .filter(|invocation| invocation.shown().contains(key))
                    .map(|invocation| {
                        let set = invocation.env.iter().rev().find(|(set, _)| set == name);
                        match set {
                            Some((_, value)) => Some(value.clone()),
                            None if invocation.unset.iter().any(|unset| unset == name) => None,
                            None => self.var(name),
                        }
                    })
                    .collect()
            },
        )
    }

    /// The folder that each program whose command line holds `key` was
    /// started in, in the order they were started.
    pub(crate) fn folders(&self, key: &str) -> Vec<PathBuf> {
        self.started.lock().map_or_else(
            |_| Vec::new(),
            |started| {
                started
                    .iter()
                    .filter(|invocation| invocation.shown().contains(key))
                    .map(|invocation| invocation.cwd.clone())
                    .collect()
            },
        )
    }

    /// Whether it was asked to remove the file at `path`.
    pub(crate) fn removed(&self, path: &str) -> bool {
        self.removed
            .lock()
            .is_ok_and(|removed| removed.iter().any(|file| file == Path::new(path)))
    }

    /// The same machine, whose running program is the one at `path`.
    pub(crate) fn running(mut self, path: &str) -> Self {
        self.executable = PathBuf::from(path);
        self
    }

    /// The same machine, on which the file at `path` is a symbolic link.
    pub(crate) fn linking(mut self, path: &str) -> Self {
        self.links.push(PathBuf::from(path));
        self
    }

    /// The same machine, on which a file stands at `path` that cannot be
    /// read as text.
    pub(crate) fn unread(mut self, path: &str) -> Self {
        self.unread.push(PathBuf::from(path));
        self
    }
}

impl System for Fake {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        let line = invocation.shown();
        if let Ok(mut ran) = self.ran.lock() {
            ran.push(line.clone());
        }
        if let Ok(mut started) = self.started.lock() {
            started.push(invocation.clone());
        }
        let answer = self
            .answers
            .iter()
            .find(|(key, _)| line.contains(key.as_str()));
        if let Some(found) = source::answered(&line, answer.map(|(key, _)| key.as_str())) {
            return Ok(found);
        }
        match answer.map(|(_, answer)| answer.clone()) {
            Some(Answer::Exits(code, stdout, stderr)) => Ok(Output {
                code: Some(code),
                stdout,
                stderr,
            }),
            Some(Answer::Missing) | None => Err(RunError::NotFound),
        }
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        if self.unread.iter().any(|file| file == path) {
            return Err("stream did not contain valid UTF-8".to_owned());
        }
        self.files
            .iter()
            .find(|(file, _)| file == path)
            .map(|(_, text)| text.clone())
            .ok_or_else(|| "No such file or directory".to_owned())
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        if let Ok(mut removed) = self.removed.lock() {
            removed.push(path.to_path_buf());
        }
        Ok(())
    }

    fn remove_folder(&self, folder: &Path) -> Result<(), String> {
        self.remove(folder)
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        if self
            .unwritable
            .iter()
            .any(|folder| path.starts_with(folder))
        {
            return Err("Permission denied".to_owned());
        }
        if let Ok(mut written) = self.written.lock() {
            written.push((path.to_path_buf(), text.to_owned()));
        }
        Ok(())
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        let mut entries: Vec<PathBuf> = self
            .files
            .iter()
            .map(|(file, _)| file)
            .chain(&self.unread)
            .filter_map(|file| {
                let rest = file.strip_prefix(directory).ok()?;
                let first = rest.components().next()?;
                Some(directory.join(first))
            })
            .collect();
        entries.sort();
        entries.dedup();
        entries
    }

    fn var(&self, name: &str) -> Option<String> {
        self.vars
            .iter()
            .rev()
            .find(|(var, _)| var == name)
            .map(|(_, value)| value.clone())
    }

    fn now(&self) -> Instant {
        self.clock
    }

    fn input(&self) -> Result<String, String> {
        self.input
            .clone()
            .ok_or_else(|| "Bad file descriptor".to_owned())
    }

    fn lock(&self, path: &Path, wait: Duration) -> Result<Option<Box<dyn Send>>, String> {
        self.locked(path, wait)
    }

    fn canonical(&self, path: &Path) -> Result<PathBuf, String> {
        self.led(path)
    }

    fn executable(&self) -> Result<PathBuf, String> {
        Ok(self.executable.clone())
    }

    fn is_link(&self, path: &Path) -> bool {
        self.links.iter().any(|link| link == path)
    }
}

/// What one run printed, and how it ended.
pub(crate) struct Run {
    pub(crate) exit: Exit,
    pub(crate) out: Vec<String>,
    pub(crate) err: Vec<String>,
}

pub(crate) fn run(line: &str, fake: &Fake) -> Run {
    let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = xtask::run(&args, fake, &mut out, &mut err);
    let lines = |bytes: Vec<u8>| {
        String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::to_owned)
            .collect()
    };
    Run {
        exit,
        out: lines(out),
        err: lines(err),
    }
}

/// The start of a finding's line, up to the line number: `[ID] path:line`.
pub(crate) fn heads(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|line| line.split_once(": ").map(|(head, _)| head.to_owned()))
        .collect()
}

pub(crate) fn tool_lines(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(String::as_str)
        .filter(|line| line.starts_with("tool `"))
        .collect()
}
