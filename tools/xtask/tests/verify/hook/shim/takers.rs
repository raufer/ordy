// SPDX-License-Identifier: MIT OR Apache-2.0
//! One taker alone wins a lock that may change hands: several builds that
//! start at once on the lock that a build left when it was ended.

use std::fs;
use std::io;
use std::path::Path;

use crate::hook::shim::builds::{leaves, product};
use crate::hook::shim::{DENIED, KEY, Scratch, beside, shell_call};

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
/// forced pushes, with a `cargo` that records the folder it is started in,
/// takes a fifth of a second and leaves a program where cargo would, and a
/// `sleep` that takes a twentieth of a second and ends the shim at its
/// 400th wait. The round ends once the lock is let go.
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
            "if [ ! -e '{first}' ]; then\n  : > '{first}'\n  for owner in '{lock}'/*; do kill -s KILL \"${{owner##*/}}\"; done\n  exit 1\nfi\npwd >> '{}'\n/bin/sleep 0.2\n{}",
            record.display(),
            leaves(&made),
            first = first.display(),
            lock = scratch.lock().display()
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
    let takers = vec!["build", "shell", "build", "shell", "build", "shell"];

    let take = |event: &str| {
        let input = if event == "shell" { push.as_str() } else { "" };
        scratch.run(event, input, &path, &[])
    };
    let ran: Vec<_> = takers
        .iter()
        .copied()
        .zip(beside(takers.clone(), &take))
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
/// records the folder it is started in, and takes a fifth of a second.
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
