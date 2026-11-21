// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the machine itself does for a hook: the lock of a stop, and where a
//! path leads. These touch files of their own under cargo's folder for
//! tests, since the fake machine cannot say what the real one does. With
//! them, what a machine gives that states neither, and what every machine
//! must state.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xtask::system::{Invocation, OsSystem, Output, RunError, System};

/// A folder of cargo's own folder for tests, made empty.
fn folder(name: &str) -> std::io::Result<std::path::PathBuf> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("hook-machine")
        .join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::create_dir_all(&folder)?;
    fs::canonicalize(folder)
}

/// The machine gives a lock to one holder at a time, and gives up at once
/// when asked to wait no time.
///
/// Scenario: the lock on one file is taken, asked for again while it is
/// held, with no wait, and asked for once more after the first holder let
/// go.
///
/// Expected behavior:
/// - the first holder has the lock;
/// - while it is held, the second is told that another holder kept it, and
///   is given no lock;
/// - once it is let go, the lock is had again.
#[test]
fn the_machine_gives_a_lock_to_one_holder_at_a_time() {
    let lock = folder("lock")
        .expect("the folder is made")
        .join("stop.lock");

    let first = OsSystem.lock(&lock, Duration::ZERO);
    let second = OsSystem.lock(&lock, Duration::ZERO);
    assert!(matches!(first, Ok(Some(_))));
    assert!(matches!(second, Ok(None)));

    drop(first);
    assert!(matches!(OsSystem.lock(&lock, Duration::ZERO), Ok(Some(_))));
    fs::remove_dir_all(lock.parent().expect("the lock has a folder")).expect("the folder goes");
}

/// The machine follows a path to where it leads: through a link, out of
/// `..`, and on to a file that does not exist yet.
///
/// Scenario: a folder `real` with a file in `tools/xtask/src`, and a link
/// `link` to it; the file is asked for through the link with a `..` in the
/// path, then a file beside it that does not exist, then one under a folder
/// that does not exist with a `..` after it.
///
/// Expected behavior:
/// - the file through the link is the file under `real`;
/// - the missing file is named under `real` too, as written;
/// - the `..` after a missing folder takes that folder out.
#[test]
fn the_machine_follows_a_path_to_where_it_leads() {
    let root = folder("path").expect("the folder is made");
    let source = root.join("real/tools/xtask/src");
    fs::create_dir_all(&source).expect("the folders are made");
    fs::write(source.join("lib.rs"), "").expect("the file is written");
    symlink(root.join("real"), root.join("link")).expect("the link is made");
    let through = |rest: &str| OsSystem.canonical(&root.join("link").join(rest));

    assert_eq!(
        through("tools/xtask/docs/../src/../src/lib.rs"),
        Ok(source.join("lib.rs"))
    );
    assert_eq!(through("tools/xtask/src/new.rs"), Ok(source.join("new.rs")));
    assert_eq!(
        through("tools/xtask/src/missing/../new.rs"),
        Ok(source.join("new.rs"))
    );
    fs::remove_dir_all(root).expect("the folder goes");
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
        // This machine holds no file, so no path of it is a link.
        fn is_link(&self, _path: &Path) -> bool {
            false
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

/// Every machine says itself whether a path is a link: the trait answers
/// nothing for it.
///
/// Scenario: the trait's own text, as the repository holds it, read for
/// the one line that declares `is_link`.
///
/// Expected behavior:
/// - the trait declares `is_link` once with no body of its own, so that a
///   machine which does not state it does not compile, and none answers
///   "no link" without saying so;
/// - the file names the function twice in all: the declaration, and the
///   machine's own answer.
#[test]
fn the_trait_gives_no_answer_of_its_own_to_whether_a_path_is_a_link() {
    let text = include_str!("../../../src/system.rs");

    assert_eq!(
        text.matches("\n    fn is_link(&self, path: &Path) -> bool;\n")
            .count(),
        1
    );
    assert_eq!(text.matches("fn is_link(").count(), 2);
}
