// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the machine itself does for a hook: the lock of a stop, and where a
//! path leads. These touch files of their own under cargo's folder for
//! tests, since the fake machine cannot say what the real one does.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::time::Duration;

use xtask::system::{OsSystem, System};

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
