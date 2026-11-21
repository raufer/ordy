// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files a change still declares, on the fake machine: a file that
//! the change adds counts as a root by its place, under a file that stands,
//! or in the place of a deleted file; a file left without a line, and a line
//! put under a skip, keep nothing.

use super::NONE;
use super::copies::{path_at, skip_on};
use super::declared::{GONE, LINE, repository, told};
use super::reader::{base, declared_at, head};
use crate::fake::{exits, heads, run, tool_lines};
use crate::syntax::{read_at, test_at};

/// A file in a deleted file's place keeps what it declares only while the
/// line of that file stands.
///
/// Scenario: the change deletes `o/tests/mod.rs`, which declares
/// `mod line;`, and adds `o/tests.rs`, which declares the same; `o/mod.rs`,
/// which the change edits, declares `mod tests;` on both sides. Then the
/// same, where the change's `o/mod.rs` no longer declares `mod tests;`.
///
/// Expected behavior:
/// - first, no finding: a file of the change still declares `line.rs`;
/// - then, the test of `line.rs` is a finding: the deleted file is left
///   without a line, so the file in its place keeps nothing.
#[test]
fn a_file_in_a_deleted_file_s_place_keeps_what_it_declares_while_its_line_stands() {
    let (parent, added) = ("tools/xtask/src/o/mod.rs", "tools/xtask/src/o/tests.rs");
    let tracked = format!("M\0{parent}\0A\0{added}\0D\0{GONE}\0");
    let rest = [
        read_at(&head(parent), "rust"),
        read_at(&base(parent), "rust"),
        declared_at(&base(parent), "tests"),
        read_at(&base(GONE), "rust"),
        declared_at(&base(GONE), "line"),
        read_at(&head(added), "rust"),
        declared_at(&head(added), "line"),
        read_at(&base(LINE), "rust"),
        test_at(&base(LINE), "rust-test", "reads", 1),
    ];
    let mut kept = rest.to_vec();
    kept.push(declared_at(&head(parent), "tests"));
    let machine =
        |scan: &[String]| repository(&tracked, &[parent, GONE], &[parent, added], &[LINE], scan);

    let stands = run("verify --fast", &machine(&kept));
    let dropped = run("verify --fast", &machine(&rest));

    assert_eq!(tool_lines(&stands.err), NONE);
    assert_eq!(stands.out, NONE);
    assert_eq!(heads(&dropped.out), [format!("[TEST-016] {LINE}:11")]);
}

/// A file that the change adds under a file that stands keeps what it
/// declares.
///
/// Scenario: the change deletes `a.rs`, which declares `mod t;`, and adds
/// `b.rs`, which declares the same file, `a/t.rs`, under a `#[path]`; in
/// `lib.rs` it writes `mod b;` where `mod a;` stood. `a/t.rs`, which the
/// change does not touch, holds one test.
///
/// Expected behavior:
/// - no finding: `lib.rs` declares `b.rs`, which still declares `a/t.rs`.
#[test]
fn a_file_added_under_a_file_that_stands_keeps_what_it_declares() {
    let (lib, a, b) = (
        "tools/xtask/src/lib.rs",
        "tools/xtask/src/a.rs",
        "tools/xtask/src/b.rs",
    );
    let t = "tools/xtask/src/a/t.rs";
    let scan = [
        read_at(&head(lib), "rust"),
        declared_at(&head(lib), "b"),
        read_at(&base(lib), "rust"),
        declared_at(&base(lib), "a"),
        read_at(&base(a), "rust"),
        declared_at(&base(a), "t"),
        read_at(&head(b), "rust"),
        declared_at(&head(b), "t"),
        path_at(&head(b), 0, 8),
        read_at(&base(t), "rust"),
        test_at(&base(t), "rust-test", "far", 2),
    ];
    let fake = repository(
        &format!("D\0{a}\0A\0{b}\0M\0{lib}\0"),
        &[a, lib],
        &[lib],
        &[t],
        &scan,
    )
    .with_file(&format!("/r/{b}"), "\"a/t.rs\"\n");

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(run.out, NONE);
}

/// A root of tests renamed out of its place takes the files it declares
/// with it, and a root added in its place keeps them.
///
/// Scenario: the change deletes `tests/it/main.rs`, which declares
/// `mod census;`, and adds `tests/it/renamed.rs`, which declares the same
/// and is no target by its place; `tests/it/census.rs` holds one test. Then
/// a change that deletes `tests/all.rs`, which declares `mod shared;`, and
/// adds `tests/each.rs`, a target by its place, which declares the same.
///
/// Expected behavior:
/// - first, the test of `census.rs` is one finding, which names the deleted
///   root;
/// - then, no finding: the added root still declares `shared.rs`.
#[test]
fn a_root_renamed_out_of_its_place_takes_the_files_it_declares_with_it() {
    let folder = "tools/xtask/tests";
    let (main, renamed) = (
        format!("{folder}/it/main.rs"),
        format!("{folder}/it/renamed.rs"),
    );
    let census = format!("{folder}/it/census.rs");
    let out_of_place = [
        read_at(&base(&main), "rust"),
        declared_at(&base(&main), "census"),
        read_at(&head(&renamed), "rust"),
        declared_at(&head(&renamed), "census"),
        read_at(&base(&census), "rust"),
        test_at(&base(&census), "rust-test", "counts", 1),
    ];
    let (all, each) = (format!("{folder}/all.rs"), format!("{folder}/each.rs"));
    let shared = format!("{folder}/shared.rs");
    let in_place = [
        read_at(&base(&all), "rust"),
        declared_at(&base(&all), "shared"),
        read_at(&head(&each), "rust"),
        declared_at(&head(&each), "shared"),
        read_at(&base(&shared), "rust"),
        test_at(&base(&shared), "rust-test", "holds", 1),
    ];

    let first = run(
        "verify --fast",
        &repository(
            &format!("D\0{main}\0A\0{renamed}\0"),
            &[&main],
            &[&renamed],
            &[&census],
            &out_of_place,
        ),
    );
    let second = run(
        "verify --fast",
        &repository(
            &format!("D\0{all}\0A\0{each}\0"),
            &[&all],
            &[&each],
            &[&shared],
            &in_place,
        ),
    );

    assert_eq!(
        first.out,
        [told(
            &census,
            1,
            "counts",
            "deletes `tools/xtask/tests/it/main.rs`, which declares `mod census;`"
        )]
    );
    assert_eq!(tool_lines(&second.err), NONE);
    assert_eq!(second.out, NONE);
}

/// A file that is itself left without a line keeps nothing, though the
/// change edits it.
///
/// Scenario: the change removes `mod a;` from `lib.rs`, and edits `a.rs`,
/// which declares `mod t;` on both sides and holds one test on both;
/// `a/t.rs`, which the change does not touch, holds one test.
///
/// Expected behavior:
/// - the test of `a.rs` and the test of `a/t.rs` are one finding each.
#[test]
fn a_file_left_without_a_line_keeps_nothing_though_the_change_edits_it() {
    let (lib, a, t) = (
        "tools/xtask/src/lib.rs",
        "tools/xtask/src/a.rs",
        "tools/xtask/src/a/t.rs",
    );
    let scan = [
        read_at(&head(lib), "rust"),
        read_at(&base(lib), "rust"),
        declared_at(&base(lib), "a"),
        read_at(&head(a), "rust"),
        declared_at(&head(a), "t"),
        test_at(&head(a), "rust-test", "near", 1),
        read_at(&base(a), "rust"),
        declared_at(&base(a), "t"),
        test_at(&base(a), "rust-test", "near", 1),
        read_at(&base(t), "rust"),
        test_at(&base(t), "rust-test", "far", 2),
    ];
    let fake = repository(
        &format!("M\0{a}\0M\0{lib}\0"),
        &[a, lib],
        &[a, lib],
        &[t],
        &scan,
    )
    .answering(
        "-- tools/xtask/src/a.rs tools/xtask/src/a/mod.rs",
        exits(0, a),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [format!("[TEST-016] {a}:11"), format!("[TEST-016] {t}:21"),]
    );
}

/// A file declared from a file that is no root is looked for in the folder
/// of that file's name, then beside it, at the base and in the change.
///
/// Scenario: `lib.rs` declares `mod old;` and, under a `#[path]`,
/// `mod a;` at `x/a.rs`; the change removes `mod old;`. `old.rs`, which the
/// change does not touch, declares `x/t.rs` under a `#[path]`, and `x/a.rs`,
/// which the change edits, declares `mod t;` on both sides: no `x/a/t.rs`
/// stands, so its file is `x/t.rs`, which holds one test.
///
/// Expected behavior:
/// - no finding: `x/a.rs` still declares `x/t.rs`, beside itself.
#[test]
fn a_file_declared_from_a_file_that_is_no_root_is_looked_for_in_its_folder_then_beside() {
    let (lib, a) = ("tools/xtask/src/lib.rs", "tools/xtask/src/x/a.rs");
    let (old, t) = ("tools/xtask/src/old.rs", "tools/xtask/src/x/t.rs");
    let scan = [
        read_at(&head(lib), "rust"),
        read_at(&base(lib), "rust"),
        declared_at(&base(lib), "old"),
        read_at(&head(a), "rust"),
        declared_at(&head(a), "t"),
        read_at(&base(a), "rust"),
        declared_at(&base(a), "t"),
        read_at(&base(old), "rust"),
        declared_at(&base(old), "t"),
        path_at(&base(old), 0, 6),
        read_at(&base(t), "rust"),
        test_at(&base(t), "rust-test", "far", 2),
    ];
    let fake = repository(
        &format!("M\0{lib}\0M\0{a}\0"),
        &[lib, a],
        &[lib, a],
        &[old],
        &scan,
    )
    .answering(
        "git show 0123456789ab:./tools/xtask/src/old.rs",
        exits(0, "x/t.rs\n"),
    )
    .answering("-- tools/xtask/src/x/t.rs", exits(0, t))
    .with_file(&format!("/r/{t}"), "fn main() {}\n");

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(run.out, NONE);
}

/// A `mod` line moved to another file of the change, which names the same
/// file, keeps that file.
///
/// Scenario: the change removes `mod tests;` from `lib.rs` and writes it in
/// `main.rs` beside it; both name `tests.rs`, which holds one test and which
/// the change does not touch.
///
/// Expected behavior:
/// - no finding: a file of the change still declares `tests.rs`.
#[test]
fn a_mod_line_moved_to_another_file_of_the_change_keeps_its_file() {
    let (lib, main) = ("tools/xtask/src/lib.rs", "tools/xtask/src/main.rs");
    let tests = "tools/xtask/src/tests.rs";
    let scan = [
        read_at(&head(lib), "rust"),
        read_at(&base(lib), "rust"),
        declared_at(&base(lib), "tests"),
        read_at(&head(main), "rust"),
        declared_at(&head(main), "tests"),
        read_at(&base(main), "rust"),
        read_at(&base(tests), "rust"),
        test_at(&base(tests), "rust-test", "one", 1),
    ];
    let fake = repository(
        &format!("M\0{lib}\0M\0{main}\0"),
        &[lib, main],
        &[lib, main],
        &[tests],
        &scan,
    );

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(run.out, NONE);
}

/// A `mod.rs` renamed to the file of its folder's name keeps what it
/// declares, held to the lines of the file it replaces.
///
/// Scenario: the change deletes `o/tests/mod.rs` and adds `o/tests.rs`;
/// each declares `mod line;` under `#[cfg(unix)]`, and the change touches
/// neither the file that declares `tests` nor `o/tests/line.rs`, which holds
/// one test.
///
/// Expected behavior:
/// - no finding: the added file takes the place of the deleted one, and its
///   line stands under the skip that the base holds already.
#[test]
fn a_mod_rs_renamed_to_the_file_of_its_folder_s_name_keeps_what_it_declares() {
    let added = "tools/xtask/src/o/tests.rs";
    let text = "#[cfg(unix)]\nmod line;\n";
    let scan = [
        read_at(&base(GONE), "rust"),
        declared_at(&base(GONE), "line"),
        skip_on(&base(GONE), 0, 12, (20, 30)),
        read_at(&head(added), "rust"),
        declared_at(&head(added), "line"),
        skip_on(&head(added), 0, 12, (20, 30)),
        read_at(&base(LINE), "rust"),
        test_at(&base(LINE), "rust-test", "reads", 1),
    ];
    let fake = repository(
        &format!("A\0{added}\0D\0{GONE}\0"),
        &[GONE],
        &[],
        &[LINE],
        &scan,
    )
    .answering("git show", exits(0, text))
    .with_file(&format!("/r/{added}"), text);

    let run = run("verify --fast", &fake);

    assert_eq!(tool_lines(&run.err), NONE);
    assert_eq!(run.out, NONE);
}

/// A line that the change puts under a skip keeps nothing, though it
/// stands.
///
/// Scenario: the change writes `#[cfg(any())]` above the `mod t;` of
/// `lib.rs`; `t.rs`, which the change does not touch, holds one test.
///
/// Expected behavior:
/// - the test of `t.rs` is one finding, which names the skip.
#[test]
fn a_line_that_the_change_puts_under_a_skip_keeps_nothing() {
    let (lib, t) = ("tools/xtask/src/lib.rs", "tools/xtask/src/t.rs");
    let scan = [
        read_at(&head(lib), "rust"),
        declared_at(&head(lib), "t"),
        skip_on(&head(lib), 0, 13, (20, 30)),
        read_at(&base(lib), "rust"),
        declared_at(&base(lib), "t"),
        read_at(&base(t), "rust"),
        test_at(&base(t), "rust-test", "far", 2),
    ];
    let fake = repository(&format!("M\0{lib}\0"), &[lib], &[], &[t], &scan)
        .with_file(&format!("/r/{lib}"), "#[cfg(any())]\nmod t;\n");

    let run = run("verify --fast", &fake);

    assert_eq!(
        run.out,
        [told(
            t,
            2,
            "far",
            "puts `mod t;` under `#[cfg(any())]` in `tools/xtask/src/lib.rs`"
        )]
    );
}
