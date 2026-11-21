// SPDX-License-Identifier: MIT OR Apache-2.0
//! A build's log that cannot be written: no build is started, a call and a
//! build by hand say where the log is and why, and no lock is left.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::hook::shim::{KEY, Ran, Scratch, beside, shell_call};

/// Names a function that makes the log of a scene.
type Makes = fn(&Path) -> io::Result<()>;

/// What one scene left: the push's run, the build by hand's, whether
/// `cargo` was started, whether a lock stood after the push and after the
/// build by hand, and the log's path.
struct Unwritten {
    push: Ran,
    by_hand: Ran,
    cargo: bool,
    locked: (bool, bool),
    log: String,
}

/// Runs one scene in the folder `name`: the log of these sources made by
/// `makes`, then, with the program missing, a forced push and a build by
/// hand, with a `cargo` that records its start. The scratch folder's `sleep`
/// ends a shim that waits.
fn unwritten((name, makes): (&str, Makes)) -> io::Result<Unwritten> {
    let scratch = Scratch::new(name)?;
    let record = scratch.path("cargo-ran");
    scratch.program_on_path(
        "cargo",
        &format!("echo started >> '{}'\n", record.display()),
    )?;
    fs::create_dir_all(scratch.built())?;
    let log = scratch.built().join(format!("{KEY}.log"));
    makes(&log)?;
    let path = scratch.with_machine();

    let push = scratch.run("shell", &shell_call("git push --force"), &path, &[])?;
    let pushed = scratch.lock().exists();
    let by_hand = scratch.run("build", "", &path, &[])?;

    Ok(Unwritten {
        push,
        by_hand,
        cargo: record.exists(),
        locked: (pushed, scratch.lock().exists()),
        log: log.display().to_string(),
    })
}

/// Makes `log` a file that holds a line and may only be read.
fn read_only(log: &Path) -> io::Result<()> {
    fs::write(log, "an earlier build's line\n")?;
    fs::set_permissions(log, fs::Permissions::from_mode(0o444))
}

/// Makes `log` a folder.
fn folder(log: &Path) -> io::Result<()> {
    fs::create_dir(log)
}

/// A log that cannot be written starts no build: a call and a build by hand
/// say that the build could not be started, where the log is and why, and
/// leave no lock.
///
/// Scenario: with the program missing, the log of these sources is a file
/// that holds a line and that its owner may only read, as the test's user,
/// who is not the machine's root; and, in a folder of its own, the log is a
/// folder; in each, a forced push, then `hook.sh build`, with a `cargo` that
/// records its start. The scratch folder's `sleep` ends a shim that waits.
/// The two folders beside each other.
///
/// Expected behavior:
/// - each push exits 2 and prints nothing on standard output, and its
///   refusal says that the build could not be started, with the log's path
///   between single quotes, and that the log cannot be written, or that it is
///   a folder;
/// - each build by hand exits 1, prints nothing on standard output, and says
///   the same on standard error;
/// - in neither was `cargo` started, and no lock is left, after the push or
///   after the build by hand.
#[test]
fn a_log_that_cannot_be_written_starts_no_build_and_says_why() {
    let scenes: Vec<(&str, Makes)> = vec![("log-read-only", read_only), ("log-a-folder", folder)];

    let gave = beside(scenes, &unwritten);

    for (scene, why) in gave.into_iter().zip(["cannot be written", "is a folder"]) {
        let scene = scene.expect("the shim runs");
        let says = format!(
            "Its build could not be started: its log, `'{}'`, {why}.",
            scene.log
        );
        assert_eq!((scene.push.code, scene.push.out.as_str()), (Some(2), ""));
        assert!(
            scene.push.err.starts_with(&format!(
                "The guard could not start, so it refuses this line and does not pass it unjudged: the repository's tool is not built for this checkout. {says} "
            )),
            "{}",
            scene.push.err
        );
        assert_eq!(
            (scene.by_hand.code, scene.by_hand.out.as_str()),
            (Some(1), "")
        );
        assert_eq!(scene.by_hand.err, format!("{says}\n"));
        assert_eq!(
            (scene.cargo, scene.locked),
            (false, (false, false)),
            "{why}"
        );
    }
}
