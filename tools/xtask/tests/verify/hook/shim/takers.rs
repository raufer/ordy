// SPDX-License-Identifier: MIT OR Apache-2.0
//! One taker alone wins a lock that may change hands: several builds that
//! start at once on the lock that a build left when it was ended; and what
//! a taker does that finds the program built by then, an owner come while
//! it claimed the lock, no way to put its number in the lock, or its own
//! number there, alone or beside a gone owner's. `empty.rs` holds a lock
//! that holds nothing.

use std::fs;
use std::io;
use std::path::Path;

use crate::hook::shim::builds::{leaves, product};
use crate::hook::shim::locks::aged;
use crate::hook::shim::{DENIED, KEY, Ran, SHIM, Scratch, beside, shell_call};

/// How many rounds the test runs, beside each other.
const ROUNDS: usize = 24;

/// What one round left: whether the first build was ended by a signal,
/// the folders that `cargo` was started in after it, how many takers said
/// that their own build ran, whether each build by hand ended with exit 0,
/// and what the cache holds afterwards.
struct Round {
    ended: bool,
    started: Vec<String>,
    won: usize,
    by_hand: Vec<Option<i32>>,
    left: Vec<String>,
}

/// Runs one round in a folder of its own. First a build by hand whose
/// `cargo` ends the process that the lock names as its owner, which is the
/// shim that started it, by the signal that no program can answer, so that
/// the lock is left as a build leaves it that was ended, with its export.
/// Then six takers at once, three builds by hand and three
/// forced pushes, with a `cargo` that waits until the three pushes have
/// answered, ten seconds at most, so that no build ends while a push still
/// looks for the program; records the folder it is started in, takes a
/// fifth of a second and leaves a program where cargo would; and a `sleep`
/// that takes a twentieth of a second and ends the shim at its 400th wait.
/// Once a push's own shim has ended, the test makes a file `answered` and
/// the push's place: the shim's end, and not the end of its streams, which
/// a program that another taker started may hold a while. The round ends
/// once the lock is let go.
fn round(at: usize) -> io::Result<Round> {
    let scratch = Scratch::new(&format!("takers-{at}"))?;
    let (made, record, waited, first) = (
        scratch.path("product"),
        scratch.path("cargo-ran"),
        scratch.path("waited"),
        scratch.path("first"),
    );
    fs::write(&made, product())?;
    scratch.program_on_path(
        "cargo",
        &format!(
            "if [ ! -e '{first}' ]; then\n  : > '{first}'\n  for owner in '{lock}'/*; do kill -s KILL \"${{owner##*/}}\"; done\n  exit 1\nfi\nn=0\nwhile [ \"$n\" -lt 100 ]; do\n  c=0\n  for push in '{answered}'-*; do [ -e \"$push\" ] && c=$((c + 1)); done\n  [ \"$c\" -lt 3 ] || break\n  /bin/sleep 0.1\n  n=$((n + 1))\ndone\npwd >> '{}'\n/bin/sleep 0.2\n{}",
            record.display(),
            leaves(&made),
            first = first.display(),
            lock = scratch.lock().display(),
            answered = scratch.path("answered").display()
        ),
    )?;
    scratch.program_on_path(
        "sleep",
        &format!(
            "echo waited >> '{waited}'\nn=0\nwhile read -r line; do n=$((n + 1)); done < '{waited}'\n[ \"$n\" -lt 400 ] || kill \"$PPID\"\n/bin/sleep 0.05\n",
            waited = waited.display()
        ),
    )?;
    let (path, push) = (scratch.with_machine(), shell_call("git push --force"));
    let ended = scratch.run("build", "", &path, &[])?.code.is_none() && scratch.lock().is_dir();
    let takers = ["build", "shell", "build", "shell", "build", "shell"];

    let take = |(place, event): (usize, &str)| -> io::Result<Ran> {
        if event != "shell" {
            return scratch.run(event, "", &path, &[]);
        }
        let answered = scratch.path(&format!("answered-{place}"));
        scratch.run_to_the_last(
            event,
            &push,
            &path,
            &[],
            |_| Ok(()),
            || fs::write(&answered, ""),
        )
    };
    let ran: Vec<_> = takers
        .iter()
        .copied()
        .zip(beside(takers.iter().copied().enumerate().collect(), &take))
        .collect();
    Scratch::settled(&scratch.lock())?;

    let mut round = Round {
        ended,
        started: fs::read_to_string(record)
            .map_or_default(|text| text.lines().map(str::to_owned).collect()),
        won: 0,
        by_hand: Vec::new(),
        left: fs::read_dir(scratch.built())?
            .filter_map(|entry| entry.ok().map(|entry| entry.file_name()))
            .map(|name| name.to_string_lossy().into_owned())
            .collect(),
    };
    round.left.sort();
    for (event, ran) in ran {
        let ran = ran?;
        if event == "build" {
            round.won += usize::from(ran.out.contains("Built "));
            round.by_hand.push(ran.code);
        } else {
            round.won += usize::from(ran.err.contains("Its build was started behind this call"));
        }
    }
    Ok(round)
}

/// Of several takers at once, one alone wins the lock that a build left
/// when it was ended.
///
/// Scenario: the members are 24 rounds, beside each other. In each, a build
/// by hand is ended while its `cargo` runs, by the signal that no program
/// can answer, and leaves its lock; then six takers start at once with the
/// program missing: three builds by hand and three forced pushes, each of
/// which starts its build behind itself when it takes the lock. `cargo`
/// waits until the three pushes have answered, records the folder it is
/// started in, and takes a fifth of a second.
///
/// Expected behavior:
/// - in each round the first build was ended by the signal, and its lock
///   stands;
/// - in each round `cargo` was then started once, in a folder of the cache
///   named by the key, the number of a process and `.src`;
/// - in each round one taker, and no more, says that its own build ran: a
///   build by hand that it built the program, or a push that its build was
///   started behind it;
/// - each build by hand ends with exit 0, whether it built or waited;
/// - once the lock is let go, the cache holds the program's folder, the log
///   and cargo's folder, and nothing else: no lock and no export is left,
///   the first build's among them.
#[test]
fn of_several_takers_at_once_one_alone_wins_the_lock_that_an_ended_build_left() {
    let rounds: Vec<usize> = (0..ROUNDS).collect();
    assert_eq!(rounds.len(), 24);

    let gave = beside(rounds, &round);

    for (at, round) in gave.into_iter().enumerate() {
        let round = round.expect("the round runs");
        assert!(round.ended, "round {at}");
        let [folder] = round.started.as_slice() else {
            panic!("round {at}: cargo was started in {:?}", round.started);
        };
        let number = Path::new(folder)
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_prefix(&format!("{KEY}.")))
            .and_then(|name| name.strip_suffix(".src"));
        assert!(
            number.is_some_and(
                |number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
            ),
            "round {at}: {folder}"
        );
        assert_eq!(round.won, 1, "round {at}");
        assert_eq!(round.by_hand, [Some(0); 3], "round {at}");
        assert_eq!(
            round.left,
            [KEY.to_owned(), format!("{KEY}.log"), "target".to_owned()],
            "round {at}"
        );
    }
}

/// A call that finds the program built by the time it has the lock builds
/// nothing, and is answered by the program.
///
/// Scenario: a forced push with the program missing, and a `mkdir` that,
/// when it is asked to make the lock, first puts a program that denies
/// every call where the build leaves one, as a build that ended in that
/// instant would, and then makes the lock; `cargo` records its start.
///
/// Expected behavior:
/// - the push exits 0 with the program's own reply: the call was judged by
///   the program that was there by then;
/// - `cargo` was not started, and the lock is let go.
#[test]
fn a_call_that_finds_the_program_built_by_the_time_it_has_the_lock_builds_nothing() {
    let scratch = Scratch::new("takers-late").expect("the scratch folder is made");
    let (made, record) = (scratch.path("product"), scratch.path("cargo-ran"));
    fs::write(&made, product()).expect("the product is written");
    scratch
        .program_on_path(
            "cargo",
            &format!("echo started >> '{}'\n", record.display()),
        )
        .expect("the stand-in is written");
    scratch
        .program_on_path(
            "mkdir",
            &format!(
                "case \"$*\" in\n*{KEY}.lock)\n  /bin/mkdir -p '{folder}' && cp '{made}' '{program}' && chmod +x '{program}'\n  ;;\nesac\nexec /bin/mkdir \"$@\"\n",
                folder = scratch.built().join(KEY).display(),
                made = made.display(),
                program = scratch.program().display(),
            ),
        )
        .expect("the stand-in is written");

    let push = scratch
        .run(
            "shell",
            &shell_call("git push --force"),
            &scratch.with_machine(),
            &[],
        )
        .expect("the shim runs");
    let let_go = Scratch::settled(&scratch.lock()).expect("the wait runs");

    assert_eq!(push.code, Some(0), "{}", push.err);
    assert_eq!(push.out, format!("{DENIED}\n"));
    assert!(!record.exists());
    assert!(let_go);
}

/// The names of what `lock` holds, sorted.
fn holds(lock: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(lock).map_or_default(|entries| {
        entries
            .filter_map(|entry| entry.ok().map(|entry| entry.file_name()))
            .map(|name| name.to_string_lossy().into_owned())
            .collect()
    });
    names.sort();
    names
}

/// A taker that finds an owner come while it claimed a lock leaves the lock
/// to that owner.
///
/// Scenario: a lock made on the first day of the year 2000 that holds
/// nothing; a `mkdir` that, when it is asked to make the claim in the lock,
/// first makes there a folder named by the number of this test's own
/// process, as a build that took the lock in that instant would, and then
/// makes the claim; then a build by hand, with a `cargo` that records its
/// start. The scratch folder's `sleep` ends a shim that waits.
///
/// Expected behavior:
/// - the build says that a build of these sources is running, and is ended
///   by the `sleep` that it waits with;
/// - `cargo` was not started;
/// - the lock holds the folder of the owner that came, and no claim.
#[test]
fn a_taker_that_finds_an_owner_come_while_it_claimed_leaves_the_lock_to_it() {
    let scratch = Scratch::new("takers-claim").expect("the scratch folder is made");
    let record = scratch.path("cargo-ran");
    let own = std::process::id().to_string();
    scratch
        .program_on_path(
            "cargo",
            &format!("echo started >> '{}'\n", record.display()),
        )
        .expect("the stand-in is written");
    scratch
        .program_on_path(
            "mkdir",
            &format!(
                "case \"$*\" in\n*{KEY}.lock/claim) /bin/mkdir '{lock}/{own}' ;;\nesac\nexec /bin/mkdir \"$@\"\n",
                lock = scratch.lock().display(),
            ),
        )
        .expect("the stand-in is written");
    aged(&scratch.lock()).expect("the lock is made");

    let by_hand = scratch
        .run("build", "", &scratch.with_machine(), &[])
        .expect("the shim runs");

    let held = holds(&scratch.lock());
    fs::remove_dir_all(scratch.lock()).expect("the lock is removed");

    assert_eq!(by_hand.code, None, "{}", by_hand.out);
    assert!(
        by_hand
            .out
            .starts_with("A build of these sources is running "),
        "{}",
        by_hand.out
    );
    assert!(!record.exists());
    assert_eq!(held, [own]);
}

/// A lock in which a taker cannot put its number is not left.
///
/// Scenario: no lock; a `mkdir` that fails when it is asked to make a
/// folder in the lock, and makes every other; then a build by hand, with a
/// `cargo` that records its start. The scratch folder's `sleep` ends a shim
/// that waits.
///
/// Expected behavior:
/// - the build did not take the lock: it is ended by the `sleep` that it
///   waits with;
/// - `cargo` was not started;
/// - no lock is left for the next build to wait on.
#[test]
fn a_lock_in_which_a_taker_cannot_put_its_number_is_not_left() {
    let scratch = Scratch::new("takers-no-number").expect("the scratch folder is made");
    let record = scratch.path("cargo-ran");
    scratch
        .program_on_path(
            "cargo",
            &format!("echo started >> '{}'\n", record.display()),
        )
        .expect("the stand-in is written");
    scratch
        .program_on_path(
            "mkdir",
            &format!("case \"$*\" in\n*{KEY}.lock/*) exit 1 ;;\nesac\nexec /bin/mkdir \"$@\"\n"),
        )
        .expect("the stand-in is written");

    let by_hand = scratch
        .run("build", "", &scratch.with_machine(), &[])
        .expect("the shim runs");

    assert_eq!(by_hand.code, None, "{}", by_hand.out);
    assert!(!record.exists());
    assert!(!scratch.lock().exists());
}

/// A taker takes a lock that holds its own number: the build that had that
/// number is gone.
///
/// Scenario: a lock that holds a folder named by the number of the process
/// that the shim then runs as: a shell makes the lock with its own number,
/// and starts the shim in its own place; the shim is a build by hand, with
/// a `cargo` that leaves a program where cargo would. The scratch folder's
/// `sleep` ends a shim that waits.
///
/// Expected behavior:
/// - the build exits 0 and says where the program was built: it did not
///   wait for a build of its own number, and `sleep` was not started;
/// - the lock is let go.
#[test]
fn a_taker_takes_a_lock_that_holds_its_own_number() {
    let scratch = Scratch::new("takers-own-number").expect("the scratch folder is made");
    let made = scratch.path("product");
    fs::write(&made, product()).expect("the product is written");
    scratch
        .program_on_path("cargo", &leaves(&made))
        .expect("the stand-in is written");
    let mut shell = scratch.shell(&scratch.path("checkout"), &scratch.with_machine(), &[]);
    shell
        .args([
            "-c",
            "/bin/mkdir -p \"$1/$$\" && exec /bin/sh \"$0\" build",
            SHIM,
        ])
        .arg(scratch.lock());

    let by_hand = shell.output().expect("the shell runs");

    assert_eq!(
        by_hand.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&by_hand.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&by_hand.stdout),
        format!("Built {}\n", scratch.program().display())
    );
    assert!(!scratch.path("napped").exists());
    assert!(!scratch.lock().exists());
}

/// A taker whose own number's folder stands beside a gone owner's takes the
/// lock, and lets it go once it has built.
///
/// Scenario: a lock that holds two folders: one named `0999999999`, a
/// number that no process has and that sorts before the number of any
/// process, and one named by the number of the process that the shim then
/// runs as, as a process of that number left it, with a folder inside it
/// named `0999999998`, as the rename of a former taker left it. A shell
/// makes them, and starts the shim in its own place as a build by hand,
/// with a `cargo` that leaves a program where cargo would. The scratch
/// folder's `sleep` ends a shim that waits.
///
/// Expected behavior:
/// - the build exits 0 and says where the program was built, and `sleep`
///   was not started;
/// - the lock is let go: the gone owner's folder was not moved into the
///   taker's, and the taker's folder was removed whole.
#[test]
fn a_taker_whose_own_number_stands_beside_a_gone_owner_takes_the_lock_and_lets_it_go() {
    let scratch = Scratch::new("takers-own-beside").expect("the scratch folder is made");
    let made = scratch.path("product");
    fs::write(&made, product()).expect("the product is written");
    scratch
        .program_on_path("cargo", &leaves(&made))
        .expect("the stand-in is written");
    let mut shell = scratch.shell(&scratch.path("checkout"), &scratch.with_machine(), &[]);
    shell
        .args([
            "-c",
            "/bin/mkdir -p \"$1/0999999999\" \"$1/$$/0999999998\" && exec /bin/sh \"$0\" build",
            SHIM,
        ])
        .arg(scratch.lock());

    let by_hand = shell.output().expect("the shell runs");

    assert_eq!(
        by_hand.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&by_hand.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&by_hand.stdout),
        format!("Built {}\n", scratch.program().display())
    );
    assert!(!scratch.path("napped").exists());
    assert!(!scratch.lock().exists());
}
