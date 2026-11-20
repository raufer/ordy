// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which crates the doc tests run on, for a change of the stand-in workspace
//! of `selection.rs`: the libraries of the crates it touches, and a crate
//! with no library is left out and named.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, run};
use crate::selection::{FACTS, GRAPH, PROGRAM, changed, note, stand_ins};

#[test]
fn a_change_to_a_crate_with_no_library_leaves_the_doc_tests_out_and_says_why() {
    let fake = changed(&[PROGRAM]);

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        note(&run.err, "doctest"),
        Some(
            "note: `doctest` did not run. The change touches only crates with no library for `cargo test --doc` to test: `importa-program`."
        )
    );
    assert!(!fake.ran("cargo test --doc"));
    assert!(
        fake.ran("cargo clippy -p importa-program")
            && fake.ran("cargo nextest run -p importa-program")
    );
}

#[test]
fn a_change_to_one_crate_of_each_kind_tests_the_library_alone_and_says_what_it_left_out() {
    let fake = changed(&[GRAPH, PROGRAM]);

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("cargo test --doc"),
        ["cargo test --doc -p importa-graph --message-format json"]
    );
    assert_eq!(
        note(&run.err, "doctest"),
        Some(
            "note: `doctest` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). It left out `importa-program`, with no library for `cargo test --doc` to test."
        )
    );
}

#[test]
fn a_crate_with_a_library_and_a_binary_is_tested() {
    let binary = r#"{"name":"importa-facts","kind":["bin"]}"#;
    let library_and_binary = stand_ins().replace(
        r#"{"name":"importa_facts","kind":["lib"]}"#,
        &format!(r#"{{"name":"importa_facts","kind":["lib"]}},{binary}"#),
    );
    assert!(library_and_binary.contains(binary));
    let fake = Fake::clean()
        .answering("cargo metadata", exits(0, &library_and_binary))
        .in_git(&format!("M\0{FACTS}\0"), "");

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("cargo test --doc"),
        ["cargo test --doc -p importa-facts --message-format json"]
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
