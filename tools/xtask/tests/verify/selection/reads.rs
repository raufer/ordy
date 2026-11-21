// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file that a crate's source reads from outside its own folder runs that
//! crate's tests. `cases/selection/reads-tree.txt` holds a stand-in tree: at
//! the paths of ten files of this repository that read a file from outside
//! their crate's folder, files cut to those calls; the tool's root, as the
//! clean machine holds it; a file of no path of this repository, whose two
//! paths leave it; and what the real ast-grep printed for them all, with
//! the rules that the reading sends. `reads-unfollowed.txt` holds the same
//! tree with one file more, three of whose paths are followed to no file,
//! and one of whose lines names the top twice. What each form of a call
//! names is held in `reads/sample.rs`.

mod sample;

use crate::fake::{Fake, exits, metadata, run};
use crate::hook::{STOP, part};

/// The stand-in tree whose every path is followed to its end.
const TREE: &str = include_str!("../cases/selection/reads-tree.txt");
/// The same tree, with a file of the tool that names the top and a folder
/// that is followed no further.
const UNFOLLOWED: &str = include_str!("../cases/selection/reads-unfollowed.txt");
/// What marks the command line of the reading: its folder of copies.
const READING: &str = "/r/target/xtask/reads/sgconfig.yml";

/// The nine files that the list of the workspace's build held only because
/// the tool's source embeds them.
const LEFT: [&str; 9] = [
    "crates/map.toml",
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "NOTICE",
    "python/LICENSE-APACHE",
    "python/LICENSE-MIT",
    "python/NOTICE",
    "pyproject.toml",
    "python/pyproject.toml",
];

/// The tool and the command line's face, as `cargo metadata --no-deps`
/// describes them, cut to what the tool reads.
fn two_crates() -> String {
    metadata("0.13.6").replace(
        "],\"workspace_root\"",
        r#",{"name":"importa-cli","manifest_path":"/r/crates/faces/cli/Cargo.toml","dependencies":[],"targets":[{"name":"importa_cli","kind":["lib"]},{"name":"it","kind":["test"]}]}],"workspace_root""#,
    )
}

/// The machine that holds the files of `case` and answers the reading with
/// what the case recorded, in git, with `path` changed against `main`.
fn reading(case: &str, path: &str) -> Fake {
    let (files, scan) = case.split_once("=== $ ").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    let mut fake = Fake::clean()
        .answering("cargo metadata", exits(0, &two_crates()))
        .answering(READING, exits(0, printed))
        .in_git(&format!("M\0{path}\0"), "");
    for section in files.split("=== ").skip(1) {
        let (file, text) = section.split_once('\n').unwrap_or((section, ""));
        fake = fake.with_file(file, text);
    }
    fake
}

/// The run of every test of the workspace, as `verify` starts nextest.
const WHOLE: &str = "cargo nextest run --workspace --profile verify --tool-config-file xtask:/r/tools/xtask/nextest.toml --tool-config-file xtask-store:/r/target/xtask/nextest-store.toml --user-config-file none --cargo-message-format json";

/// What the note of the tests' stage adds after its counts in the run
/// `ran`; none when it adds nothing, or when the stage did not run.
fn added(ran: &crate::fake::Run) -> Option<String> {
    ran.err
        .iter()
        .find(|line| line.starts_with("note: `nextest` ran"))
        .and_then(|line| line.split_once("failed tool(s). "))
        .map(|(_, said)| said.to_owned())
}

/// The run of every test of the crates that `chosen` chooses, as `verify`
/// starts nextest.
fn nextest(chosen: &str) -> String {
    format!(
        "cargo nextest run {chosen} --no-tests warn --profile verify --tool-config-file xtask:/r/tools/xtask/nextest.toml --tool-config-file xtask-store:/r/target/xtask/nextest-store.toml --user-config-file none --cargo-message-format json"
    )
}

/// A change to a file that the tool's source embeds runs the tool's tests,
/// for each of the nine files that the list of the workspace's build held
/// only because the tool embeds it.
///
/// Scenario: the members are the nine files, written out here: the map, the
/// two licence texts and the notice, their three copies under `python/`, and
/// the two projects that build the wheels. Each is the one changed path on
/// the stand-in tree, and `verify --tests` runs.
///
/// Expected behavior:
/// - the reading of the sources is started once;
/// - nextest is started once, on every test of `xtask` and of no other
///   crate, and not on the whole workspace.
#[test]
fn a_file_that_left_the_list_of_the_build_still_runs_the_tests_of_the_tool_that_embeds_it() {
    for file in LEFT {
        let fake = reading(TREE, file);

        run("verify --tests --base main", &fake);

        assert_eq!(fake.lines(READING).len(), 1, "{file}");
        assert_eq!(fake.lines("nextest run"), [nextest("-p xtask")], "{file}");
    }
}

/// A change to a file that a crate's source reads, and that belongs to no
/// crate, runs the tests of each crate that reads it.
///
/// Scenario: the members are seven files that no list held, each the one
/// changed path on the stand-in tree: the page of the governance, the
/// workflow, the table of the hooks, which the tool embeds among a macro's
/// arguments, and the page of the versioning, each embedded by the tool; the
/// shim of the hooks, which the tool names by `concat!` from its own
/// folder; a second workflow, a file under the folder that the tool names by
/// `join` from its own folder; and the page on the output, which the
/// command line's face embeds.
///
/// Expected behavior:
/// - for the six that the tool reads, nextest is started once, on every
///   test of `xtask` alone;
/// - for the page on the output, on every test of `importa-cli` alone;
/// - the note of the tests' stage adds nothing: each path was followed to
///   its end, and none is the top.
#[test]
fn a_file_of_no_crate_that_a_crate_s_source_reads_runs_that_crate_s_tests() {
    for (file, chosen) in [
        ("GOVERNANCE.md", "-p xtask"),
        (".github/workflows/ci.yml", "-p xtask"),
        (".claude/settings.json", "-p xtask"),
        ("docs/versioning.md", "-p xtask"),
        (".claude/hooks/hook.sh", "-p xtask"),
        (".github/workflows/release.yml", "-p xtask"),
        ("docs/spec/output.md", "-p importa-cli"),
    ] {
        let fake = reading(TREE, file);

        let run = run("verify --tests --base main", &fake);

        assert_eq!(fake.lines("nextest run"), [nextest(chosen)], "{file}");
        assert_eq!(added(&run), None, "{file}");
    }
}

/// A file of one crate that another crate's source reads runs the tests of
/// both.
///
/// Scenario: on the stand-in tree a golden of the command line's face
/// changes, a file of `importa-cli` that the tool embeds; then a golden
/// beside it, which the tool does not embed.
///
/// Expected behavior:
/// - for the embedded golden, nextest is started once, on every test of
///   `importa-cli`, which holds it, and of `xtask`, which reads it;
/// - for the other, on every test of `importa-cli` alone.
#[test]
fn a_file_of_one_crate_that_another_reads_runs_the_tests_of_both() {
    let embedded = reading(TREE, "crates/faces/cli/tests/it/goldens/json/tree.json");
    let beside = reading(TREE, "crates/faces/cli/tests/it/goldens/json/leaf.json");

    run("verify --tests --base main", &embedded);
    run("verify --tests --base main", &beside);

    assert_eq!(
        embedded.lines("nextest run"),
        [nextest("-p importa-cli -p xtask")]
    );
    assert_eq!(beside.lines("nextest run"), [nextest("-p importa-cli")]);
}

/// A file that no crate holds or reads runs no test, and with nothing
/// changed the sources are not read.
///
/// Scenario: on the stand-in tree, one of whose files names two paths that
/// leave the repository, a document changes that no crate's source names;
/// then nothing changes.
///
/// Expected behavior:
/// - for the document, the sources are read once and nextest is not
///   started;
/// - with nothing changed, neither the reading nor nextest is started.
#[test]
fn a_file_that_no_crate_reads_runs_no_test_and_no_change_reads_no_source() {
    let document = reading(TREE, "README.md");
    let nothing = reading(TREE, "README.md").in_git("", "");

    run("verify --tests --base main", &document);
    run("verify --tests --base main", &nothing);

    assert_eq!(document.lines(READING).len(), 1);
    assert!(!document.ran("nextest run"));
    assert!(!nothing.ran(READING) && !nothing.ran("nextest run"));
}

/// A change to a file of the workspace's build reads no source, and under
/// `--all` what the sources say chooses nothing.
///
/// Scenario: on the stand-in tree the lock file changes, a file of the
/// workspace's build; then `verify --all` runs for a changed document that
/// no crate's source names.
///
/// Expected behavior:
/// - the run for the lock file does not start the reading;
/// - each run starts nextest once, on the whole workspace;
/// - the note of the tests' stage adds nothing in either.
#[test]
fn a_change_to_a_file_of_the_workspace_s_build_reads_no_source() {
    let lock = reading(TREE, "Cargo.lock");
    let all = reading(TREE, "README.md");

    let of_the_lock = added(&run("verify --tests --base main", &lock));
    let of_all = added(&run("verify --tests --all --base main", &all));

    assert!(!lock.ran(READING));
    assert_eq!(lock.lines("nextest run"), [WHOLE]);
    assert_eq!(all.lines("nextest run"), [WHOLE]);
    assert_eq!((of_the_lock, of_all), (None, None));
}

/// The stop hook and `verify --fast` are handed the same crates.
///
/// Scenario: on the stand-in tree a file changes: in turn each of the nine
/// files that left the list of the workspace's build, a document that the
/// tool's source reads, and the golden of the command line's face that the
/// tool reads. For each, `verify --fast` runs on one machine, and the
/// recorded first stop of the hook on another that is the same.
///
/// Expected behavior:
/// - for each file, the hook's stop starts the same command lines that
///   choose crates as `verify --fast` does, and at least one;
/// - Clippy is among them, once, with `xtask` alone for the nine files and
///   for the document, and with the command line's face and then `xtask`
///   for the golden.
#[test]
fn the_stop_hook_and_verify_fast_are_handed_the_same_crates() {
    let chosen = |fake: &Fake| -> Vec<String> {
        let mut lines: Vec<String> = fake
            .lines("cargo ")
            .into_iter()
            .filter(|line| line.contains(" -p ") || line.contains("--workspace"))
            .collect();
        lines.sort();
        lines
    };
    let clippy = |fake: &Fake| -> Vec<String> {
        chosen(fake)
            .into_iter()
            .filter(|line| line.starts_with("cargo clippy "))
            .collect()
    };
    let tool = "cargo clippy -p xtask ";
    let both = "cargo clippy -p importa-cli -p xtask ";
    let golden = "crates/faces/cli/tests/it/goldens/json/tree.json";
    for (file, crates) in LEFT
        .into_iter()
        .chain(["GOVERNANCE.md"])
        .map(|file| (file, tool))
        .chain([(golden, both)])
    {
        let fast = reading(TREE, file);
        let stop = reading(TREE, file)
            .with_var("HOME", "/h")
            .with_input(&part(STOP, "first"));

        run("verify --fast", &fast);
        run("hook stop --host claude", &stop);

        assert_eq!(chosen(&stop), chosen(&fast), "{file}");
        assert!(!chosen(&fast).is_empty(), "{file}");
        let started = clippy(&stop);
        assert_eq!(started.len(), 1, "{file}");
        assert!(
            started.iter().all(|line| line.starts_with(crates)),
            "{file}: {started:?}"
        );
    }
}

/// A path that is followed to no file is a read of the folder where its
/// literals end, and the tests' stage says so in its note.
///
/// Scenario: the tree holds one file more of the tool. At its line 5 it
/// names the repository's top by `join`; at its line 10 the folder `docs`
/// and then a constant; at its line 16 the top and then a variable; and
/// at its line 20 the top, twice on the one line. A document at the top
/// changes; then a file under `docs`; then a file of the tool itself.
///
/// Expected behavior:
/// - each change runs every test of `xtask`;
/// - for the document, the note of `nextest` adds the place whose path
///   cannot be followed past the top, and then the two places that name
///   the top, each once, with what `xtask` therefore reads;
/// - for the file under `docs`, it adds those three and then the place
///   whose path cannot be followed past `docs`;
/// - for the file of the tool, it adds nothing: the tool holds it, and the
///   reads cost nothing.
#[test]
fn a_path_followed_to_no_file_reads_its_folder_and_the_tests_stage_says_so() {
    let past_the_top = "`tools/xtask/tests/verify/unfollowed.rs:16` names a path that cannot be followed past the repository's top, so `xtask` reads every file of the repository.";
    let top = "`tools/xtask/tests/verify/unfollowed.rs:5` names the repository's top, so `xtask` reads every file of the repository. `tools/xtask/tests/verify/unfollowed.rs:20` names the repository's top, so `xtask` reads every file of the repository.";
    let folder = "`tools/xtask/tests/verify/unfollowed.rs:10` names a path that cannot be followed past `docs`, so `xtask` reads every file under it.";
    let document = reading(UNFOLLOWED, "README.md");
    let page = reading(UNFOLLOWED, "docs/pages/one.md");
    let own = reading(UNFOLLOWED, "tools/xtask/src/lib.rs");

    let of_the_document = added(&run("verify --tests --base main", &document));
    let of_the_page = added(&run("verify --tests --base main", &page));
    let of_its_own = added(&run("verify --tests --base main", &own));

    assert_eq!(document.lines("nextest run"), [nextest("-p xtask")]);
    assert_eq!(page.lines("nextest run"), [nextest("-p xtask")]);
    assert_eq!(own.lines("nextest run"), [nextest("-p xtask")]);
    assert_eq!(of_its_own, None);
    assert_eq!(of_the_document, Some(format!("{past_the_top} {top}")));
    assert_eq!(of_the_page, Some(format!("{past_the_top} {top} {folder}")));
}

/// When ast-grep does not read the sources, a change affects every crate,
/// and the tests' stage says why.
///
/// Scenario: on the stand-in tree a document changes; ast-grep answers for
/// no file that it was given; then it fails as a whole, with exit 2.
///
/// Expected behavior:
/// - each run starts nextest once, on the whole workspace;
/// - the note of `nextest` ends by saying that which crate reads a changed
///   file is unknown, and that the change affects every crate.
#[test]
fn when_ast_grep_does_not_read_the_sources_a_change_affects_every_crate() {
    for answer in [exits(0, ""), exits(2, "")] {
        let fake = reading(TREE, "README.md").answering(READING, answer);

        let run = run("verify --tests --base main", &fake);

        assert_eq!(fake.lines("nextest run"), [WHOLE]);
        assert!(
            added(&run).is_some_and(|said| said.ends_with(
                " So which crate reads a changed file is unknown, and the change affects every crate."
            )),
            "{:?}",
            run.err
        );
    }
}

/// When a folder lies deeper than the sources are read, or a file of a
/// crate cannot be read, a change affects every crate, and the tests' stage
/// says which.
///
/// Scenario: the stand-in tree holds, in turn, a Rust file 65 folders below
/// the tool's own folder, and an entry of the tool that is named as a Rust
/// file and cannot be read as one. A document changes.
///
/// Expected behavior:
/// - neither run starts the reading, and each starts nextest once, on the
///   whole workspace;
/// - the note of `nextest` names the folder that lies too deep, or the
///   file that cannot be read with the system's reason, and says that the
///   change affects every crate.
#[test]
fn when_a_source_lies_too_deep_or_cannot_be_read_a_change_affects_every_crate() {
    let deep = format!("tools/xtask/{}", vec!["d"; 65].join("/"));
    let so = "So which crate reads a changed file is unknown, and the change affects every crate.";
    let too_deep = reading(TREE, "README.md").with_file(&format!("/r/{deep}/beyond.rs"), "");
    let unread = reading(TREE, "README.md").with_file("/r/tools/xtask/src/odd.rs/inner.txt", "");

    let of_the_deep = added(&run("verify --tests --base main", &too_deep));
    let of_the_unread = added(&run("verify --tests --base main", &unread));

    assert!(!too_deep.ran(READING) && !unread.ran(READING));
    assert_eq!(too_deep.lines("nextest run"), [WHOLE]);
    assert_eq!(unread.lines("nextest run"), [WHOLE]);
    assert_eq!(
        of_the_deep,
        Some(format!(
            "The folder `{deep}` lies deeper than the crates' sources are read. {so}"
        ))
    );
    assert_eq!(
        of_the_unread,
        Some(format!(
            "The file `tools/xtask/src/odd.rs` cannot be read: No such file or directory. {so}"
        ))
    );
}
