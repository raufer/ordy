// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every line that a leaf of the program's tree states, its examples and the command lines that provoke its refusals, run as written by the program over a tree that `git` made.
//!
//! The census of `cli` holds each line on the program's tree over a
//! stand-in, which answers what a test gives it; here the program itself
//! answers, over the engine that it composes, so that a line which the
//! real engine refuses is not taken for one that it answers.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;

use formats::{Outcome, Reason};

use crate::profile::{Made, fresh, placed};
use crate::projects::{ROOTLESS, repository};

/// The reasons that no tree gives, each a fault of the program and none of the files (section 5 of `docs/spec/output.md`): the line that a leaf states for one is proven over the stand-in of `cli`'s census alone.
const NO_TREE_GIVES: [Reason; 1] = [Reason::UnbuiltGraph];

/// Holds a folder at the mode `000`, at which its owner neither lists nor enters it, and gives it a mode of its owner back when it is dropped, so that the folder can be removed whatever the test came to.
struct Closed(PathBuf);

impl Closed {
    /// Returns `folder`, set to the mode `000`.
    fn at(folder: &Path) -> std::io::Result<Self> {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o000))?;
        Ok(Self(folder.to_path_buf()))
    }
}

impl Drop for Closed {
    fn drop(&mut self) {
        // A mode that cannot be given back leaves the folder for the next
        // run's `fresh` to fail on, by name.
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
    }
}

/// Makes at `room`, as the user whose home is `home`, the tree over which every stated line runs, and returns whether `git` made each of its repositories: `room` is a repository whose project holds `app.py`, and whose own files ignore `locked/` and `shop.git/`; in it the repository `shop` holds `billing/ledger.py`, `shop.git` is a repository with no working tree, `locked` is a folder, `rootless` is a repository whose project states the root `lib`, which holds no file, and `broken` is one whose `pyproject.toml` is no TOML. Nothing stands at `nope`.
fn prepared(room: &Path, home: &Path) -> std::io::Result<Vec<bool>> {
    let top = [
        ("pyproject.toml", "[project]\nname = \"room\"\n"),
        ("app.py", "x = 1\n"),
        (".gitignore", "locked/\nshop.git/\n"),
    ];
    let broken = [("pyproject.toml", "[project\n"), ("app.py", "")];
    let made = vec![
        repository(room, home, &top)?,
        repository(&room.join("shop"), home, &[("billing/ledger.py", "")])?,
        repository(&room.join("rootless"), home, &ROOTLESS)?,
        repository(&room.join("broken"), home, &broken)?,
        Command::new("git")
            .args(["init", "--quiet", "--bare", "shop.git"])
            .current_dir(room)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()?
            .success(),
    ];
    placed(room, "locked/kept.py", "")?;
    Ok(made)
}

/// Runs `line` as written, by `bash` in `folder`, with the program's own folder first on the path, `HOME` at `home`, and no other variable but the one that keeps the machine's configuration of `git` unread.
fn as_written(line: &str, folder: &Path, home: &Path) -> std::io::Result<Output> {
    let program = Path::new(env!("CARGO_BIN_EXE_ordy"));
    let mut path = program.parent().unwrap_or(folder).as_os_str().to_owned();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    Command::new("bash")
        .args(["-c", line])
        .current_dir(folder)
        .env_clear()
        .env("PATH", path)
        .env("HOME", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::null())
        .output()
}

/// Returns what `printed` answered: the reason of its refusal, or nothing for a result, or what it printed where its line is neither; and its exit status.
fn answered(printed: &Output) -> (Result<Option<String>, String>, Option<i32>) {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let told = formats::Output::read(&line).map_or(Err(line), |output| match output.outcome() {
        Outcome::Result { .. } => Ok(None),
        Outcome::Refusal { refusal, .. } => Ok(Some(refusal.reason().to_owned())),
    });
    (told, printed.status.code())
}

/// Every example of a leaf is answered with a result, and every command line that a leaf states for a refusal is refused with that reason, when the program runs each as written over a tree that `git` made.
///
/// Scenario: a tree is prepared with `git`: a repository whose project holds `app.py`, and in it a repository `shop` with its folder `billing`, a repository `shop.git` with no working tree, a folder `locked` at the mode `000`, a repository `rootless` whose project states the root `lib`, which holds no file, and a repository `broken` whose `pyproject.toml` is no TOML. Each example and each refusing line of each leaf of the program's tree is run as written, by `bash` in the prepared repository, the program first on the path; a line for a reason that no tree gives is set apart. What the test made is removed when it ends.
///
/// Expected behavior:
/// - the repositories are made, and `locked` is a folder that the test's user cannot list;
/// - each example exits `0` with a result;
/// - each refusing line exits with its reason's class, and is refused with that reason;
/// - the one line set apart is `ordy profile odd`, for `unbuilt_graph`.
#[test]
fn every_line_that_a_leaf_states_is_answered_as_stated_by_the_program_over_a_prepared_tree() {
    let (room, home) = fresh("lines").unwrap();
    let _made = Made(vec![room.clone(), home.clone()]);
    let made = prepared(&room, &home).unwrap();
    let locked = room.join("locked");
    let _closed = Closed::at(&locked).unwrap();
    let tree = cli::tree(Arc::new(run::InMemory::new()));
    let (mut examples, mut refusals, mut set_apart) = (Vec::new(), Vec::new(), Vec::new());

    for command in tree.commands() {
        for example in &command.leaf().examples {
            let told = answered(&as_written(example, &room, &home).unwrap());
            if told != (Ok(None), Some(0)) {
                examples.push(format!("`{example}`: {told:?}"));
            }
        }
        for (reason, line) in command.refusing_lines() {
            if NO_TREE_GIVES.contains(reason) {
                set_apart.push(*line);
                continue;
            }
            let told = answered(&as_written(line, &room, &home).unwrap());
            let exit = i32::from(reason.code().exit_class().number());
            if told != (Ok(Some(reason.name().to_owned())), Some(exit)) {
                refusals.push(format!("`{line}`: {told:?}"));
            }
        }
    }

    assert_eq!(made, [true; 5]);
    assert!(std::fs::read_dir(&locked).is_err());
    assert_eq!(examples, Vec::<String>::new());
    assert_eq!(refusals, Vec::<String>::new());
    assert_eq!(set_apart, ["ordy profile odd"]);
}
