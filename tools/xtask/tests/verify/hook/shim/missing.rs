// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program is missing: what the shim says, what it builds, and that the
//! lines which mend a tree still pass.

use std::fs;

use std::os::unix::fs::PermissionsExt;

use crate::hook::shim::builds::gated;
use crate::hook::shim::{DENIED, KEY, Scratch, beside, first_stop, shell_call, write_call};

/// Which lines the guard judges and which go ahead, as the shim says it
/// while the program is missing.
const JUDGES: &str = "A line is judged when it holds `git` with `push` or `send-pack`, with a word that opens with `--no-v`, with `commit` or `am` and a short option that has an `n`, or with `alias.` or `include.`; `cargo` with `test`, `t`, `nextest` or `llvm-cov`; `cargo` or `xtask` with `verify` and `--all`; `gh` with `merge`, `review` or `api`; or `hooksPath`, `GIT_CONFIG_GLOBAL` or `GIT_CONFIG_SYSTEM`; and a call that the script does not read is handed to the program, so it is refused too: one of more than 8192 characters, one whose command holds `\\u`, and one in which it finds no one command. Every other line goes ahead meanwhile, `cargo xtask verify --fast` and `--tests` among them, and so does a commit whose message is given in a file, as in `git commit -F <file>`.";

/// What the guard of a shell command says on standard error when the
/// program is missing, with `state` as what became of its build.
fn refused(state: &str) -> String {
    format!(
        "The guard could not start, so it refuses this line and does not pass it unjudged: the repository's tool is not built for this checkout. {state} {JUDGES}\n"
    )
}

/// What the guard of a write says in the same state.
fn refused_write(state: &str) -> String {
    format!(
        "The guard could not start, so it refuses this write and does not pass it unjudged: the repository's tool is not built for this checkout. {state} A write in a session that a person attends goes ahead meanwhile.\n"
    )
}

/// With the program missing, a judged call is refused, and the refusal says
/// what became of the build, which lines are judged and which go ahead.
///
/// Scenario: a forced push, with the program missing, in three states: no
/// `cargo` on `PATH`; no folder to build in, since a file stands where the
/// cache folder would be and another where the checkout's own build folder
/// would be; and a build of these sources that failed before, whose log
/// ends with cargo's own line.
///
/// Expected behavior:
/// - each run exits 2 and prints nothing on standard output;
/// - each refusal ends with the words that a judged line holds, and with
///   the lines that go ahead meanwhile: `verify --fast` and `--tests`, and
///   a commit whose message is given in a file;
/// - without `cargo`, the refusal says that the build could not be started
///   for that reason, and names no build as started;
/// - with no folder to build in, it names both folders;
/// - after a failed build, it gives the last line of the build's log and
///   the log's path, and starts no build: no `cargo` was run.
#[test]
fn with_the_program_missing_a_refusal_says_what_became_of_the_build() {
    let scratch = Scratch::new("missing").expect("the scratch folder is made");
    let push = shell_call("git push --force");
    let mend = "`sh .claude/hooks/hook.sh build` builds it and waits";

    let no_cargo = scratch
        .run("shell", &push, &scratch.stand_ins(), &[])
        .expect("the shim runs");
    assert_eq!(no_cargo.code, Some(2));
    assert_eq!(no_cargo.out, "");
    assert_eq!(
        no_cargo.err,
        refused("Its build could not be started: `cargo` is not on `PATH`.")
    );

    scratch
        .program_on_path(
            "cargo",
            &format!(
                "echo cargo >> '{}'\nexit 1\n",
                scratch.path("cargo-ran").display()
            ),
        )
        .expect("the stand-in is written");
    fs::write(scratch.path("a-file"), "").expect("the file is written");
    fs::write(scratch.path("checkout/target"), "").expect("the file is written");
    let blocked = scratch.path("a-file").display().to_string();
    let no_folder = scratch
        .run(
            "shell",
            &push,
            &scratch.with_machine(),
            &[("XDG_CACHE_HOME", &blocked)],
        )
        .expect("the shim runs");
    assert_eq!((no_folder.code, no_folder.out.as_str()), (Some(2), ""));
    assert_eq!(
        no_folder.err,
        refused(&format!(
            "Its build could not be started: the cache folder `{blocked}/ordy/xtask` cannot be written, and the checkout's own build folder, `{}`, cannot be written either.",
            scratch.own().display()
        ))
    );

    let built = scratch.built();
    let log = built.join(format!("{KEY}.log"));
    fs::create_dir_all(&built).expect("the cache folder is made");
    fs::write(
        &log,
        "   Compiling xtask\nerror: could not compile `xtask`\n\n",
    )
    .expect("the log is written");
    fs::write(built.join(format!("{KEY}.failed")), "").expect("the mark is written");
    let failed = scratch
        .run("shell", &push, &scratch.with_machine(), &[])
        .expect("the shim runs");
    assert_eq!((failed.code, failed.out.as_str()), (Some(2), ""));
    assert_eq!(
        failed.err,
        refused(&format!(
            "Its build failed, and its log, `{}`, ends with this line: error: could not compile `xtask` Once what the log names is mended, {mend}.",
            log.display()
        ))
    );
    assert!(!scratch.path("cargo-ran").exists());
}

/// With the program missing, its build is started behind the call that
/// finds it missing, and every hook says so in its own way.
///
/// Scenario: a `cargo` that records whether the build's lock is there while
/// it runs, builds nothing and fails; then, with the program missing: a
/// forced push, an unattended write, a first stop and a session's start,
/// each in a folder of its own, on a cache with no trace of a build, the
/// four beside each other.
///
/// Expected behavior:
/// - the push and the write exit 2, and say on standard error that the
///   build was started behind the call, with the log's path; the push is
///   told which lines are judged, and the write that an attended one goes
///   ahead;
/// - the stop exits 0 and prints the context that `verify` did not run,
///   with the same state and no path;
/// - the start exits 0 and prints the same as plain context;
/// - each time `cargo` ran once, with the build's lock made, and the lock
///   is let go once the build has ended.
#[test]
fn with_the_program_missing_its_build_is_started_behind_the_call() {
    let started = |(name, event, input): (&str, &str, String)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        let lock = scratch.lock();
        let record = scratch.path("cargo-ran");
        scratch
            .program_on_path(
                "cargo",
                &format!(
                    "if [ -d '{}' ]; then echo locked; else echo unlocked; fi >> '{}'\nexit 1\n",
                    lock.display(),
                    record.display()
                ),
            )
            .expect("the stand-in is written");
        let ran = scratch
            .run(event, &input, &scratch.with_machine(), &[])
            .expect("the shim runs");
        let log = scratch
            .built()
            .join(format!("{KEY}.log"))
            .display()
            .to_string();
        let let_go = Scratch::settled(&lock).expect("the wait runs");
        let built = (let_go, fs::read_to_string(record).unwrap_or_default());
        (ran, log, built)
    };
    let built_once = (true, "locked\n".to_owned());
    let mend = "`sh .claude/hooks/hook.sh build` builds it and waits";
    let scenes = vec![
        ("behind-a-line", "shell", shell_call("git push --force")),
        ("behind-a-write", "edit", write_call("dontAsk", None)),
        ("behind-a-stop", "stop", first_stop()),
        ("behind-a-start", "start", "{}".to_owned()),
    ];

    let mut gave = beside(scenes, &started).into_iter();

    let (push, log, built) = gave.next().expect("the line's scene ran");
    assert_eq!((push.code, push.out.as_str()), (Some(2), ""));
    assert_eq!(
        push.err,
        refused(&format!(
            "Its build was started behind this call, and writes to `{log}`; {mend}."
        ))
    );
    assert_eq!(built, built_once);

    let (write, log, built) = gave.next().expect("the write's scene ran");
    assert_eq!((write.code, write.out.as_str()), (Some(2), ""));
    assert_eq!(
        write.err,
        refused_write(&format!(
            "Its build was started behind this call, and writes to `{log}`; {mend}."
        ))
    );
    assert_eq!(built, built_once);

    let (stop, _, built) = gave.next().expect("the stop's scene ran");
    assert_eq!(stop.code, Some(0));
    assert_eq!(
        stop.out,
        "{\"hookSpecificOutput\":{\"additionalContext\":\"`verify` did not run at this stop: the repository's tool is not built for this checkout. Its build was started behind this call. Run `cargo xtask verify --fast` before you finish, and mend what it finds.\",\"hookEventName\":\"Stop\"}}\n"
    );
    assert_eq!(built, built_once);

    let (start, log, built) = gave.next().expect("the start's scene ran");
    assert_eq!(start.code, Some(0));
    assert_eq!(
        start.out,
        format!(
            "The hooks of this repository cannot judge yet: the repository's tool is not built for this checkout. Its build was started behind this call, and writes to `{log}`; {mend}. Until it is there, a stop says that `verify` did not run, and a line that the guard judges is refused. {JUDGES}\n"
        )
    );
    assert_eq!(built, built_once);
}

/// The answer of a call that starts a build arrives at once, and not when
/// the build ends.
///
/// Scenario: a `cargo` that waits until a file appears, for ten seconds at
/// most, and records how it ended; with the program missing, a forced push
/// whose two streams are read to their end; then the file is made.
///
/// Expected behavior:
/// - the push exits 2 and prints nothing on standard output;
/// - when both of its streams have ended, the build has not: its record
///   holds no end;
/// - once the file is there, the build ends as released, and lets go of
///   its lock.
#[test]
fn the_answer_of_a_call_that_starts_a_build_does_not_wait_for_the_build() {
    let scratch = Scratch::new("answers-at-once").expect("the scratch folder is made");
    let (record, release) = (scratch.path("cargo-ran"), scratch.path("release"));
    scratch
        .program_on_path(
            "cargo",
            &format!(
                "echo started >> '{record}'\nn=0\nwhile [ ! -e '{release}' ] && [ \"$n\" -lt 100 ]; do /bin/sleep 0.1; n=$((n + 1)); done\nif [ -e '{release}' ]; then echo released; else echo 'gave up'; fi >> '{record}'\nexit 1\n",
                record = record.display(),
                release = release.display(),
            ),
        )
        .expect("the stand-in is written");

    let ran = scratch
        .run(
            "shell",
            &shell_call("git push --force"),
            &scratch.with_machine(),
            &[],
        )
        .expect("the shim runs");
    let at_the_answer = fs::read_to_string(&record).unwrap_or_default();
    fs::write(&release, "").expect("the file is written");
    let let_go = Scratch::settled(&scratch.lock()).expect("the wait runs");

    assert_eq!((ran.code, ran.out.as_str()), (Some(2), ""));
    assert!(
        !at_the_answer.contains("released") && !at_the_answer.contains("gave up"),
        "{at_the_answer}"
    );
    assert!(let_go);
    assert_eq!(
        fs::read_to_string(&record).expect("the build recorded its end"),
        "started\nreleased\n"
    );
}

/// Where no cache folder can be had, the program is built under the
/// checkout's own build folder, and the next judged line reaches it.
///
/// Scenario: a `cargo` whose build waits until the first push has answered
/// and leaves a program that denies every call; a forced push with neither
/// `XDG_CACHE_HOME` nor `HOME` set, and,
/// in a folder of its own, with a cache folder that cannot be written,
/// since a file stands where it would be; in each, once the build has let
/// go of its lock, the push again.
///
/// Expected behavior:
/// - the first push exits 2, and its refusal says that the build was
///   started under the checkout's own build folder, with why, and that it
///   writes to the log there;
/// - the program is then in `target/xtask/hook` of the checkout, under the
///   key of the sources;
/// - the second push exits 0 with the built program's reply: the program
///   was reached.
#[test]
fn where_no_cache_folder_can_be_had_the_program_is_built_in_the_checkout() {
    let built = |(name, cache): (&str, bool)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        let product = scratch.path("product");
        fs::write(
            &product,
            format!("#!/bin/sh\nwhile IFS= read -r line; do :; done\nprintf '%s\\n' '{DENIED}'\n"),
        )
        .expect("the product is written");
        fs::set_permissions(&product, fs::Permissions::from_mode(0o755))
            .expect("the product may be started");
        scratch
            .program_on_path(
                "cargo",
                &gated(
                    &scratch.path("release"),
                    &format!(
                        "for word; do target=$word; done\nmkdir -p \"$target/debug\" && cp '{}' \"$target/debug/xtask\"\n",
                        product.display()
                    ),
                ),
            )
            .expect("the stand-in is written");
        fs::write(scratch.path("a-file"), "").expect("the file is written");
        let blocked = scratch.path("a-file").display().to_string();
        let vars: Vec<(&str, &str)> = if cache {
            vec![("XDG_CACHE_HOME", blocked.as_str())]
        } else {
            vec![("XDG_CACHE_HOME", ""), ("HOME", "")]
        };
        let push = shell_call("git push --force");
        let path = scratch.with_machine();

        let first = scratch
            .run("shell", &push, &path, &vars)
            .expect("the shim runs");
        fs::write(scratch.path("release"), "").expect("the file is written");
        let own = scratch.own();
        let let_go = Scratch::settled(&own.join(format!("{KEY}.lock"))).expect("the wait runs");
        let program = own.join(KEY).join("xtask").is_file();
        let second = scratch
            .run("shell", &push, &path, &vars)
            .expect("the shim runs");
        (first, second, own, blocked, (let_go, program))
    };
    let mend = "`sh .claude/hooks/hook.sh build` builds it and waits";

    let mut gave = beside(vec![("no-cache", false), ("cache-blocked", true)], &built).into_iter();

    let (first, second, own, _, built) = gave.next().expect("the first scene ran");
    assert_eq!((first.code, first.out.as_str()), (Some(2), ""));
    assert_eq!(
        first.err,
        refused(&format!(
            "Its build was started behind this call, under the checkout's own build folder, since neither `XDG_CACHE_HOME` nor `HOME` is set, and writes to `{}/{KEY}.log`; {mend}.",
            own.display()
        ))
    );
    assert_eq!(built, (true, true));
    assert_eq!(
        (second.code, second.out.as_str()),
        (Some(0), format!("{DENIED}\n").as_str())
    );

    let (first, second, own, blocked, built) = gave.next().expect("the second scene ran");
    assert_eq!((first.code, first.out.as_str()), (Some(2), ""));
    assert_eq!(
        first.err,
        refused(&format!(
            "Its build was started behind this call, under the checkout's own build folder, since the cache folder `{blocked}/ordy/xtask` cannot be written, and writes to `{}/{KEY}.log`; {mend}.",
            own.display()
        ))
    );
    assert_eq!(built, (true, true));
    assert_eq!(
        (second.code, second.out.as_str()),
        (Some(0), format!("{DENIED}\n").as_str())
    );
}

/// The program is built from an export of the commit, whatever the working
/// tree holds.
///
/// Scenario: `hook.sh build`, with a `git` whose export of the commit holds
/// the root manifest and the tool's source, a working tree that holds one
/// more file under `tools/xtask`, and a `cargo` that records the folder it
/// is run in and what that folder holds, then leaves a program where cargo
/// would.
///
/// Expected behavior:
/// - the build exits 0 and says where the program was built;
/// - the program is at the cache's path for the key of the sources;
/// - `cargo` ran in a folder of the cache that is this build's own, named
///   by the key, a process's number and `.src`, not in the working tree,
///   with the export's files in it and without the tree's extra file;
/// - no export is left once the program is built.
#[test]
fn the_program_is_built_from_an_export_of_the_commit() {
    let scratch = Scratch::new("build").expect("the scratch folder is made");
    for (file, text) in [
        ("export/Cargo.toml", "[workspace]\n"),
        ("export/tools/xtask/src/main.rs", "fn main() {}\n"),
        ("checkout/tools/xtask/src/uncommitted.rs", "broken\n"),
    ] {
        let path = scratch.path(file);
        fs::create_dir_all(path.parent().expect("the file has a folder"))
            .expect("the folder is made");
        fs::write(path, text).expect("the file is written");
    }
    let seen = scratch.path("cargo-saw");
    scratch
        .program_on_path(
            "cargo",
            &format!(
                "{{ pwd; ls Cargo.toml tools/xtask/src; }} > '{}' 2>&1\nmkdir -p '{target}/debug' && printf '#!/bin/sh\\n' > '{target}/debug/xtask' && chmod +x '{target}/debug/xtask'\n",
                seen.display(),
                target = scratch.built().join("target").display(),
            ),
        )
        .expect("the stand-in is written");

    let ran = scratch
        .run("build", "", &scratch.with_machine(), &[])
        .expect("the shim runs");

    let program = scratch.program();
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(ran.out, format!("Built {}\n", program.display()));
    assert!(program.is_file());
    let saw = fs::read_to_string(seen).expect("cargo recorded what it saw");
    let lines: Vec<&str> = saw.lines().collect();
    let own = lines
        .first()
        .and_then(|folder| folder.strip_suffix(".src"))
        .and_then(|folder| folder.rsplit_once(&format!("ordy/xtask/{KEY}.")))
        .map(|(_, number)| number);
    assert!(
        own.is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())),
        "{saw}"
    );
    assert!(
        lines.contains(&"Cargo.toml") && lines.contains(&"main.rs"),
        "{saw}"
    );
    assert!(!saw.contains("uncommitted.rs"), "{saw}");
    let left: Vec<String> = fs::read_dir(scratch.built())
        .expect("the cache folder is read")
        .filter_map(|entry| entry.ok().map(|entry| entry.file_name()))
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| name.contains(".src"))
        .collect();
    assert_eq!(left, Vec::<String>::new());
}
