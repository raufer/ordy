// SPDX-License-Identifier: MIT OR Apache-2.0
//! `STRUCT-005` over the samples of `cases/source/roots.txt`: two roots that
//! hold code, a root of tests that holds a test, a root that is navigation
//! alone, a file that declares its parts beside it, and a program's `main`.
//! What the real ast-grep printed for them, with the stage's rules, is read
//! here and held to what the lint says.

use xtask::context::Context;
use xtask::finding::Finding;
use xtask::stages::source::{root, rules};
use xtask::syntax::found::read;
use xtask::syntax::rust;

/// What every finding of the lint says happened.
const HOLDS: &str = "The root holds an item here that is neither doc text, a `mod` line nor a re-export: a `lib.rs` or a `mod.rs` holds those alone, so that a reader finds the way there and the work in the files it names.";

/// The findings of the lint for one sample of the case, as `(line, message)`.
fn found(name: &str) -> Vec<(u32, String)> {
    let case = include_str!("../cases/source/roots.txt");
    let (_, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    let matches = read(printed).remove(name).unwrap_or_default();
    root::findings(name, &matches)
        .into_iter()
        .map(|finding| (finding.line, finding.message))
        .collect()
}

/// The findings of the lint for one sample of the case of the libraries'
/// own sources, as `(line, message)`, and whether ast-grep answered for it.
/// The case was read as the stage reads: from the root, each copy under the
/// target directory and given by its whole path.
fn named(name: &str) -> (Vec<(u32, String)>, bool) {
    let case = include_str!("../cases/source/named.txt");
    let (_, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    let copy = format!("/r/target/xtask/source/{name}");
    let mut read = read(printed);
    let answered = read.contains_key(&copy);
    let matches = read.remove(&copy).unwrap_or_default();
    let found = root::findings(name, &matches)
        .into_iter()
        .map(|finding| (finding.line, finding.message))
        .collect();
    (found, answered)
}

/// The two libraries' own sources of another name that the case of the
/// libraries names, as the stage names them.
fn sources() -> Vec<String> {
    ["crates/formats/src/root.rs", "crates/odd[1]/src/a*b.rs"]
        .map(str::to_owned)
        .to_vec()
}

/// Returns whether ast-grep answered for the sample `name`: the rule
/// `rust-file` matched its root, so that a sample with no finding was read.
fn answered(name: &str) -> bool {
    let case = include_str!("../cases/source/roots.txt");
    let (_, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    read(printed).contains_key(name)
}

/// Each item of a folder's root that is no navigation is one finding, at its
/// line.
///
/// Scenario: ast-grep's matches over `root/planted/mod.rs`, which holds its
/// doc, two `mod` lines and a `pub use`, then a `use` that is no re-export,
/// a function, a struct, an `impl`, a `const`, a test module with a body,
/// and the call of a macro in braces that writes an item, `thread_local!`.
///
/// Expected behavior:
/// - seven findings, at lines 9, 11, 13, 15, 17, 20 and 25: the `use`, the
///   function, the struct, the `impl`, the `const`, the test module's `mod`
///   line and the macro's call, each with the lint's one message;
/// - the doc, the `mod` lines and the `pub use` are no finding.
#[test]
fn each_item_of_a_root_that_is_no_navigation_is_a_finding_at_its_line() {
    let lines: Vec<(u32, String)> = [9, 11, 13, 15, 17, 20, 25]
        .into_iter()
        .map(|line| (line, HOLDS.to_owned()))
        .collect();

    assert_eq!(found("root/planted/mod.rs"), lines);
}

/// Every other kind of item, an inner attribute that is no `doc` among them,
/// is a finding in a crate's `lib.rs`.
///
/// Scenario: ast-grep's matches over `root/crate/src/lib.rs`, which holds
/// an inner `expect` and an inner `cfg_attr` that gives `doc`, a `mod`
/// line, then a `pub(self) use`, an enum, a trait, a `static`, a type, a
/// union, a `macro_rules!`, a call of that macro, an `extern crate`, an
/// `extern` block and a `pub(crate)` function.
///
/// Expected behavior:
/// - thirteen findings, at lines 4, 5, 9, 10, 13, 14, 15, 16, 19, 22, 23,
///   24 and 25, one for each of those items, each with the lint's one
///   message;
/// - the `mod` line is no finding.
#[test]
fn every_other_kind_of_item_is_a_finding_in_a_crate_s_root() {
    let lines: Vec<(u32, String)> = [4, 5, 9, 10, 13, 14, 15, 16, 19, 22, 23, 24, 25]
        .into_iter()
        .map(|line| (line, HOLDS.to_owned()))
        .collect();

    assert_eq!(found("root/crate/src/lib.rs"), lines);
}

/// A root of a folder of tests is judged as any root: its helper and its
/// test are each a finding.
///
/// Scenario: ast-grep's matches over `root/tests/mod.rs`, which holds its
/// doc, a `mod` line, a helper and a test under `#[test]`.
///
/// Expected behavior:
/// - two findings, at line 7, the helper, and at line 12, the test's
///   function below its attribute, each with the lint's one message.
#[test]
fn a_root_of_tests_holds_no_test_and_no_helper() {
    assert_eq!(
        found("root/tests/mod.rs"),
        [(7, HOLDS.to_owned()), (12, HOLDS.to_owned())]
    );
}

/// Doc text, comments, `mod` lines and re-exports of every visibility are
/// no finding.
///
/// Scenario: ast-grep's matches over `root/honest/mod.rs`, which holds its
/// `//!` doc, an inner `doc` attribute and one in its raw spelling, a
/// comment of a block, `mod` lines with a doc and with an attribute, a
/// `pub(crate) mod`, `#[cfg(test)] mod tests;`, and a `use` under `pub`,
/// `pub(crate)`, `pub(super)` and `pub(in …)`, and a glob under `pub`.
///
/// Expected behavior:
/// - ast-grep answered for the sample;
/// - the lint finds nothing in it.
#[test]
fn doc_text_mod_lines_and_re_exports_are_no_finding() {
    assert!(answered("root/honest/mod.rs"));

    assert_eq!(found("root/honest/mod.rs"), []);
}

/// A file that is no `lib.rs` and no `mod.rs` holds code with no finding,
/// whether it declares its parts beside it or is a program's `main.rs`.
///
/// Scenario: ast-grep's matches over `root/planted.rs`, which declares a
/// part and holds a function and a struct, and over
/// `root/program/main.rs`, which declares a part and holds `main`.
///
/// Expected behavior:
/// - ast-grep answered for both samples;
/// - the lint finds nothing in either.
#[test]
fn a_file_that_is_no_lib_rs_or_mod_rs_holds_code_with_no_finding() {
    assert!(answered("root/planted.rs"));
    assert!(answered("root/program/main.rs"));

    assert_eq!(found("root/planted.rs"), []);
    assert_eq!(found("root/program/main.rs"), []);
}

/// A finding of the lint prints as one line, with what to do.
///
/// Scenario: the first finding of `root/planted/mod.rs`, the `use` that is
/// no re-export, as `verify` prints it.
///
/// Expected behavior:
/// - the line names the lint, the file and line 9, what happened and the
///   fix, whole.
#[test]
fn a_finding_of_a_root_prints_as_one_line_with_its_fix() {
    let case = include_str!("../cases/source/roots.txt");
    let (_, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    let matches = read(printed)
        .remove("root/planted/mod.rs")
        .unwrap_or_default();
    let first: Vec<String> = root::findings("root/planted/mod.rs", &matches)
        .iter()
        .take(1)
        .map(Finding::to_string)
        .collect();

    assert_eq!(
        first,
        [
            "[STRUCT-005] root/planted/mod.rs:9: The root holds an item here that is neither doc text, a `mod` line nor a re-export: a `lib.rs` or a `mod.rs` holds those alone, so that a reader finds the way there and the work in the files it names. — fix: Move the item into a file of the folder named for what it holds, declared by a `mod` line here, and re-export it with `pub use` or `pub(crate) use` where the crate takes it by this path; a test module goes to the folder's `tests.rs`, declared by `#[cfg(test)] mod tests;`."
        ]
    );
}

/// The samples were read with the rules that the stage sends, to the byte.
///
/// Scenario: the command line that the case records for ast-grep, and the
/// stage's own list of rules, joined as the reader joins them.
///
/// Expected behavior:
/// - the recorded command line holds the stage's rules whole, the rule of
///   a root among them: a rule that changes, joins or leaves the list
///   changes a recorded byte.
#[test]
fn the_roots_were_read_with_the_rules_that_the_stage_sends() {
    let case = include_str!("../cases/source/roots.txt");
    let rules = xtask::syntax::set(&xtask::stages::source::RULES).replace('\n', "\\n");

    assert!(case.contains(&format!(" --inline-rules {rules} --json=stream -- ")));
}

/// A library's own source that `[lib] path` names otherwise is a root, and
/// a file of the same name that no library names is none.
///
/// Scenario: ast-grep's matches over `cases/source/named.txt`, read with the
/// rule of a root naming `crates/formats/src/root.rs` beside its two names:
/// that file holds a doc, a `mod` line, a `pub use` and a planted `pub
/// const`; `crates/other/src/root.rs` holds a `pub const` too.
///
/// Expected behavior:
/// - ast-grep answered for both files;
/// - the planted constant is one finding, at line 10, with the lint's one
///   message;
/// - the file that no library names is no finding.
#[test]
fn a_library_s_own_source_of_another_name_is_a_root() {
    let (library, read) = named("crates/formats/src/root.rs");
    let (other, other_read) = named("crates/other/src/root.rs");
    assert!(read);
    assert!(other_read);

    assert_eq!(library, [(10, HOLDS.to_owned())]);
    assert_eq!(other, []);
}

/// A library's own source is matched by its path as it is spelt, never as a
/// glob would read it.
///
/// Scenario: ast-grep's matches over the same case: `crates/odd[1]/src/a*b.rs`,
/// a library's own source whose path holds a class and a star, and
/// `crates/odd1/src/axb.rs`, which that path would match as a glob; each
/// holds a `pub const`.
///
/// Expected behavior:
/// - ast-grep answered for both files;
/// - the library's constant is one finding, at line 5;
/// - the other file is no finding.
#[test]
fn a_library_s_own_source_is_matched_as_its_path_is_spelt() {
    let (library, read) = named("crates/odd[1]/src/a*b.rs");
    let (other, other_read) = named("crates/odd1/src/axb.rs");
    assert!(read);
    assert!(other_read);

    assert_eq!(library, [(5, HOLDS.to_owned())]);
    assert_eq!(other, []);
}

/// The libraries' own sources were read with the rules that the stage sends
/// for those sources, to the byte.
///
/// Scenario: the command line that the case of the libraries records for
/// ast-grep, and the stage's rules for the two sources it names.
///
/// Expected behavior:
/// - the recorded command line holds those rules whole, the rule of a root
///   naming both sources, each spelt as a glob reads it as it is.
#[test]
fn the_libraries_were_read_with_the_rules_that_the_stage_sends_for_them() {
    let case = include_str!("../cases/source/named.txt");
    let rules = rules(&sources()).replace('\n', "\\n");

    assert!(case.contains(&format!(" --inline-rules {rules} --json=stream -- ")));
}

/// The rule of a root names a library's own source alone, and is the rule's
/// one text where every library's source is a `lib.rs`.
///
/// Scenario: the rule of a root is asked for no source, then for the two
/// sources of the case of the libraries.
///
/// Expected behavior:
/// - with no source it is the rule's text whole;
/// - with the two, its `files` names the two names of a root and then the
///   two paths, the class and the star of the second each in a class of
///   its own;
/// - a path that holds `?`, braces and a quote has each of the three in a
///   class of its own, and the quote written twice, as the text of a
///   single quote spells it.
#[test]
fn the_rule_of_a_root_names_a_library_s_own_source_beside_the_two_names() {
    assert_eq!(rust::root(&[]), rust::ROOT);
    assert!(rust::root(&sources()).contains(
        "files: ['**/lib.rs', '**/mod.rs', '**/crates/formats/src/root.rs', '**/crates/odd[[]1[]]/src/a[*]b.rs']\n"
    ));
    assert!(
        rust::root(&["crates/it's/src/{a}?.rs".to_owned()])
            .contains("files: ['**/lib.rs', '**/mod.rs', '**/crates/it''s/src/[{]a[}][?].rs']\n")
    );
}

/// Each library's own source of another name is a root to name, once, and
/// no other target's source is.
///
/// Scenario: a workspace as `cargo metadata` describes it, its crates in no
/// order, with a library of each kind that cargo names, each at a source of
/// its own name: a `lib` and an `rlib` of one crate at the same
/// `src/root.rs`, beside a program and a test binary; a `cdylib`, a
/// `proc-macro`, a `dylib`, a `staticlib` and an `rlib`, each in a crate of
/// its own; a `lib` at `src/lib.rs` and one at `src/inner/mod.rs`; and the
/// tool, whose library is its `src/lib.rs`.
///
/// Expected behavior:
/// - the sources named are the six libraries' of another name, sorted,
///   each once: no `lib.rs` or `mod.rs`, no program and no test.
#[test]
fn each_library_s_own_source_of_another_name_is_named_once() {
    let target = |name: &str, kind: &str, source: &str| {
        format!(r#"{{"name":"{name}","kind":["{kind}"],"src_path":"/r/crates/{source}"}}"#)
    };
    let crates = [
        ("f", vec![target("f", "rlib", "f/src/kept.rs")]),
        (
            "a",
            vec![
                target("a", "lib", "a/src/root.rs"),
                target("a", "rlib", "a/src/root.rs"),
                target("a", "bin", "a/src/program.rs"),
                target("it", "test", "a/tests/it/main.rs"),
            ],
        ),
        ("b", vec![target("b", "cdylib", "b/src/module.rs")]),
        ("c", vec![target("c", "proc-macro", "c/src/derive.rs")]),
        ("d", vec![target("d", "dylib", "d/src/shared.rs")]),
        ("e", vec![target("e", "staticlib", "e/src/archive.rs")]),
        ("g", vec![target("g", "lib", "g/src/lib.rs")]),
        ("h", vec![target("h", "lib", "h/src/inner/mod.rs")]),
    ];
    let mut packages: Vec<String> = crates
        .iter()
        .map(|(name, targets)| {
            format!(
                r#"{{"name":"{name}","manifest_path":"/r/crates/{name}/Cargo.toml","targets":[{}]}}"#,
                targets.join(",")
            )
        })
        .collect();
    packages.push(r#"{"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml","targets":[{"name":"xtask","kind":["lib"],"src_path":"/r/tools/xtask/src/lib.rs"}]}"#.to_owned());
    let metadata = format!(
        r#"{{"packages":[{}],"workspace_root":"/r","target_directory":"/r/target","version":1}}"#,
        packages.join(",")
    );
    let context = Context::from_metadata(&metadata, "cargo").expect("the metadata is whole");

    assert_eq!(
        root::sources(&context),
        [
            "crates/a/src/root.rs",
            "crates/b/src/module.rs",
            "crates/c/src/derive.rs",
            "crates/d/src/shared.rs",
            "crates/e/src/archive.rs",
            "crates/f/src/kept.rs"
        ]
    );
}
