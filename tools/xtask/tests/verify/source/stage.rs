// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `source` on the fake machine: which files it hands to the
//! reader, in one run, and what it makes of the answer.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, heads, metadata, run, tool_lines};
use crate::syntax::{read_at, test_at};

/// Where the copy of a file is kept on the fake machine.
pub(super) fn copy(path: &str) -> String {
    format!("/r/target/xtask/source/{path}")
}

pub(super) const LIB: &str = "tools/xtask/src/lib.rs";
pub(super) const PY: &str = "python/tests/test_a.py";

/// A machine in a git repository whose change is `tracked`, which holds one
/// Rust file of the tool's crate, one test file of the Python member and a
/// file of the member that holds no tests by its name, with the hubs of a
/// tree that holds the member.
pub(super) fn machine(tracked: &str) -> Fake {
    Fake::clean()
        .holding(crate::python::HUBS)
        .in_git(tracked, "")
        .with_file(&format!("/r/{LIB}"), "fn a() {}\n")
        .with_file(&format!("/r/{PY}"), "def test_a():\n    pass\n")
        .with_file("/r/python/src/importa/version.py", "VERSION = 1\n")
}

/// The stage reads the Rust files of a crate that the change affects, and
/// a test with no oracle and no doc is two findings at its line.
///
/// Scenario: the change edits a Rust file of the tool's crate and nothing
/// of the Python member; ast-grep answers that the file holds one test,
/// with no oracle and no doc.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the copy of the Rust
///   file alone: the member's files are not read;
/// - the test is one finding of `TEST-005` and one of `TEST-017`, at its
///   line 11.
#[test]
fn the_stage_reads_the_rust_files_of_an_affected_crate_and_judges_each_test() {
    let answer = [
        read_at(&copy(LIB), "rust"),
        test_at(&copy(LIB), "rust-test", "t", 1),
    ]
    .join("\n");
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .answering("/r/target/xtask/source/sgconfig.yml", exits(0, &answer));

    let run = run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!("--json=stream -- {}", copy(LIB))));
    assert_eq!(
        heads(&run.out),
        [
            "[TEST-005] tools/xtask/src/lib.rs:11",
            "[TEST-017] tools/xtask/src/lib.rs:11"
        ]
    );
}

/// The stage reads the member's test files when the change touches the
/// member, with its other Python files, and judges tests in the test files
/// alone.
///
/// Scenario: the change edits a file of the Python member and no Rust
/// file; ast-grep answers that the member's test file holds one test, with
/// no oracle and no docstring, and that its other file holds a function of
/// a test's name, with neither, and a directive that silences a tool on its
/// first line.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the copies of the
///   member's two Python files: the Rust file is not read;
/// - the test of the test file is one finding of each lint of tests, at its
///   line 11, and the fix of its doc gives the skeleton of a docstring;
/// - the function of the other file is no finding of those lints: by its
///   name the file holds no tests;
/// - the directive in that file is one `LINTS-002` finding, at its line 1:
///   the two other lints judge every file read.
#[test]
fn the_stage_reads_the_member_s_test_files_when_the_change_touches_the_member() {
    let other = "python/src/importa/version.py";
    let silenced = format!(
        r#"{{"file":"{}","range":{{"byteOffset":{{"end":11,"start":0}},"start":{{"line":0}}}},"ruleId":"python-silenced"}}"#,
        copy(other)
    );
    let answer = [
        read_at(&copy(PY), "python"),
        test_at(&copy(PY), "python-def", "test_a", 1),
        read_at(&copy(other), "python"),
        test_at(&copy(other), "python-def", "test_b", 1),
        silenced,
    ]
    .join("\n");
    let fake = machine("M\0python/src/importa/version.py\0")
        .answering("/r/target/xtask/source/sgconfig.yml", exits(0, &answer));

    let run = run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!("--json=stream -- {} {}", copy(other), copy(PY))));
    let ours: Vec<String> = heads(&run.out)
        .into_iter()
        .filter(|head| head.starts_with("[TEST-0") || head.starts_with("[LINTS-002]"))
        .collect();
    assert_eq!(
        ours,
        [
            "[LINTS-002] python/src/importa/version.py:1",
            "[TEST-005] python/tests/test_a.py:11",
            "[TEST-017] python/tests/test_a.py:11"
        ]
    );
    assert!(run.out.iter().any(
        |line| line.starts_with("[TEST-005]") && line.contains("As the function's docstring:")
    ));
}

/// A file that ast-grep gives no answer for is the stage's failed tool, and
/// never a clean file.
///
/// Scenario: the change edits the Rust file, and ast-grep prints nothing
/// for the stage's copies.
///
/// Expected behavior:
/// - the run exits with a failed tool and no finding;
/// - one line names ast-grep, the file and its size.
#[test]
fn a_file_with_no_answer_is_the_stage_s_failed_tool() {
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .answering("/r/target/xtask/source/sgconfig.yml", exits(0, ""));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `ast-grep` failed: `ast-grep scan` gave no answer for `tools/xtask/src/lib.rs`, a file of 10 bytes, so its source cannot be read. — fix: Split the file if it is too large for ast-grep, which passes over one of more than some 200,000 lines; else run `ast-grep scan` over it alone to read what stops it."
        ]
    );
}

/// The stage does not run for a change that touches no crate and nothing of
/// the member, and says so.
///
/// Scenario: the change edits the root's `README.md` alone.
///
/// Expected behavior:
/// - ast-grep is not started for the stage;
/// - the stage's note says what the change does not touch.
#[test]
fn the_stage_does_not_run_for_a_change_that_touches_no_crate_and_nothing_of_the_member() {
    let fake = machine("M\0README.md\0");

    let run = run("verify --fast", &fake);

    assert!(!fake.ran("/r/target/xtask/source/sgconfig.yml"));
    assert!(run.err.contains(
        &"note: `source` did not run. The change touches no Rust crate, no file of the workspace's build and nothing under `python/`.".to_owned()
    ));
}

/// The stage reads a crate's Rust files in every folder of the crate but
/// cargo's own `target` at the crate's root.
///
/// Scenario: the change edits a Rust file of the tool's crate, which also
/// holds a file in a folder named `target` inside its source, a file in a
/// hidden folder, and a file under a `target` at the crate's root that
/// holds cargo's mark, the file `CACHEDIR.TAG`.
///
/// Expected behavior:
/// - no tool fails;
/// - the reader is given the file in the hidden folder, the changed file
///   and the file in the folder named `target` inside the source;
/// - the file under the crate's own `target` is not read.
#[test]
fn the_stage_reads_every_folder_of_a_crate_but_cargo_s_own_target_at_its_root() {
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .with_file("/r/tools/xtask/src/target/mod.rs", "fn a() {}\n")
        .with_file("/r/tools/xtask/src/.hidden/evade.rs", "fn a() {}\n")
        .with_file(
            "/r/tools/xtask/target/CACHEDIR.TAG",
            "Signature: 8a477f59\n",
        )
        .with_file("/r/tools/xtask/target/debug/built.rs", "fn a() {}\n");

    let run = run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    let copies: Vec<&str> = scans
        .first()
        .and_then(|line| line.split_once(" --json=stream -- "))
        .map_or_else(Vec::new, |(_, copies)| copies.split(' ').collect());
    assert_eq!(tool_lines(&run.err), [""; 0]);
    assert_eq!(
        copies,
        [
            copy("tools/xtask/src/.hidden/evade.rs"),
            copy(LIB),
            copy("tools/xtask/src/target/mod.rs"),
        ]
    );
}

/// The stage reads the member's test files however deep they lie, a folder
/// whose name holds a dot among them.
///
/// Scenario: the change edits a file of the Python member, whose tests
/// also hold a test file two folders down, the first named `v1.0`.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the member's other
///   Python file and both test files, the deep one among them.
#[test]
fn the_stage_reads_the_member_s_test_files_however_deep_they_lie() {
    let deep = "python/tests/v1.0/deep/test_dotdir.py";
    let fake = machine("M\0python/src/importa/version.py\0")
        .with_file(&format!("/r/{deep}"), "def test_a():\n    pass\n");

    run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!(
        "--json=stream -- {} {} {}",
        copy("python/src/importa/version.py"),
        copy(PY),
        copy(deep)
    )));
}

/// A stub of the member is read with its Python files, as Python.
///
/// Scenario: the change edits a file of the Python member, which also
/// holds a stub, `_native.pyi`; ast-grep answers that the stub holds a
/// function of a test's name and, on its first line, a directive that
/// silences a tool.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the stub's copy first;
/// - the directive is one `LINTS-002` finding at the stub's line 1, in the
///   words that the lint has for Python;
/// - the function is no finding of the lints of tests: a stub holds none.
#[test]
fn a_stub_of_the_member_is_read_with_its_python_files_as_python() {
    let stub = "python/src/importa/_native.pyi";
    let silenced = format!(
        r#"{{"file":"{}","range":{{"byteOffset":{{"end":11,"start":0}},"start":{{"line":0}}}},"ruleId":"python-silenced"}}"#,
        copy(stub)
    );
    let answer = [
        read_at(&copy(stub), "python"),
        test_at(&copy(stub), "python-def", "test_b", 1),
        silenced,
        read_at(&copy("python/src/importa/version.py"), "python"),
        read_at(&copy(PY), "python"),
    ]
    .join("\n");
    let fake = machine("M\0python/src/importa/version.py\0")
        .with_file(&format!("/r/{stub}"), "# noqa: F401\n")
        .answering("/r/target/xtask/source/sgconfig.yml", exits(0, &answer));

    let run = run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!(
        "--json=stream -- {} {} {}",
        copy(stub),
        copy("python/src/importa/version.py"),
        copy(PY)
    )));
    let ours: Vec<&String> = run
        .out
        .iter()
        .filter(|line| line.starts_with("[TEST-0") || line.starts_with("[LINTS-002]"))
        .collect();
    assert_eq!(
        ours,
        [&format!(
            "[LINTS-002] {stub}:1: The comment silences a tool of the member, and no comment on the line above it says why. — fix: Say why in a comment on the line directly above, or remove the directive and mend what it silenced."
        )]
    );
}

/// A file of a crate that cannot be read is the stage's failed tool, by its
/// name.
///
/// Scenario: the change edits a Rust file of the tool's crate, which also
/// holds, in a hidden folder that the stage alone reads, an entry named as
/// a Rust file that cannot be read as one.
///
/// Expected behavior:
/// - one line of a failed tool names the file and the system's reason, and
///   says to make it readable.
#[test]
fn a_file_of_a_crate_that_cannot_be_read_is_the_stage_s_failed_tool() {
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .with_file("/r/tools/xtask/src/.hidden/odd.rs/inner.txt", "no Rust\n");

    let run = run("verify --fast", &fake);

    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: The file `tools/xtask/src/.hidden/odd.rs` cannot be read: No such file or directory. — fix: Make `tools/xtask/src/.hidden/odd.rs` readable, and run `cargo xtask verify` again."
        ]
    );
}

/// A crate is read 64 folders deep, and no deeper.
///
/// Scenario: the change edits a Rust file of the tool's crate, which also
/// holds a file 64 folders below the crate's own folder and a file 65
/// folders below it.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the file 64 folders down
///   and the changed file;
/// - it is not given the file a folder further.
#[test]
fn a_crate_is_read_sixty_four_folders_deep_and_no_deeper() {
    let folders = |count: usize| vec!["d"; count].join("/");
    let (reached, beyond) = (
        format!("tools/xtask/{}/reached.rs", folders(64)),
        format!("tools/xtask/{}/beyond.rs", folders(65)),
    );
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .with_file(&format!("/r/{reached}"), "fn a() {}\n")
        .with_file(&format!("/r/{beyond}"), "fn a() {}\n");

    run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!(
        "--json=stream -- {} {}",
        copy(&reached),
        copy(LIB)
    )));
}

/// A file that the folders of two affected crates both hold is read once.
///
/// Scenario: the workspace holds a second crate whose folder lies inside
/// the tool's crate, and the change edits a Rust file of each, so that the
/// walk of the tool's crate meets the inner crate's file too.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the inner crate's file
///   and then the tool's file: no copy is given twice.
#[test]
fn a_file_that_the_folders_of_two_affected_crates_hold_is_read_once() {
    let inner = "tools/xtask/inner/src/lib.rs";
    let described = metadata("0.13.6").replacen(
        r#""packages":["#,
        r#""packages":[{"name":"importa-inner","manifest_path":"/r/tools/xtask/inner/Cargo.toml","dependencies":[],"targets":[{"name":"importa_inner","kind":["lib"]}]},"#,
        1,
    );
    let fake = machine(&format!("M\0{inner}\0M\0{LIB}\0"))
        .answering("cargo metadata", exits(0, &described))
        .with_file(&format!("/r/{inner}"), "fn a() {}\n");

    run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].ends_with(&format!("--json=stream -- {} {}", copy(inner), copy(LIB))));
}

/// The stage judges a crate's root by the reader's matches of the rule of a
/// root, as `STRUCT-005`.
///
/// Scenario: the change edits the tool's `lib.rs`; ast-grep answers that
/// the file holds, at line 11, an item that the rule of a root matches.
///
/// Expected behavior:
/// - the run prints one finding, `STRUCT-005` at that line of the file;
/// - it exits 1.
#[test]
fn an_item_of_a_root_that_the_reader_matches_is_one_finding_of_the_stage() {
    let answer = [
        read_at(&copy(LIB), "rust"),
        test_at(&copy(LIB), "rust-root", "a", 1),
    ]
    .join("\n");
    let fake = machine("M\0tools/xtask/src/lib.rs\0")
        .answering("/r/target/xtask/source/sgconfig.yml", exits(0, &answer));

    let run = run("verify --fast", &fake);

    assert_eq!(heads(&run.out), ["[STRUCT-005] tools/xtask/src/lib.rs:11"]);
    assert_eq!(run.exit, Exit::Findings);
}

/// The stage gives the reader the rule of a root naming each library's own
/// source of another name, as `cargo metadata` describes it.
///
/// Scenario: the tool's library is described with its source at
/// `src/root.rs`, and the change edits a Rust file of the tool's crate.
///
/// Expected behavior:
/// - ast-grep is started once for the stage, with the rule of a root whose
///   `files` names `tools/xtask/src/root.rs` after the two names of a root.
#[test]
fn the_stage_names_a_library_s_own_source_of_another_name_to_the_rule_of_a_root() {
    let described = metadata("0.13.6").replacen(
        r#"{"name":"xtask","kind":["lib"]}"#,
        r#"{"name":"xtask","kind":["lib"],"src_path":"/r/tools/xtask/src/root.rs"}"#,
        1,
    );
    let fake =
        machine("M\0tools/xtask/src/lib.rs\0").answering("cargo metadata", exits(0, &described));

    run("verify --fast", &fake);

    let scans = fake.lines("/r/target/xtask/source/sgconfig.yml");
    assert_eq!(scans.len(), 1);
    assert!(scans[0].contains("files: ['**/lib.rs', '**/mod.rs', '**/tools/xtask/src/root.rs']"));
}
