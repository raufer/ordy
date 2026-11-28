// SPDX-License-Identifier: MIT OR Apache-2.0
//! The shim itself, `.claude/hooks/hook.sh`, run under `sh` with a recorded
//! input on standard input. These are the one place where a test of the
//! tool starts a program: the shim is what the harness starts before every
//! command, and only a run of it holds what it does.
//!
//! Each test makes a folder under cargo's own folder for tests and removes
//! it. In it stand a checkout that is a plain folder, a `git` that answers
//! what the shim asks of git, a program at the cache's path that records
//! that it was started and prints a reply, and where a test needs one a
//! `cargo`. `HOME` and `XDG_CACHE_HOME` point into it. No test waits on a
//! nap of the machine's own: the folder's `sleep` ends the shim that calls
//! it, and a test in which the shim naps puts a `sleep` of its own there
//! that says how long.
//!
//! One file is written beside those folders and left there: the one program
//! that every stand-in is a link to ([`stand_in`]). A machine may take a
//! second to judge a program that it has not started before, and takes none
//! for a link to one it has; a test has four seconds.

use std::fs;
use std::io::{self, Read};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

mod builds;
mod called;
mod clock;
mod empty;
mod gh;
mod guards;
mod locks;
mod logs;
mod missing;
mod passes;
mod stops;
mod takers;
mod watch;

/// The shim, as the repository holds it.
pub(crate) const SHIM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.claude/hooks/hook.sh");

/// The key that the stand-in `git` gives the tool's sources.
pub(crate) const KEY: &str = "aaaa-bbbb";

/// The programs of the machine that a build or a stop needs beside the
/// stand-ins: `mkdir`, `tar`, `cp`, `mv`, `rm`, `find`, `sleep`, and for a
/// test's own lock `touch` and `date`.
pub(crate) const MACHINE: &str = "/usr/bin:/bin";

/// Returns the one program that every stand-in is a link to: it runs the
/// lines kept beside the name it was started by, in the file of that name
/// and `.do`. A test's process looks for it once, whichever of its threads
/// asks first.
///
/// # Errors
///
/// Returns the machine's error when the program cannot be written.
fn stand_in() -> io::Result<PathBuf> {
    static MADE: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    MADE.get_or_init(|| written().map_err(|error| error.to_string()))
        .clone()
        .map_err(io::Error::other)
}

/// Writes the one program where it is not there yet, under a name of this
/// process's own that then takes its place, so that no process starts a
/// file that another still writes.
fn written() -> io::Result<PathBuf> {
    let text = "#!/bin/sh\n. \"$0.do\"\n";
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("hook-stand-in.sh");
    if fs::read_to_string(&path).is_ok_and(|held| held == text) {
        return Ok(path);
    }
    let fresh = path.with_extension(std::process::id().to_string());
    fs::write(&fresh, text)?;
    fs::set_permissions(&fresh, fs::Permissions::from_mode(0o755))?;
    fs::rename(&fresh, &path)?;
    Ok(path)
}

/// A folder that one test makes, with its stand-ins, and removes.
pub(crate) struct Scratch {
    root: PathBuf,
}

/// What one run of the shim left: its exit, and what it printed.
pub(crate) struct Ran {
    pub(crate) code: Option<i32>,
    pub(crate) out: String,
    pub(crate) err: String,
}

impl Scratch {
    /// Makes the folder `name`, with a checkout, the folder that `git`
    /// exports as the commit, a `git` that answers for both, a `sleep` that
    /// records in the file `napped` that it was called and ends the shim
    /// that called it, and an empty folder to stand for a `PATH` with
    /// nothing on it.
    ///
    /// # Errors
    ///
    /// Returns the machine's error when the folder cannot be made.
    pub(crate) fn new(name: &str) -> io::Result<Self> {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("hook")
            .join(name);
        if root.exists() {
            fs::remove_dir_all(&root)?;
        }
        let scratch = Self { root };
        for folder in [
            "checkout/tools/xtask/src",
            "export",
            "bin",
            "nothing",
            "cache",
        ] {
            fs::create_dir_all(scratch.path(folder))?;
        }
        scratch.program_on_path(
            "git",
            &format!(
                "case \"$*\" in\n*'rev-parse --show-toplevel'*) printf '%s\\n' '{}' aaaa bbbb cccc ;;\n*archive*) tar -cf - -C '{}' . ;;\nesac\n",
                scratch.path("checkout").display(),
                scratch.path("export").display(),
            ),
        )?;
        scratch.program_on_path(
            "sleep",
            &format!(
                "echo napped >> '{}'\nkill \"$PPID\"\n",
                scratch.path("napped").display()
            ),
        )?;
        Ok(scratch)
    }

    /// The path of `rest` inside the folder.
    pub(crate) fn path(&self, rest: &str) -> PathBuf {
        self.root.join(rest)
    }

    /// The folder that stands for the cache's folder of built programs.
    pub(crate) fn built(&self) -> PathBuf {
        self.path("cache/ordy/xtask")
    }

    /// Makes `path` a program that runs the lines of `body` under `sh`:
    /// the lines are kept beside it, and the name is a link to the one
    /// program of [`stand_in`].
    fn script(path: &Path, body: &str) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut lines = path.as_os_str().to_owned();
        lines.push(".do");
        fs::write(lines, body)?;
        if path.symlink_metadata().is_ok() {
            fs::remove_file(path)?;
        }
        symlink(stand_in()?, path)
    }

    /// Puts a stand-in for the program `name` on the scratch `PATH`.
    ///
    /// # Errors
    ///
    /// Returns the machine's error when the script cannot be written.
    pub(crate) fn program_on_path(&self, name: &str, body: &str) -> io::Result<()> {
        Self::script(&self.path("bin").join(name), body)
    }

    /// Puts at the cache's path a stand-in for the tool: it takes its
    /// input, records its arguments in the file `started`, or in the file
    /// of that name and the ending that `HOOK_TEST_RECORD` gives, then runs
    /// `then`.
    ///
    /// # Errors
    ///
    /// Returns the machine's error when the script cannot be written.
    pub(crate) fn tool(&self, then: &str) -> io::Result<()> {
        Self::script(
            &self.program(),
            &format!(
                "while IFS= read -r line; do :; done\necho \"$*\" >> '{}'\"${{HOOK_TEST_RECORD:-}}\"\n{then}\n",
                self.path("started").display()
            ),
        )
    }

    /// Where the shim looks for the built program.
    pub(crate) fn program(&self) -> PathBuf {
        self.built().join(KEY).join("xtask")
    }

    /// Every command line that the stand-in for the tool was started with.
    pub(crate) fn started(&self) -> Vec<String> {
        fs::read_to_string(self.path("started"))
            .map_or_default(|text| text.lines().map(str::to_owned).collect())
    }

    /// Whether the stand-in for the tool was started by a run that gave
    /// `ending` as its `HOOK_TEST_RECORD`.
    pub(crate) fn recorded(&self, ending: &str) -> bool {
        self.path(&format!("started{ending}")).exists()
    }

    /// The `PATH` that holds the stand-ins alone.
    pub(crate) fn stand_ins(&self) -> String {
        self.path("bin").display().to_string()
    }

    /// The `PATH` that holds the stand-ins, then the machine's programs.
    pub(crate) fn with_machine(&self) -> String {
        format!("{}:{MACHINE}", self.stand_ins())
    }

    /// The `PATH` that holds nothing.
    pub(crate) fn nothing(&self) -> String {
        self.path("nothing").display().to_string()
    }

    /// Runs the shim for `event` in the checkout, with `input` on standard
    /// input, `path` as its `PATH`, the scratch cache, and `vars` after
    /// them; a variable given an empty value is left unset. `event` may
    /// hold more words after the event's own, each cut at a blank.
    ///
    /// # Errors
    ///
    /// Returns the machine's error when `/bin/sh` cannot start or be fed.
    pub(crate) fn run(
        &self,
        event: &str,
        input: &str,
        path: &str,
        vars: &[(&str, &str)],
    ) -> io::Result<Ran> {
        self.run_in(&self.path("checkout"), event, input, path, vars)
    }

    /// Runs the shim as [`Scratch::run`] does, in the folder `cwd`.
    ///
    /// # Errors
    ///
    /// Returns the machine's error when `/bin/sh` cannot start or be fed.
    pub(crate) fn run_in(
        &self,
        cwd: &Path,
        event: &str,
        input: &str,
        path: &str,
        vars: &[(&str, &str)],
    ) -> io::Result<Ran> {
        let mut command = self.shell(cwd, path, vars);
        command
            .arg(SHIM)
            .args(event.split(' '))
            .stdin(self.input(input)?);
        let output = command.spawn()?.wait_with_output()?;
        Ok(Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    /// Writes `input` to a file of its own in the folder, and opens it for
    /// the shim's standard input. A file, and not a pipe, so that the shim
    /// reads its input to its end whatever else runs: where a pipe's end and
    /// the mark that keeps it from a program are set in two steps, as on
    /// macOS, a program that a test starts at the same moment may be given
    /// that end and hold it, and the shim would wait for that program.
    ///
    /// # Errors
    ///
    /// Returns the machine's error when the file cannot be written or read.
    fn input(&self, input: &str) -> io::Result<fs::File> {
        static INPUTS: AtomicUsize = AtomicUsize::new(0);
        let at = INPUTS.fetch_add(1, Ordering::Relaxed);
        let path = self.path(&format!("input-{at}"));
        fs::write(&path, input)?;
        fs::File::open(path)
    }

    /// A start of `/bin/sh` in `cwd` with the three streams piped, `path`
    /// as its `PATH`, the scratch cache, and `vars` after them; a variable
    /// given an empty value is left unset.
    fn shell(&self, cwd: &Path, path: &str, vars: &[(&str, &str)]) -> Command {
        let mut command = Command::new("/bin/sh");
        command
            .current_dir(cwd)
            .env_clear()
            .env("PATH", path)
            .env("HOME", self.path("home"))
            .env("XDG_CACHE_HOME", self.path("cache"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (name, value) in vars {
            if value.is_empty() {
                command.env_remove(name);
            } else {
                command.env(name, value);
            }
        }
        command
    }

    /// Runs the shim as [`Scratch::run`] does, and returns once the shim
    /// and every program that it started have ended: each holds the test's
    /// end of standard error a second time, as its third descriptor, which
    /// no redirection of the shim's takes from it, and the test reads that
    /// stream to its end. `running` is called with the shim once it has
    /// its input, and `ended` once the shim itself has ended.
    ///
    /// # Errors
    ///
    /// Returns the machine's error when `/bin/sh` cannot start or be fed,
    /// and the error of `running` and of `ended`.
    pub(crate) fn run_to_the_last(
        &self,
        event: &str,
        input: &str,
        path: &str,
        vars: &[(&str, &str)],
        running: impl FnOnce(&mut Child) -> io::Result<()>,
        ended: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<Ran> {
        let mut command = self.shell(&self.path("checkout"), path, vars);
        command.args(["-c", "exec /bin/sh \"$0\" \"$@\" 3>&2", SHIM]);
        command.args(event.split(' ')).stdin(self.input(input)?);
        let mut child = command.spawn()?;
        running(&mut child)?;
        let status = child.wait()?;
        ended()?;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        if let Some(mut stream) = child.stdout.take() {
            stream.read_to_end(&mut out)?;
        }
        if let Some(mut stream) = child.stderr.take() {
            stream.read_to_end(&mut err)?;
        }
        Ok(Ran {
            code: status.code(),
            out: String::from_utf8_lossy(&out).into_owned(),
            err: String::from_utf8_lossy(&err).into_owned(),
        })
    }
}

impl Scratch {
    /// Waits until the build that a shim started behind itself has let go
    /// of `lock`, and returns whether it has. The wait is for a `sh` to
    /// end, which looks at the lock every twentieth of a second and gives
    /// up after ten seconds: no descriptor reaches a build that outlives
    /// its shim, so no event of its end reaches a test.
    ///
    /// # Errors
    ///
    /// Returns the machine's error when `/bin/sh` cannot start.
    pub(crate) fn settled(lock: &Path) -> io::Result<bool> {
        let waits = "n=0; while [ -d \"$1\" ] && [ \"$n\" -lt 200 ]; do sleep 0.05; n=$((n + 1)); done; [ ! -d \"$1\" ]";
        let status = Command::new("/bin/sh")
            .args(["-c", waits, "sh"])
            .arg(lock)
            .env_clear()
            .env("PATH", MACHINE)
            .status()?;
        Ok(status.success())
    }

    /// The lock of a build in the cache's folder.
    pub(crate) fn lock(&self) -> PathBuf {
        self.built().join(format!("{KEY}.lock"))
    }

    /// The checkout's own build folder, where a program is built when no
    /// cache folder can be had.
    pub(crate) fn own(&self) -> PathBuf {
        self.path("checkout/target/xtask/hook")
    }
}

impl Drop for Scratch {
    /// Removes the folder, once a build that a shim started behind itself
    /// has let go of it.
    fn drop(&mut self) {
        for lock in [self.lock(), self.own().join(format!("{KEY}.lock"))] {
            if lock.exists() {
                let _settled = Self::settled(&lock);
            }
        }
        let _removed = fs::remove_dir_all(&self.root);
    }
}

/// Runs each of `scenes` beside the others, and returns what each gave, in
/// their order. A run of the shim spends its time in starting programs,
/// which the machine does side by side, and a test has four seconds.
pub(crate) fn beside<S: Send, R: Send>(scenes: Vec<S>, run: &(impl Fn(S) -> R + Sync)) -> Vec<R> {
    std::thread::scope(|scope| {
        let running: Vec<_> = scenes
            .into_iter()
            .map(|scene| scope.spawn(move || run(scene)))
            .collect();
        running
            .into_iter()
            .map(|scene| match scene.join() {
                Ok(gave) => gave,
                Err(panic) => std::panic::resume_unwind(panic),
            })
            .collect()
    })
}

/// A call of the `Bash` tool whose command is `command`, as the harness
/// gives it to the hook.
pub(crate) fn shell_call(command: &str) -> String {
    serde_json::json!({
        "session_id": "abc123",
        "transcript_path": "/h/.claude/projects/r/transcript.jsonl",
        "cwd": "/r",
        "permission_mode": "default",
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "tool_input": { "command": command, "description": "Run a command" },
        "tool_use_id": "toolu_01ABC123",
    })
    .to_string()
}

/// A call of the `Write` tool on the tool's source under `mode`, with
/// `extra` as one more key of its own input.
pub(crate) fn write_call(mode: &str, extra: Option<(&str, &str)>) -> String {
    let mut input = serde_json::json!({ "file_path": "/r/tools/xtask/src/lib.rs", "content": "b" });
    if let (Some((key, value)), Some(object)) = (extra, input.as_object_mut()) {
        object.insert(key.to_owned(), serde_json::json!(value));
    }
    serde_json::json!({
        "session_id": "abc123",
        "cwd": "/r",
        "permission_mode": mode,
        "hook_event_name": "PreToolUse",
        "tool_name": "Write",
        "tool_input": input,
    })
    .to_string()
}

/// A stop, as the harness gives it, with `active` as its `stop_hook_active`.
fn stop_call(active: &str) -> String {
    format!(
        r#"{{"session_id":"abc123","cwd":"/r","permission_mode":"default","hook_event_name":"Stop","stop_hook_active":{active},"last_assistant_message":"Done; the flag reads \"stop_hook_active\":true in the page."}}"#
    )
}

/// A first stop of a turn, whose last message quotes the flag of a second.
pub(crate) fn first_stop() -> String {
    stop_call("false")
}

/// A stop that the harness marks as already continued.
pub(crate) fn second_stop() -> String {
    stop_call("true")
}

/// The reply that the stand-in for the tool prints for a refused call.
pub(crate) const DENIED: &str = r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"refused by the stand-in"}}"#;
