// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program is missing: what the shim says, what it builds, and that the
//! lines which mend a tree still pass.

use std::fs;

use crate::hook::shim::{KEY, Scratch, beside, first_stop, shell_call, write_call};

/// Which lines the guard judges and which go ahead, as the shim says it
/// while the program is missing.
const JUDGES: &str = "A line is judged when it holds `git` with `push`, with a word that opens with `--no-v`, or with `commit` and a short option that has an `n`; `cargo` with `test`, `t` or `nextest`; `cargo` or `xtask` with `verify` and `--all`; or `hooksPath`; the description of a call is read with its command. Every other line goes ahead meanwhile, `cargo xtask verify --fast` and `--tests` among them, and so does a commit whose message is given in a file, as in `git commit -F <file>`.";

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
/// Scenario: a forced push, with the program missing, in four states: no
/// `cargo` on `PATH`; neither `XDG_CACHE_HOME` nor `HOME` set; a cache
/// folder that cannot be written, since a file stands where it would be;
/// and a build of these sources that failed before, whose log ends with
/// cargo's own line.
///
/// Expected behavior:
/// - each run exits 2 and prints nothing on standard output;
/// - each refusal ends with the words that a judged line holds, and with
///   the lines that go ahead meanwhile: `verify --fast` and `--tests`, and
///   a commit whose message is given in a file;
/// - without `cargo`, the refusal says that the build could not be started
///   for that reason, and names no build as started;
/// - without a folder for the cache, it says so;
/// - with a cache folder that cannot be written, it names the folder;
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

    let no_cache = scratch
        .run(
            "shell",
            &push,
            &scratch.stand_ins(),
            &[("HOME", ""), ("XDG_CACHE_HOME", "")],
        )
        .expect("the shim runs");
    assert_eq!((no_cache.code, no_cache.out.as_str()), (Some(2), ""));
    assert_eq!(
        no_cache.err,
        refused(
            "Its build could not be started: neither `XDG_CACHE_HOME` nor `HOME` is set, so there is no folder to build it in."
        )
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
            "Its build could not be started: the folder `{blocked}/importa/xtask` cannot be written."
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
/// Scenario: a `cargo` that builds nothing and fails; then, with the
/// program missing: a forced push, an unattended write, a first stop and a
/// session's start, each in a folder of its own, on a cache with no trace
/// of a build, the four beside each other.
///
/// Expected behavior:
/// - the push and the write exit 2, and say on standard error that the
///   build was started behind the call, with the log's path; the push is
///   told which lines are judged, and the write that an attended one goes
///   ahead;
/// - the stop exits 0 and prints the context that `verify` did not run,
///   with the same state and no path;
/// - the start exits 0 and prints the same as plain context;
/// - each time the build's lock is made and let go, and `cargo` was run.
#[test]
fn with_the_program_missing_its_build_is_started_behind_the_call() {
    let started = |(name, event, input): (&str, &str, String)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        scratch
            .program_on_path(
                "cargo",
                &format!(
                    "echo cargo >> '{}'\nexit 1\n",
                    scratch.path("cargo-ran").display()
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
        let lock = scratch.built().join(format!("{KEY}.lock"));
        for _ in 0..2_000_000 {
            if !lock.exists() && scratch.path("cargo-ran").exists() {
                break;
            }
            std::thread::yield_now();
        }
        let built = !lock.exists() && scratch.path("cargo-ran").exists();
        (ran, log, built)
    };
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
    assert!(built);

    let (write, log, built) = gave.next().expect("the write's scene ran");
    assert_eq!((write.code, write.out.as_str()), (Some(2), ""));
    assert_eq!(
        write.err,
        refused_write(&format!(
            "Its build was started behind this call, and writes to `{log}`; {mend}."
        ))
    );
    assert!(built);

    let (stop, _, built) = gave.next().expect("the stop's scene ran");
    assert_eq!(stop.code, Some(0));
    assert_eq!(
        stop.out,
        "{\"hookSpecificOutput\":{\"additionalContext\":\"`verify` did not run at this stop: the repository's tool is not built for this checkout. Its build was started behind this call. Run `cargo xtask verify --fast` before you finish, and mend what it finds.\",\"hookEventName\":\"Stop\"}}\n"
    );
    assert!(built);

    let (start, log, built) = gave.next().expect("the start's scene ran");
    assert_eq!(start.code, Some(0));
    assert_eq!(
        start.out,
        format!(
            "The hooks of this repository cannot judge yet: the repository's tool is not built for this checkout. Its build was started behind this call, and writes to `{log}`; {mend}. Until it is there, a stop says that `verify` did not run, and a line that the guard judges is refused. {JUDGES}\n"
        )
    );
    assert!(built);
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
/// - `cargo` ran in a folder of the cache, not in the working tree, with
///   the export's files in it and without the tree's extra file;
/// - the export is removed once the program is built.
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
    let export = scratch.built().join(format!("{KEY}.src"));
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(ran.out, format!("Built {}\n", program.display()));
    assert!(program.is_file());
    let saw = fs::read_to_string(seen).expect("cargo recorded what it saw");
    let lines: Vec<&str> = saw.lines().collect();
    assert!(
        lines
            .first()
            .is_some_and(|folder| folder.ends_with(&format!("importa/xtask/{KEY}.src"))),
        "{saw}"
    );
    assert!(
        lines.contains(&"Cargo.toml") && lines.contains(&"main.rs"),
        "{saw}"
    );
    assert!(!saw.contains("uncommitted.rs"), "{saw}");
    assert!(!export.exists());
}
