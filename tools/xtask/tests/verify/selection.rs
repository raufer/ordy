// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change of some crates runs, on a stand-in workspace as
//! `cargo metadata --no-deps` describes it: the doc tests leave out a crate
//! with no library. Cargo's output here is what it printed for the planted
//! manifest, cut to the lines `verify` reads.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, MANIFEST, exits, run};

/// The tree's tool and three stand-ins: the libraries `facts` and `graph`,
/// and the host `program`, a binary alone.
fn stand_ins() -> String {
    let pins = r#""metadata":{"pins":{"cargo-nextest":"0.9.152","uv":"0.13.6","reuse":"6.3.0"}}"#;
    format!(
        r#"{{"packages":[
        {{"name":"xtask","manifest_path":"{MANIFEST}","targets":[{{"kind":["lib"]}},{{"kind":["bin"]}},{{"kind":["test"]}}],{pins}}},
        {{"name":"facts","manifest_path":"/r/crates/contexts/engine/domain/facts/Cargo.toml","targets":[{{"kind":["lib"]}}]}},
        {{"name":"graph","manifest_path":"/r/crates/contexts/engine/domain/graph/Cargo.toml","targets":[{{"kind":["lib"]}}]}},
        {{"name":"program","manifest_path":"/r/crates/hosts/program/Cargo.toml","targets":[{{"kind":["bin"]}}]}}],
        "workspace_root":"/r","target_directory":"/r/target","version":1}}"#
    )
}

const FACTS: &str = "crates/contexts/engine/domain/facts/src/lib.rs";
const GRAPH: &str = "crates/contexts/engine/domain/graph/src/lib.rs";
const PROGRAM: &str = "crates/hosts/program/src/main.rs";

/// The stand-in workspace in git, with `paths` changed against `main`; cargo
/// refuses the doc tests of `program` alone, as it refuses a crate with no
/// library.
fn changed(paths: &[&str]) -> Fake {
    let tracked: String = paths
        .iter()
        .map(|path| ["M\0", path, "\0"].concat())
        .collect();
    let refused = Answer::Exits(
        101,
        String::new(),
        "error: no library targets found in package `program`\n".to_owned(),
    );
    Fake::clean()
        .answering("cargo metadata", exits(0, &stand_ins()))
        .answering("cargo test --doc -p program", refused)
        .in_git(&tracked, "")
}

fn note<'a>(err: &'a [String], stage: &str) -> Option<&'a str> {
    let head = format!("note: `{stage}` ");
    err.iter()
        .map(String::as_str)
        .find(|line| line.starts_with(&head))
}

#[test]
fn a_change_to_a_crate_with_no_library_leaves_the_doc_tests_out_and_says_why() {
    let fake = changed(&[PROGRAM]);

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        note(&run.err, "doctest"),
        Some(
            "note: `doctest` did not run. The change touches only crates with no library for `cargo test --doc` to test: `program`."
        )
    );
    assert!(!fake.ran("cargo test --doc"));
    assert!(fake.ran("cargo clippy -p program") && fake.ran("cargo nextest run -p program"));
}

#[test]
fn a_change_to_one_crate_of_each_kind_tests_the_library_alone_and_says_what_it_left_out() {
    let fake = changed(&[GRAPH, PROGRAM]);

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("cargo test --doc"),
        ["cargo test --doc -p graph --message-format json"]
    );
    assert_eq!(
        note(&run.err, "doctest"),
        Some(
            "note: `doctest` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It left out `program`, with no library for `cargo test --doc` to test."
        )
    );
}

#[test]
fn a_crate_with_a_library_and_a_binary_is_tested() {
    let library_and_binary = stand_ins().replace(
        r#"/r/crates/contexts/engine/domain/facts/Cargo.toml","targets":[{"kind":["lib"]}]"#,
        r#"/r/crates/contexts/engine/domain/facts/Cargo.toml","targets":[{"kind":["lib"]},{"kind":["bin"]}]"#,
    );
    let fake = Fake::clean()
        .answering("cargo metadata", exits(0, &library_and_binary))
        .in_git(&format!("M\0{FACTS}\0"), "");

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("cargo test --doc"),
        ["cargo test --doc -p facts --message-format json"]
    );
}

#[test]
fn a_change_to_every_crate_leaves_the_binaries_to_cargo() {
    let fake = changed(&["Cargo.lock"]);

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("cargo test --doc"),
        ["cargo test --doc --workspace --message-format json"]
    );
}

#[test]
fn the_graph_is_read_once_for_a_change_of_some_crates_and_not_for_any_other() {
    let some = changed(&[FACTS]);
    let none = changed(&["README.md"]);
    let every = changed(&["Cargo.lock"]);

    for (fake, reads) in [(&some, 2), (&none, 1), (&every, 1)] {
        assert_eq!(run("verify --fast", fake).exit, Exit::Clean);
        assert_eq!(fake.lines("cargo metadata").len(), reads);
    }
}

/// `--all` runs every stage over the whole workspace, and says that it was
/// asked to.
///
/// Scenario: `README.md` is the one changed path, and `verify --all --base
/// main` runs.
///
/// Expected behavior:
/// - the first note says that `--all` asked for every stage, and gives the
///   change against `main`: the commit it is measured from and its one path;
/// - each stage is started once, over the whole workspace;
/// - no stage has a note that it did not run.
#[test]
fn all_runs_every_stage_over_the_whole_workspace_and_says_that_it_was_asked_to() {
    let fake = changed(&["README.md"]);

    let run = run("verify --all --base main", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.err.first().map(String::as_str),
        Some(
            "note: `--all` asks for every stage over the whole workspace; the change against `main`, from `0123456789ab`, holds 1 path(s), which the stages that judge a change against its base read. Every stage runs."
        )
    );
    for (stage, started) in [
        ("cargo fmt", "cargo fmt --all --check -- --color never"),
        (
            "cargo clippy",
            "cargo clippy --workspace --all-targets --message-format json -- -D warnings",
        ),
        (
            "cargo doc",
            "cargo doc --workspace --no-deps --message-format json",
        ),
        (
            "reuse lint",
            "uvx --from reuse[charset-normalizer]==6.3.0 reuse lint --lines",
        ),
        (
            "nextest run",
            "cargo nextest run --workspace --profile verify --tool-config-file xtask:/r/tools/xtask/nextest.toml --tool-config-file xtask-store:/r/target/xtask/nextest-store.toml --user-config-file none --cargo-message-format json",
        ),
        (
            "cargo test --doc",
            "cargo test --doc --workspace --message-format json",
        ),
    ] {
        assert_eq!(fake.lines(stage), [started], "{stage}");
    }
    assert!(run.err.iter().all(|line| !line.contains("did not run")));
}

/// What clippy printed on standard error for three dependencies by path that
/// nothing uses, in one manifest of a stand-in workspace.
const UNUSED: &str = "error: unused dependency `alpha`
  --> crates/contexts/engine/domain/graph/Cargo.toml:15:1
   |
15 | alpha = { path = \"../../../../utils/alpha\" }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `cargo::unused_dependencies` is set to `deny` in `[lints]`
help: consider removing the dependency on `alpha`
error: unused dependency `beta`
  --> crates/contexts/engine/domain/graph/Cargo.toml:16:1
   |
16 | beta = { path = \"../../../../utils/beta\" }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: consider removing the dependency on `beta`
error: unused dependency `gamma`
  --> crates/contexts/engine/domain/graph/Cargo.toml:17:1
   |
17 | gamma = { path = \"../../../../utils/gamma\" }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: consider removing the dependency on `gamma`
error: could not finalize `graph` (manifest) due to 3 previous errors
";

#[test]
fn three_unused_dependencies_of_one_manifest_are_three_lines_under_one_id() {
    let fake = Fake::clean().answering(
        "cargo clippy",
        Answer::Exits(101, String::new(), UNUSED.to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    let manifest = "crates/contexts/engine/domain/graph/Cargo.toml";
    assert_eq!(
        run.out,
        [("alpha", 15), ("beta", 16), ("gamma", 17)].map(|(name, line)| format!(
            "[cargo::unused_dependencies] {manifest}:{line}: Unused dependency `{name}`. — fix: Consider removing the dependency on `{name}`."
        ))
    );
}
