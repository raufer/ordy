// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whose the lock of a build is, and when it is taken over: a lock holds a
//! folder named by its owner's process; one whose owner is gone is taken
//! over at once, one whose owner lives after 30 minutes; and a build whose
//! lock is taken over while it builds keeps its own export and its own
//! answer. `takers.rs` holds that one taker alone wins a lock.

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::hook::shim::builds::{ends_the_wait, gated, leaves, owner_of, product, removes};
use crate::hook::shim::{KEY, MACHINE, Ran, SHIM, Scratch, beside, shell_call};

/// Makes the folder `lock` as the lock of a build whose process is
/// numbered `owner`, with a folder of that name in it, taken `minutes` ago
/// by the machine's own clock, which is what the shim measures a lock's age
/// against.
///
/// # Errors
///
/// Returns the machine's error when `/bin/sh` cannot start, or an error
/// of its own when the folder is not made so.
pub(crate) fn held(lock: &Path, owner: &str, minutes: u32) -> io::Result<()> {
    let makes = "mkdir -p \"$1/$2\" && then=$(($(date +%s) - $3 * 60)) && stamp=$(date -r \"$then\" +%Y%m%d%H%M.%S 2>/dev/null || date -d \"@$then\" +%Y%m%d%H%M.%S) && touch -t \"$stamp\" \"$1\"";
    let minutes = minutes.to_string();
    let status = Command::new("/bin/sh")
        .args(["-c", makes, "sh"])
        .arg(lock)
        .args([owner, minutes.as_str()])
        .env_clear()
        .env("PATH", MACHINE)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("the lock was not made"))
    }
}

/// The number of a process of this machine that has ended: a shell that
/// was started and waited for.
///
/// # Errors
///
/// Returns the machine's error when `/bin/sh` cannot start.
pub(crate) fn gone() -> io::Result<String> {
    let mut ended = Command::new("/bin/sh")
        .args(["-c", "exit 0"])
        .env_clear()
        .spawn()?;
    ended.wait()?;
    Ok(ended.id().to_string())
}

/// Makes the folder `lock` as a build's lock that was taken long ago,
/// with no owner written: on the first day of the year 2000.
///
/// # Errors
///
/// Returns the machine's error when `/bin/sh` cannot start, or an error
/// of its own when the folder is not made so.
pub(crate) fn aged(lock: &Path) -> io::Result<()> {
    let status = Command::new("/bin/sh")
        .args([
            "-c",
            "mkdir -p \"$1\" && touch -t 200001010000 \"$1\"",
            "sh",
        ])
        .arg(lock)
        .env_clear()
        .env("PATH", MACHINE)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("the lock was not made"))
    }
}

/// The names that the cache's folder of built programs holds, sorted.
fn left(scratch: &Scratch) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(scratch.built()).map_or_default(|entries| {
        entries
            .filter_map(|entry| entry.ok().map(|entry| entry.file_name()))
            .map(|name| name.to_string_lossy().into_owned())
            .collect()
    });
    names.sort();
    names
}

/// What the guard says first, with the program missing, of a build in
/// `state`.
fn refuses(state: &str) -> String {
    format!(
        "The guard could not start, so it refuses this line and does not pass it unjudged: the repository's tool is not built for this checkout. {state} "
    )
}

/// What one scene of a lock left: the shim's run, how often `cargo` was
/// started, whether the shim waited, whether the program is there, the
/// number that the lock gives as its owner, if the lock still stands, and
/// where the scene's lock, log and program are.
struct Scene {
    ran: Ran,
    cargo: usize,
    waited: bool,
    program: bool,
    owner: Option<String>,
    lock: String,
    log: String,
    built: String,
}

/// Runs one scene of a lock: in the folder `name`, a lock of these sources
/// that is `minutes` old and owned by the process numbered `owner`, a
/// `cargo` that records its start, waits until the call has answered and
/// leaves a program where cargo would, and a `sleep` that records a wait
/// and ends the shim; then `event`, a forced push for `shell` and a build
/// by hand for `build`, whose own `cargo` waits for nothing. A build that a
/// call starts is waited for. The lock is removed at the scene's end.
fn scene((name, event, owner, minutes): (&str, &str, &str, u32)) -> io::Result<Scene> {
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
    held(&scratch.lock(), owner, minutes)?;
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
    let owner = owner_of(&scratch.lock());
    if scratch.lock().exists() {
        fs::remove_dir_all(scratch.lock())?;
    }
    Ok(Scene {
        ran,
        cargo: fs::read_to_string(record).map_or(0, |text| text.lines().count()),
        waited: scratch.path("waited").exists(),
        program: scratch.program().is_file(),
        owner,
        lock: scratch.lock().display().to_string(),
        log: scratch
            .built()
            .join(format!("{KEY}.log"))
            .display()
            .to_string(),
        built: scratch.program().display().to_string(),
    })
}

/// Runs each of `scenes` beside the others, and returns what each left.
fn scenes(scenes: Vec<(&str, &str, &str, u32)>) -> io::Result<Vec<Scene>> {
    beside(scenes, &scene).into_iter().collect()
}

/// A lock whose owner is gone is taken over at once, by a call and by a
/// build by hand.
///
/// Scenario: a lock of these sources two minutes old, whose owner is a
/// process that has ended; with the program missing, a forced push, and, in
/// a folder of its own, a build by hand, the two beside each other.
///
/// Expected behavior:
/// - the push exits 2 and says that the build was started behind the call,
///   with its log; `cargo` was started once, the program is there and the
///   lock is let go;
/// - the build by hand exits 0 and says where the program was built, and
///   nothing of a build that is running; the shim did not wait, `cargo` was
///   started once and the lock is let go.
#[test]
fn a_lock_whose_owner_is_gone_is_taken_over_at_once() {
    let gone = gone().expect("a process is started and ends");

    let gave = scenes(vec![
        ("lock-gone-call", "shell", gone.as_str(), 2),
        ("lock-gone-by-hand", "build", gone.as_str(), 2),
    ])
    .expect("the shim runs");
    let [call, by_hand] = gave.as_slice() else {
        panic!("two scenes ran");
    };

    assert_eq!((call.ran.code, call.ran.out.as_str()), (Some(2), ""));
    assert!(
        call.ran.err.starts_with(&refuses(&format!(
            "Its build was started behind this call, and writes to `{}`; `sh .claude/hooks/hook.sh build` builds it and waits.",
            call.log
        ))),
        "{}",
        call.ran.err
    );
    assert_eq!((call.cargo, call.program, &call.owner), (1, true, &None));
    assert_eq!(by_hand.ran.code, Some(0), "{}", by_hand.ran.err);
    assert_eq!(by_hand.ran.out, format!("Built {}\n", by_hand.built));
    assert!(!by_hand.waited);
    assert_eq!((by_hand.cargo, &by_hand.owner), (1, &None));
}

/// A lock whose owner lives is waited for while it is young, by a call and
/// by a build by hand.
///
/// Scenario: a lock of these sources whose owner is this test's own
/// process, two minutes old and 29 minutes old; for each, with the program
/// missing, a forced push, and, in a folder of its own, a build by hand
/// with a `sleep` that records the wait and ends the shim; the four beside
/// each other.
///
/// Expected behavior:
/// - each push exits 2 and says that the build is running, under its lock
///   and with its log, which command waits for it and which removes the
///   lock;
/// - each build by hand says the same of the build, and that it waits; it
///   waited, and ended at the signal of the stand-in for `sleep`;
/// - in none of the four was `cargo` started, and the lock still names its
///   owner.
#[test]
fn a_lock_whose_owner_lives_is_waited_for_while_it_is_young() {
    let own = std::process::id().to_string();

    let gave = scenes(vec![
        ("lock-young-call", "shell", own.as_str(), 2),
        ("lock-29-call", "shell", own.as_str(), 29),
        ("lock-young-by-hand", "build", own.as_str(), 2),
        ("lock-29-by-hand", "build", own.as_str(), 29),
    ])
    .expect("the shim runs");
    let [young, old, young_by_hand, old_by_hand] = gave.as_slice() else {
        panic!("four scenes ran");
    };

    for call in [young, old] {
        assert_eq!((call.ran.code, call.ran.out.as_str()), (Some(2), ""));
        assert!(
            call.ran.err.starts_with(&refuses(&format!(
                "Its build is running under the lock `{}`, and writes to `{}`; `sh .claude/hooks/hook.sh build` builds it and waits, and {}.",
                call.lock,
                call.log,
                removes(Path::new(&call.lock))
            ))),
            "{}",
            call.ran.err
        );
    }
    for by_hand in [young_by_hand, old_by_hand] {
        assert_eq!(by_hand.ran.code, None, "{}", by_hand.ran.out);
        assert_eq!(
            by_hand.ran.out,
            format!(
                "A build of these sources is running under the lock `{}`, and writes to `{}`; this one waits for it to end, and {}.\n",
                by_hand.lock,
                by_hand.log,
                removes(Path::new(&by_hand.lock))
            )
        );
        assert!(by_hand.waited);
    }
    for scene in &gave {
        assert_eq!((scene.cargo, scene.owner.as_ref()), (0, Some(&own)));
    }
}

/// A lock that is more than 30 minutes old is taken over though its owner
/// lives, by a call and by a build by hand.
///
/// Scenario: a lock of these sources whose owner is this test's own
/// process, 31 minutes old; with the program missing, a forced push, and,
/// in a folder of its own, a build by hand with a `sleep` that records a
/// wait and ends the shim; the two beside each other.
///
/// Expected behavior:
/// - the push exits 2 and says that the build was started behind the call,
///   with its log; `cargo` was started once, the program is there and the
///   lock is let go;
/// - the build by hand exits 0 and says where the program was built; the
///   shim did not wait, `cargo` was started once and the lock is let go.
#[test]
fn a_lock_older_than_30_minutes_is_taken_over_though_its_owner_lives() {
    let own = std::process::id().to_string();

    let gave = scenes(vec![
        ("lock-31-call", "shell", own.as_str(), 31),
        ("lock-31-by-hand", "build", own.as_str(), 31),
    ])
    .expect("the shim runs");
    let [call, by_hand] = gave.as_slice() else {
        panic!("two scenes ran");
    };

    assert_eq!((call.ran.code, call.ran.out.as_str()), (Some(2), ""));
    assert!(
        call.ran.err.starts_with(&refuses(&format!(
            "Its build was started behind this call, and writes to `{}`; `sh .claude/hooks/hook.sh build` builds it and waits.",
            call.log
        ))),
        "{}",
        call.ran.err
    );
    assert_eq!((call.cargo, call.program, &call.owner), (1, true, &None));
    assert_eq!(by_hand.ran.code, Some(0), "{}", by_hand.ran.err);
    assert_eq!(by_hand.ran.out, format!("Built {}\n", by_hand.built));
    assert!(!by_hand.waited);
    assert_eq!((by_hand.cargo, &by_hand.owner), (1, &None));
}

/// What a build by hand left whose lock was taken over while it built: its
/// own run, what the build that took the lock over answered, the folders
/// that `cargo` was started in, and what the cache holds afterwards.
struct Taken {
    first: Ran,
    second: String,
    folders: Vec<String>,
    left: Vec<String>,
    built: String,
}

/// Runs a build by hand in the folder `name` whose lock is taken over while
/// it builds: its `cargo` dates the lock to the year 2000, runs a second
/// build by hand and keeps what that one answers, and then, where its own
/// export still holds the root manifest, runs the lines of `then`. The
/// second build's `cargo` leaves a program where cargo would. Each records
/// the folder it was started in.
fn taken_over(name: &str, then: &str) -> io::Result<Taken> {
    let scratch = Scratch::new(name)?;
    let (record, answer) = (scratch.path("cargo-ran"), scratch.path("answer"));
    let made = scratch.path("product");
    fs::write(&made, product())?;
    fs::write(scratch.path("export/Cargo.toml"), "[workspace]\n")?;
    scratch.program_on_path(
        "cargo",
        &format!(
            "if [ -e '{record}' ]; then\n  pwd >> '{record}'\n  {leaves}  exit $?\nfi\npwd >> '{record}'\ntouch -t 200001010000 '{lock}'\n/bin/sh '{SHIM}' build > '{answer}' 2>&1\necho \"exit $?\" >> '{answer}'\n[ -e Cargo.toml ] || {{ echo 'error: the export of this build is gone' >&2; exit 101; }}\n{then}",
            leaves = leaves(&made).replace('\n', "\n  "),
            record = record.display(),
            lock = scratch.lock().display(),
            answer = answer.display(),
        ),
    )?;

    let first = scratch.run("build", "", &scratch.with_machine(), &[])?;
    Ok(Taken {
        first,
        second: fs::read_to_string(answer)?,
        folders: fs::read_to_string(record)?
            .lines()
            .map(str::to_owned)
            .collect(),
        left: left(&scratch),
        built: scratch.program().display().to_string(),
    })
}

/// A lock taken over while its owner still builds leaves each build its own
/// export and its own answer.
///
/// Scenario: a build by hand whose lock is taken over while it builds, by a
/// second build by hand that its own `cargo` starts once it has dated the
/// lock to the year 2000; the first build's `cargo` then leaves the mark of
/// a failed build, as a build beside it would that failed, and a program
/// where cargo would. And, in a folder of its own, the same where the first
/// build's `cargo` fails once the second build has ended.
///
/// Expected behavior:
/// - in both, the second build exits 0 and says where the program was
///   built;
/// - where its own `cargo` ends well, the first build exits 0 and says the
///   same: its export was still there;
/// - where its own `cargo` fails, the first build exits 1, shows cargo's
///   words and does not say that the program was built;
/// - in both, `cargo` was started twice, in two folders of the cache that
///   each end in `.src`, and the cache then holds the program's folder, the
///   log and cargo's folder, and nothing else: no mark of a failed build,
///   no export and no lock.
#[test]
fn a_lock_taken_over_while_its_owner_builds_leaves_each_build_its_own_answer() {
    let made = Scratch::new("taken-product").expect("the scratch folder is made");
    let leaves = format!(
        ": > \"$(dirname \"$PWD\")/{KEY}.failed\"\n{}",
        leaves(&made.path("product"))
    );
    fs::write(made.path("product"), product()).expect("the product is written");
    let fails = "echo 'error: could not compile the tool' >&2\nexit 101\n";
    let run = |(name, then): (&str, &str)| taken_over(name, then);

    let mut gave = beside(
        vec![("taken-well", leaves.as_str()), ("taken-fails", fails)],
        &run,
    )
    .into_iter();
    let well = gave
        .next()
        .expect("the first scene ran")
        .expect("the shim runs");
    let failed = gave
        .next()
        .expect("the second scene ran")
        .expect("the shim runs");

    assert_eq!(well.first.code, Some(0), "{}", well.first.err);
    assert_eq!(well.first.out, format!("Built {}\n", well.built));
    assert_eq!(failed.first.code, Some(1), "{}", failed.first.err);
    assert_eq!(failed.first.out, "error: could not compile the tool\n");
    for taken in [&well, &failed] {
        assert_eq!(taken.second, format!("Built {}\nexit 0\n", taken.built));
        let [first, second] = taken.folders.as_slice() else {
            panic!("cargo was started twice: {:?}", taken.folders);
        };
        let exports = |folder: &String| {
            Path::new(folder)
                .extension()
                .is_some_and(|end| end == "src")
        };
        assert!(first != second && exports(first) && exports(second));
        assert_eq!(
            taken.left,
            [KEY.to_owned(), format!("{KEY}.log"), "target".to_owned()]
        );
    }
}

/// The export that a build left whose process is gone is removed by the
/// next build, and a folder that names no process is not.
///
/// Scenario: a cache that holds, beside the lock of a build whose process
/// has ended, the export of that build, and a folder named as an export is
/// but for `notes` where the process's number stands; then a build by hand,
/// with a `cargo` that leaves a program where cargo would. The scratch
/// folder's `sleep` ends a shim that waits.
///
/// Expected behavior:
/// - the build exits 0: it waited for no one;
/// - the cache then holds the program's folder, the log, cargo's folder and
///   the folder that names no process, and nothing else: the export of the
///   gone build is removed.
#[test]
fn the_export_of_a_build_that_is_gone_is_removed_by_the_next_build() {
    let gone = gone().expect("a process is started and ends");
    let scratch = Scratch::new("lock-gone-export").expect("the scratch folder is made");
    let made = scratch.path("product");
    fs::write(&made, product()).expect("the product is written");
    scratch
        .program_on_path("cargo", &leaves(&made))
        .expect("the stand-in is written");
    held(&scratch.lock(), &gone, 2).expect("the lock is made");
    let export = scratch.built().join(format!("{KEY}.{gone}.src"));
    fs::create_dir_all(&export).expect("the export is made");
    fs::write(export.join("Cargo.toml"), "[workspace]\n").expect("the manifest is written");
    fs::create_dir_all(scratch.built().join(format!("{KEY}.notes.src")))
        .expect("the folder is made");

    let built = scratch
        .run("build", "", &scratch.with_machine(), &[])
        .expect("the shim runs");

    assert_eq!(built.code, Some(0), "{}", built.err);
    assert_eq!(
        left(&scratch),
        [
            KEY.to_owned(),
            format!("{KEY}.log"),
            format!("{KEY}.notes.src"),
            "target".to_owned()
        ]
    );
}
