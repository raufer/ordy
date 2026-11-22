// SPDX-License-Identifier: MIT OR Apache-2.0
//! One build of the program at a time: a build by hand and a build behind
//! a call take the same lock, and a build by hand answers for what it
//! built. `locks.rs` holds whose the lock is and when it is taken over.

use std::fs;
use std::path::Path;

use std::process::Command;

use crate::hook::shim::locks::{aged, held};
use crate::hook::shim::{DENIED, KEY, MACHINE, SHIM, Scratch, beside, shell_call};

/// The program that the stand-in for `cargo` leaves where cargo would: it
/// denies every call.
pub(crate) fn product() -> String {
    format!("#!/bin/sh\nwhile IFS= read -r line; do :; done\nprintf '%s\\n' '{DENIED}'\n")
}

/// The lines by which a stand-in for `cargo` leaves `product` where cargo
/// would: under the folder that its last argument names.
pub(crate) fn leaves(product: &Path) -> String {
    format!(
        "for word; do target=$word; done\nmkdir -p \"$target/debug\" && cp '{}' \"$target/debug/xtask\" && chmod +x \"$target/debug/xtask\"\n",
        product.display()
    )
}

/// The lines of a stand-in for `cargo` that wait until the file `release`
/// is there, ten seconds at most, and then run `then`. A test whose call
/// starts a build behind itself makes the file once the call has answered,
/// so that the build cannot end while the call still looks for the
/// program, and the call is answered as one whose program is missing.
pub(crate) fn gated(release: &Path, then: &str) -> String {
    format!(
        "n=0\nwhile [ ! -e '{}' ] && [ \"$n\" -lt 100 ]; do /bin/sleep 0.1; n=$((n + 1)); done\n{then}",
        release.display()
    )
}

/// What the shim says of a lock that is held: the one command that removes
/// it, with the lock's path as one word of a shell.
pub(crate) fn removes(lock: &Path) -> String {
    format!(
        "`rm -r '{}'` removes the lock of a build that no longer runs",
        lock.display().to_string().replace('\'', "'\\''")
    )
}

/// The name of the one folder that `lock` holds, which is its owner's
/// number, if the lock stands and holds one.
pub(crate) fn owner_of(lock: &Path) -> Option<String> {
    let mut held = fs::read_dir(lock).ok()?;
    let first = held.next()?.ok()?;
    Some(first.file_name().to_string_lossy().into_owned())
}

/// A build by hand waits for the build that a call started, and builds
/// nothing over it.
///
/// Scenario: a `cargo` that records its start, waits until a file appears,
/// for ten seconds at most, leaves a program where cargo would and records
/// its end, and that records any later start and fails; a `sleep` that
/// makes that file, so that the first build ends once the second waits, and
/// that ends the shim at its four hundredth wait; with the program missing,
/// a forced push, which starts the build behind itself; then
/// `hook.sh build`.
///
/// Expected behavior:
/// - the push exits 2: its build was started behind it;
/// - the build by hand exits 0, says that a build of these sources is
///   running, with its lock, its log and the command that removes the lock,
///   and that it waits, and then that the program is built;
/// - `cargo` was started once, and ended;
/// - the program is the one that the build left, whole, and the lock is let
///   go.
#[test]
fn a_build_by_hand_waits_for_the_build_that_a_call_started() {
    let scratch = Scratch::new("build-waits").expect("the scratch folder is made");
    let (record, release) = (scratch.path("cargo-ran"), scratch.path("release"));
    let (made, waited) = (scratch.path("product"), scratch.path("waited"));
    fs::write(&made, product()).expect("the product is written");
    scratch
        .program_on_path(
            "cargo",
            &format!(
                "if [ -e '{record}' ]; then echo again >> '{record}'; exit 1; fi\necho started >> '{record}'\nn=0\nwhile [ ! -e '{release}' ] && [ \"$n\" -lt 100 ]; do /bin/sleep 0.1; n=$((n + 1)); done\n{}echo ended >> '{record}'\n",
                leaves(&made),
                record = record.display(),
                release = release.display(),
            ),
        )
        .expect("the stand-in is written");
    scratch
        .program_on_path(
            "sleep",
            &format!(
                ": > '{release}'\necho waited >> '{waited}'\nn=0\nwhile read -r line; do n=$((n + 1)); done < '{waited}'\n[ \"$n\" -lt 400 ] || kill \"$PPID\"\n",
                release = release.display(),
                waited = waited.display(),
            ),
        )
        .expect("the stand-in is written");
    let path = scratch.with_machine();

    let push = scratch
        .run("shell", &shell_call("git push --force"), &path, &[])
        .expect("the shim runs");
    let by_hand = scratch.run("build", "", &path, &[]).expect("the shim runs");
    fs::write(&release, "").expect("the file is written");
    let let_go = Scratch::settled(&scratch.lock()).expect("the wait runs");

    let program = scratch.program();
    let log = scratch.built().join(format!("{KEY}.log"));
    assert_eq!((push.code, push.out.as_str()), (Some(2), ""));
    assert_eq!(by_hand.code, Some(0), "{}", by_hand.err);
    assert_eq!(
        by_hand.out,
        format!(
            "A build of these sources is running under the lock `{}`, and writes to `{}`; this one waits for it to end, and {}.\nThe program is built: {}\n",
            scratch.lock().display(),
            log.display(),
            removes(&scratch.lock()),
            program.display()
        )
    );
    assert_eq!(
        fs::read_to_string(&record).expect("cargo recorded its start"),
        "started\nended\n"
    );
    assert_eq!(
        fs::read_to_string(&program).expect("the program is there"),
        product()
    );
    assert!(let_go);
}

/// A call that arrives while a build by hand runs starts no second build.
///
/// Scenario: `hook.sh build`, with a `cargo` that records its start, gives
/// the shim a forced push while it runs, as a call that arrives during the
/// build, keeps what the shim answered, and leaves a program where cargo
/// would; any later start it records, and fails.
///
/// Expected behavior:
/// - the build by hand exits 0 and says where the program was built;
/// - the call was refused, with exit 2, and told that the build is running
///   under its lock and writes to its log, which command waits for it, and
///   which removes the lock;
/// - `cargo` was started once;
/// - the lock is let go.
#[test]
fn a_call_that_arrives_while_a_build_by_hand_runs_starts_no_second_build() {
    let scratch = Scratch::new("build-holds").expect("the scratch folder is made");
    let record = scratch.path("cargo-ran");
    let (call, answer) = (scratch.path("call"), scratch.path("answer"));
    let made = scratch.path("product");
    fs::write(&made, product()).expect("the product is written");
    fs::write(&call, shell_call("git push --force")).expect("the call is written");
    scratch
        .program_on_path(
            "cargo",
            &format!(
                "if [ -e '{record}' ]; then echo again >> '{record}'; exit 1; fi\necho started >> '{record}'\n/bin/sh '{SHIM}' shell < '{call}' > /dev/null 2> '{answer}'\necho \"exit $?\" >> '{answer}'\n{}",
                leaves(&made),
                record = record.display(),
                call = call.display(),
                answer = answer.display(),
            ),
        )
        .expect("the stand-in is written");

    let by_hand = scratch
        .run("build", "", &scratch.with_machine(), &[])
        .expect("the shim runs");
    let let_go = Scratch::settled(&scratch.lock()).expect("the wait runs");

    let log = scratch.built().join(format!("{KEY}.log"));
    assert_eq!(by_hand.code, Some(0), "{}", by_hand.err);
    assert_eq!(
        by_hand.out,
        format!("Built {}\n", scratch.program().display())
    );
    let answered = fs::read_to_string(&answer).expect("the call was answered");
    assert!(
        answered.starts_with(&format!(
            "The guard could not start, so it refuses this line and does not pass it unjudged: the repository's tool is not built for this checkout. Its build is running under the lock `{}`, and writes to `{}`; `sh .claude/hooks/hook.sh build` builds it and waits, and {}. ",
            scratch.lock().display(),
            log.display(),
            removes(&scratch.lock())
        )),
        "{answered}"
    );
    assert!(answered.ends_with("\nexit 2\n"), "{answered}");
    assert_eq!(
        fs::read_to_string(&record).expect("cargo recorded its start"),
        "started\n"
    );
    assert!(let_go);
}

/// The lines of a stand-in for `sleep` that records that the shim waited
/// and ends the shim, so that a build by hand which waits where it should
/// not is seen at once.
pub(crate) fn ends_the_wait(record: &Path) -> String {
    format!("echo waited >> '{}'\nkill \"$PPID\"\n", record.display())
}

/// A build by hand that fails exits 1, with cargo's words shown and kept
/// in the log, and lets go of the lock.
///
/// Scenario: `hook.sh build` with a `cargo` that prints one line of an
/// error on standard error and fails.
///
/// Expected behavior:
/// - the build exits 1 and prints cargo's line, and no word that a program
///   was built;
/// - the log holds cargo's line, and the mark of a failed build is there;
/// - no program is at the cache's path, and the lock is let go.
#[test]
fn a_build_by_hand_that_fails_exits_one_and_keeps_cargos_words_in_the_log() {
    let scratch = Scratch::new("build-fails").expect("the scratch folder is made");
    scratch
        .program_on_path(
            "cargo",
            "echo 'error: could not compile the tool' >&2\nexit 101\n",
        )
        .expect("the stand-in is written");

    let by_hand = scratch
        .run("build", "", &scratch.with_machine(), &[])
        .expect("the shim runs");

    let built = scratch.built();
    assert_eq!(by_hand.code, Some(1), "{}", by_hand.err);
    assert_eq!(by_hand.out, "error: could not compile the tool\n");
    assert_eq!(
        fs::read_to_string(built.join(format!("{KEY}.log"))).expect("the log is there"),
        "error: could not compile the tool\n"
    );
    assert!(built.join(format!("{KEY}.failed")).exists());
    assert!(!scratch.program().exists());
    assert!(!scratch.lock().exists());
}

/// A build by hand takes over a lock that a build left long ago, and waits
/// for no one.
///
/// Scenario: a lock of these sources made on the first day of the year
/// 2000, which no build holds; `hook.sh build`, with a `cargo` that leaves
/// a program where cargo would, and a `sleep` that records a wait and ends
/// the shim.
///
/// Expected behavior:
/// - the build exits 0 and says where the program was built, and nothing
///   of a build that is running;
/// - the shim did not wait: `sleep` was not started;
/// - the lock is let go.
#[test]
fn a_build_by_hand_takes_over_a_lock_that_a_build_left_long_ago() {
    let scratch = Scratch::new("build-stale").expect("the scratch folder is made");
    let (made, waited) = (scratch.path("product"), scratch.path("waited"));
    fs::write(&made, product()).expect("the product is written");
    scratch
        .program_on_path("cargo", &leaves(&made))
        .expect("the stand-in is written");
    scratch
        .program_on_path("sleep", &ends_the_wait(&waited))
        .expect("the stand-in is written");
    aged(&scratch.lock()).expect("the lock is made");

    let by_hand = scratch
        .run("build", "", &scratch.with_machine(), &[])
        .expect("the shim runs");

    assert_eq!(by_hand.code, Some(0), "{}", by_hand.err);
    assert_eq!(
        by_hand.out,
        format!("Built {}\n", scratch.program().display())
    );
    assert!(!waited.exists());
    assert!(!scratch.lock().exists());
}

/// A build by hand with no folder to build in says so, and neither waits
/// nor builds.
///
/// Scenario: `hook.sh build` where a file stands where the cache folder
/// would be and another where the checkout's own build folder would be,
/// with a `cargo` that records its start and a `sleep` that records a wait
/// and ends the shim.
///
/// Expected behavior:
/// - the build exits 1;
/// - it says on standard output why it builds under the checkout's own
///   build folder, and on standard error that this folder cannot be
///   written;
/// - neither `cargo` nor `sleep` was started.
#[test]
fn a_build_by_hand_with_no_folder_to_build_in_says_so() {
    let scratch = Scratch::new("build-nowhere").expect("the scratch folder is made");
    let (ran, waited) = (scratch.path("cargo-ran"), scratch.path("waited"));
    scratch
        .program_on_path("cargo", &format!("echo started >> '{}'\n", ran.display()))
        .expect("the stand-in is written");
    scratch
        .program_on_path("sleep", &ends_the_wait(&waited))
        .expect("the stand-in is written");
    fs::write(scratch.path("a-file"), "").expect("the file is written");
    fs::write(scratch.path("checkout/target"), "").expect("the file is written");
    let blocked = scratch.path("a-file").display().to_string();

    let by_hand = scratch
        .run(
            "build",
            "",
            &scratch.with_machine(),
            &[("XDG_CACHE_HOME", &blocked)],
        )
        .expect("the shim runs");

    assert_eq!(by_hand.code, Some(1));
    assert_eq!(
        by_hand.out,
        format!(
            "hook.sh: the cache folder `{blocked}/importa/xtask` cannot be written, so the program is built under the checkout's own build folder.\n"
        )
    );
    assert_eq!(
        by_hand.err,
        format!(
            "hook.sh: the folder to build the program in, `{}`, cannot be written.\n",
            scratch.own().display()
        )
    );
    assert!(!ran.exists() && !waited.exists());
}

/// A build by hand whose lock another build took over leaves that lock to
/// its owner.
///
/// Scenario: `hook.sh build`, with a `cargo` that renames the folder which
/// the lock holds to the number of this test's own process, as a build
/// that took the lock over would, and leaves a program where cargo would.
///
/// Expected behavior:
/// - the build exits 0 and says where the program was built;
/// - the lock still stands, and names this test's process as its owner.
#[test]
fn a_build_by_hand_whose_lock_was_taken_over_leaves_it_to_its_owner() {
    let scratch = Scratch::new("build-lock-taken").expect("the scratch folder is made");
    let (made, own) = (scratch.path("product"), std::process::id().to_string());
    fs::write(&made, product()).expect("the product is written");
    scratch
        .program_on_path(
            "cargo",
            &format!(
                "mv '{lock}'/* '{lock}/{own}'\n{}",
                leaves(&made),
                lock = scratch.lock().display(),
            ),
        )
        .expect("the stand-in is written");

    let by_hand = scratch
        .run("build", "", &scratch.with_machine(), &[])
        .expect("the shim runs");
    let owner = owner_of(&scratch.lock());
    fs::remove_dir_all(scratch.lock()).expect("the lock is removed");

    assert_eq!(by_hand.code, Some(0), "{}", by_hand.err);
    assert_eq!(
        by_hand.out,
        format!("Built {}\n", scratch.program().display())
    );
    assert_eq!(owner, Some(own));
}

/// The command that a refusal gives to remove a lock names the lock's path
/// as one word of a shell.
///
/// Scenario: two checkouts, each in a scratch folder of its own, beside
/// each other: one under a folder whose name holds a blank, `sp ace`, and
/// one under a folder whose name holds a single quote, `o'clock`; with no
/// cache folder set, so that the program is built under the checkout's own
/// build folder; a lock there whose owner is this test's own process; and a
/// forced push with the program missing. A folder `sp` stands beside the
/// first, named as its path is up to the blank. Then the command that the
/// refusal gives between its backticks is given to a shell, as it is
/// spelled.
///
/// Expected behavior:
/// - each push exits 2, and its refusal gives `rm -r` and the lock's path
///   between single quotes, with a quote inside it closed, escaped and
///   opened again;
/// - given to a shell, each command ends well and removes the lock;
/// - the folder `sp` is still there.
#[test]
fn the_command_that_removes_a_lock_names_its_path_as_one_word_of_a_shell() {
    let refused = |(name, folder): (&str, &str)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        let checkout = scratch.path(folder).join("checkout");
        fs::create_dir_all(&checkout).expect("the checkout is made");
        fs::create_dir_all(scratch.path("sp")).expect("the folder is made");
        let answer = scratch.path("git-answers");
        fs::write(
            &answer,
            format!("{}\naaaa\nbbbb\ncccc\n", checkout.display()),
        )
        .expect("git's answer is written");
        scratch
            .program_on_path(
                "git",
                &format!(
                    "case \"$*\" in\n*'rev-parse --show-toplevel'*) while IFS= read -r line; do printf '%s\\n' \"$line\"; done < '{}' ;;\nesac\n",
                    answer.display()
                ),
            )
            .expect("the stand-in is written");
        scratch
            .program_on_path("cargo", "exit 1\n")
            .expect("the stand-in is written");
        let lock = checkout.join(format!("target/xtask/hook/{KEY}.lock"));
        held(&lock, &std::process::id().to_string(), 2).expect("the lock is made");

        let push = scratch
            .run_in(
                &checkout,
                "shell",
                &shell_call("git push --force"),
                &scratch.with_machine(),
                &[("XDG_CACHE_HOME", ""), ("HOME", "")],
            )
            .expect("the shim runs");
        let command = push
            .err
            .split_once("and `rm -r ")
            .and_then(|(_, rest)| rest.split_once("` removes the lock"))
            .map_or_default(|(path, _)| format!("rm -r {path}"));
        let removed = Command::new("/bin/sh")
            .args(["-c", &command])
            .env_clear()
            .env("PATH", MACHINE)
            .status()
            .expect("the shell runs");
        let expected = format!(
            "rm -r '{}'",
            lock.display().to_string().replace('\'', "'\\''")
        );
        let left = (lock.exists(), scratch.path("sp").is_dir());
        (push.code, command, expected, removed.success(), left)
    };
    let scenes = vec![("quoted-blank", "sp ace"), ("quoted-quote", "o'clock")];

    let gave = beside(scenes, &refused);

    for (code, command, expected, removed, left) in gave {
        assert_eq!(code, Some(2));
        assert_eq!(command, expected);
        assert!(removed, "{command}");
        assert_eq!(left, (false, true), "{command}");
    }
}
