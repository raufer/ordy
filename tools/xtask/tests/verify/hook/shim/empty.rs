// SPDX-License-Identifier: MIT OR Apache-2.0
//! A lock that holds nothing, as an owner leaves it that let go while
//! another taker's claim stood in it: it changes hands once it is more than
//! ten seconds old, whoever made it, and is waited for while it is younger.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::hook::shim::builds::{ends_the_wait, gated, leaves, product};
use crate::hook::shim::{MACHINE, Ran, Scratch, beside, shell_call};

/// Makes the folder `lock` as a lock that holds nothing, `seconds` old by
/// the machine's own clock.
///
/// # Errors
///
/// Returns the machine's error when `/bin/sh` cannot start, or an error
/// of its own when the folder is not made so.
fn empty(lock: &Path, seconds: u32) -> io::Result<()> {
    let makes = "mkdir -p \"$1\" && then=$(($(date +%s) - $2)) && stamp=$(date -r \"$then\" +%Y%m%d%H%M.%S 2>/dev/null || date -d \"@$then\" +%Y%m%d%H%M.%S) && touch -t \"$stamp\" \"$1\"";
    let seconds = seconds.to_string();
    let status = Command::new("/bin/sh")
        .args(["-c", makes, "sh"])
        .arg(lock)
        .arg(seconds)
        .env_clear()
        .env("PATH", MACHINE)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("the lock was not made"))
    }
}

/// What one scene of a lock that holds nothing left: the shim's run, whether
/// `cargo` was started, whether the shim waited, and whether the lock
/// stands.
struct Emptied {
    ran: Ran,
    cargo: bool,
    waited: bool,
    locked: bool,
    lock: String,
}

/// Runs one scene in the folder `name`: a lock of these sources that holds
/// nothing, `seconds` old, a `cargo` that records its start, waits until
/// the call has answered and leaves a program where cargo would, a `sleep`
/// that records a wait and ends the shim, and then `event`, a forced push
/// for `shell` and a build by hand for `build`, whose own `cargo` waits for
/// nothing. A build that a call starts is waited for.
fn emptied((name, event, seconds): (&str, &str, u32)) -> io::Result<Emptied> {
    let scratch = Scratch::new(name)?;
    let (made, record) = (scratch.path("product"), scratch.path("cargo-ran"));
    let release = scratch.path("release");
    fs::write(&made, product())?;
    scratch.program_on_path(
        "cargo",
        &format!(
            "echo started >> '{}'\n{}",
            record.display(),
            gated(&release, &leaves(&made))
        ),
    )?;
    scratch.program_on_path("sleep", &ends_the_wait(&scratch.path("waited")))?;
    empty(&scratch.lock(), seconds)?;
    if event != "shell" {
        fs::write(&release, "")?;
    }
    let input = if event == "shell" {
        shell_call("git push --force")
    } else {
        String::new()
    };

    let ran = scratch.run(event, &input, &scratch.with_machine(), &[])?;
    fs::write(&release, "")?;
    if ran.err.contains("was started behind this call") {
        Scratch::settled(&scratch.lock())?;
    }
    let locked = scratch.lock().exists();
    if locked {
        fs::remove_dir_all(scratch.lock())?;
    }
    Ok(Emptied {
        ran,
        cargo: record.exists(),
        waited: scratch.path("waited").exists(),
        locked,
        lock: scratch.lock().display().to_string(),
    })
}

/// A lock that holds nothing is taken over once it is more than ten seconds
/// old, whoever made it, and waited for while it is younger.
///
/// Scenario: a lock of these sources that holds nothing, as an owner leaves
/// it that let go while another taker's claim stood in it, and that taker
/// then took its claim away; 13 seconds old, and 7 seconds old; for each,
/// with the program missing, a forced push, and, in a folder of its own, a
/// build by hand, with a `cargo` that records its start and leaves a
/// program where cargo would, and a `sleep` that records a wait and ends
/// the shim; the four beside each other.
///
/// Expected behavior:
/// - at 13 seconds, the push exits 2 and says that the build was started
///   behind it, and the build by hand exits 0 and says where the program was
///   built, and did not wait; in both `cargo` was started, and the lock is
///   let go;
/// - at 7 seconds, the push exits 2 and says that the build is running under
///   the lock, and the build by hand says the same of the build and waits;
///   in neither was `cargo` started, and the lock stands.
#[test]
fn a_lock_that_holds_nothing_is_taken_over_once_it_is_more_than_ten_seconds_old() {
    let gave: Vec<Emptied> = beside(
        vec![
            ("empty-13-call", "shell", 13),
            ("empty-13-by-hand", "build", 13),
            ("empty-7-call", "shell", 7),
            ("empty-7-by-hand", "build", 7),
        ],
        &emptied,
    )
    .into_iter()
    .collect::<io::Result<_>>()
    .expect("the shim runs");
    let [old_call, old_by_hand, young_call, young_by_hand] = gave.as_slice() else {
        panic!("four scenes ran");
    };

    assert_eq!(old_call.ran.code, Some(2));
    assert!(
        old_call
            .ran
            .err
            .contains(". Its build was started behind this call, and writes to "),
        "{}",
        old_call.ran.err
    );
    assert_eq!(old_by_hand.ran.code, Some(0), "{}", old_by_hand.ran.err);
    assert!(
        old_by_hand.ran.out.starts_with("Built "),
        "{}",
        old_by_hand.ran.out
    );
    assert!(!old_by_hand.waited);
    for old in [old_call, old_by_hand] {
        assert_eq!((old.cargo, old.locked), (true, false));
    }
    assert_eq!(young_call.ran.code, Some(2));
    assert!(
        young_call.ran.err.contains(&format!(
            ". Its build is running under the lock `{}`, and writes to ",
            young_call.lock
        )),
        "{}",
        young_call.ran.err
    );
    assert_eq!(young_by_hand.ran.code, None, "{}", young_by_hand.ran.out);
    assert!(
        young_by_hand.ran.out.starts_with(&format!(
            "A build of these sources is running under the lock `{}`, ",
            young_by_hand.lock
        )),
        "{}",
        young_by_hand.ran.out
    );
    assert!(young_by_hand.waited);
    for young in [young_call, young_by_hand] {
        assert_eq!((young.cargo, young.locked), (false, true));
    }
}
