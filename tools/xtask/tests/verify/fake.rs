// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fake machine that every test of this binary runs on: it answers each
//! program from a table, and reads files from a list.

use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use xtask::finding::Exit;
use xtask::system::{Invocation, Output, RunError, System};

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
}

/// What the fake machine answers to a lock that the tool asks for.
#[derive(Clone, Copy)]
enum Lock {
    /// The tool has it at once.
    Free,
    /// Another holder keeps it for all of the wait.
    Held,
    /// The file cannot be made.
    Fails,
}

pub(crate) const MANIFEST: &str = "/r/tools/xtask/Cargo.toml";

/// What `cargo metadata --no-deps` prints of the tree: `xtask` alone, with
/// its library, its binary and its test binary, and `uv_pin` as `uv`'s pin
/// beside the others.
pub(crate) fn metadata(uv_pin: &str) -> String {
    format!(
        r#"{{"packages":[{{"name":"xtask","manifest_path":"{MANIFEST}","dependencies":[],"targets":[{{"name":"xtask","kind":["lib"]}},{{"name":"xtask","kind":["bin"]}},{{"name":"verify","kind":["test"]}}],"metadata":{{"pins":{{"cargo-nextest":"0.9.152","uv":"{uv_pin}","reuse":"6.3.0","cargo-deny":"0.21.0","ast-grep":"0.51.3"}}}}}}],"workspace_root":"/r","target_directory":"/r/target","version":1}}"#
    )
}

pub(crate) fn manifest(uv_pin: &str) -> String {
    format!(
        "[package]\nname = \"xtask\"\n\n[package.metadata.pins]\ncargo-nextest = \"0.9.152\"\nuv = \"{uv_pin}\"\nreuse = \"6.3.0\"\ncargo-deny = \"0.21.0\"\nast-grep = \"0.51.3\"\n"
    )
}

/// The toolchain file, the compiler's one pin.
pub(crate) const TOOLCHAIN: &str = "/r/rust-toolchain.toml";

pub(crate) fn toolchain(channel: &str) -> String {
    format!("# The compiler's pin.\n[toolchain]\nchannel = \"{channel}\"\n")
}

/// The root manifest and the map, as the tree holds them, which the map lint
/// reads.
pub(crate) const ROOT_MANIFEST: (&str, &str) =
    ("/r/Cargo.toml", include_str!("../../../../Cargo.toml"));
pub(crate) const MAP: (&str, &str) = (
    "/r/crates/map.toml",
    include_str!("../../../../crates/map.toml"),
);

/// The ledger of the upstream tests, which the upstream lint reads: on the
/// clean machine it holds no row, and `upstream/` holds no copy.
pub(crate) const LEDGER: (&str, &str) = ("/r/upstream/ledger.toml", "");

/// The report that pytest writes of the Python member's suite: where
/// `verify` reads it, and the text of one whose one case passed. The clean
/// machine holds no Python member, and so no report.
pub(crate) const PYTEST_REPORT: (&str, &str) = (
    "/r/target/xtask/pytest/python.xml",
    r#"<?xml version="1.0" encoding="utf-8"?><testsuites name="pytest tests"><testsuite name="pytest" errors="0" failures="0" skipped="0" tests="1"><testcase classname="tests.test_one" name="test_one" file="tests/test_one.py" line="3" /></testsuite></testsuites>"#,
);

/// The hubs of the fake tree, each in the form that the lints on hubs hold:
/// the root, the members `crates`, `tools` and `upstream` that the tree
/// holds, and the tool, with the first doc line of the tool, which its hub
/// and the map above it take.
pub(crate) const HUBS: [(&str, &str); 6] = [
    (
        "/r/AGENTS.md",
        "The fake tree.\n\n## Map\n\n<!-- begin generated map -->\n- [`crates/`](crates/AGENTS.md): the workspace.\n- [`tools/`](tools/AGENTS.md): the tools.\n- [`upstream/`](upstream/AGENTS.md): the upstream tests.\n<!-- end generated map -->\n",
    ),
    (
        "/r/upstream/AGENTS.md",
        "The upstream tests.\n\n## Language\n\nOwns: no word.\n",
    ),
    (
        "/r/crates/AGENTS.md",
        "The workspace.\n\n## Language\n\nOwns: no word.\n",
    ),
    (
        "/r/tools/AGENTS.md",
        "The tools.\n\n## Map\n\n<!-- begin generated map -->\n- [`xtask/`](xtask/AGENTS.md): the tool.\n<!-- end generated map -->\n",
    ),
    (
        "/r/tools/xtask/AGENTS.md",
        "The tool.\n\n## Language\n\nOwns: no word.\n",
    ),
    ("/r/tools/xtask/src/lib.rs", "//! The tool.\n"),
];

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
            ]
            .into_iter()
            .chain(
                HUBS.iter()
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

    /// The same machine, with `text` on the tool's standard input.
    pub(crate) fn with_input(mut self, text: &str) -> Self {
        self.input = Some(text.to_owned());
        self
    }

    /// The same machine, on which another holder keeps every lock for all of
    /// the wait.
    pub(crate) fn with_lock_held(mut self) -> Self {
        self.lock = Lock::Held;
        self
    }

    /// The same machine, on which the folder `from` leads to `to`: a link, or
    /// a second spelling of it on a volume that ignores case.
    pub(crate) fn with_link(mut self, from: &str, to: &str) -> Self {
        if let Some(leads) = &mut self.leads {
            leads.push((PathBuf::from(from), PathBuf::from(to)));
        }
        self
    }

    /// The same machine, which cannot say where a path leads.
    pub(crate) fn with_no_way_to_follow_a_path(mut self) -> Self {
        self.leads = None;
        self
    }

    /// The same machine, on which no lock's file can be made.
    pub(crate) fn with_lock_failing(mut self) -> Self {
        self.lock = Lock::Fails;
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

    /// The same machine, on which the file at `path` is a symbolic link.
    pub(crate) fn linking(mut self, path: &str) -> Self {
        self.links.push(PathBuf::from(path));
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
            .filter_map(|(file, _)| {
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
        if let Ok(mut ran) = self.ran.lock() {
            ran.push(format!("lock {} {}s", path.display(), wait.as_secs()));
        }
        match self.lock {
            Lock::Free => Ok(Some(Box::new(()))),
            Lock::Held => Ok(None),
            Lock::Fails => Err("Permission denied".to_owned()),
        }
    }

    /// A path from `/r` when it is not absolute, with its links followed and
    /// `.` and `..` taken out.
    fn canonical(&self, path: &Path) -> Result<PathBuf, String> {
        let leads = self
            .leads
            .as_ref()
            .ok_or_else(|| "Operation not permitted".to_owned())?;
        let mut real = PathBuf::new();
        for part in Path::new("/r").join(path).components() {
            match part {
                Component::ParentDir => {
                    real.pop();
                }
                Component::CurDir => {}
                Component::RootDir | Component::Prefix(_) | Component::Normal(_) => {
                    real.push(part);
                }
            }
            if let Some((_, to)) = leads.iter().find(|(from, _)| *from == real) {
                real.clone_from(to);
            }
        }
        Ok(real)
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
