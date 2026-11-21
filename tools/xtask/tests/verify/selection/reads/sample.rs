// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each form of a call names, over the sample `reads.rs` of
//! `cases/selection/reads-sample.txt`: what the real ast-grep printed for
//! it, with the rules that the reading sends, is read here and held to what
//! the judgment says.

use xtask::affected::follow::{MOVES, Named, Reach, Unfollowed, named};
use xtask::affected::reads::DOCS;
use xtask::stages::source::doctest::spells_a_read;
use xtask::syntax::found::read;

/// Each recorded case was recorded with the rules that the reading sends.
///
/// Scenario: the five cases of the reads are read: the sample, the
/// stand-in tree, and that tree with a file whose paths lead to folders,
/// with one whose reads no form follows, and with one that reads through
/// a folder that may be a link. Each holds the command line that ast-grep
/// was started with.
///
/// Expected behavior:
/// - each command line gives ast-grep exactly the four rules that the
///   reading sends for a file whose docs it reads, in their order, joined as the tool joins them: so a
///   rule whose text changes fails here until its cases are recorded again.
#[test]
fn each_recorded_case_was_recorded_with_the_rules_that_the_reading_sends() {
    let sent = format!(
        " --inline-rules {} --json=stream -- ",
        xtask::syntax::set(&DOCS).replace('\n', "\\n")
    );
    for (name, case) in [
        (
            "the sample",
            include_str!("../../cases/selection/reads-sample.txt"),
        ),
        (
            "the tree",
            include_str!("../../cases/selection/reads-tree.txt"),
        ),
        (
            "the tree with paths that lead to folders",
            include_str!("../../cases/selection/reads-unfollowed.txt"),
        ),
        (
            "the tree with reads that no form follows",
            include_str!("../../cases/selection/reads-bound.txt"),
        ),
        (
            "the tree with a read through a folder",
            include_str!("../../cases/selection/reads-linked.txt"),
        ),
    ] {
        let started = case
            .lines()
            .find(|line| line.starts_with("=== $ ast-grep scan "))
            .unwrap_or_default();

        assert!(started.contains(&sent), "{name}");
    }
}

/// What the sample names, read as the file `file` of the crate in the
/// folder `own`, as `(line, where it leads)`, in the order of the lines.
fn names(file: &str, own: &str) -> Vec<(u32, Reach)> {
    let case = include_str!("../../cases/selection/reads-sample.txt");
    let (sample, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let (_, source) = sample.split_once("=== reads.rs\n").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    let matches = read(printed).remove("reads.rs").unwrap_or_default();
    let mut found: Vec<Named> = named(file, own, &matches, source);
    found.sort();
    found
        .into_iter()
        .map(|named| (named.line, named.reach))
        .collect()
}

fn to(path: &str) -> Reach {
    Reach::To(path.to_owned())
}

/// What the sample names at the lines `first` to `last`, without the lines
/// of `but`.
fn over(found: &[(u32, Reach)], first: u32, last: u32, but: &[u32]) -> Vec<(u32, Reach)> {
    found
        .iter()
        .filter(|(line, _)| (first..=last).contains(line) && !but.contains(line))
        .cloned()
        .collect()
}

/// Followed nowhere: the crate's folder where no followed form consumes it.
const FOLDER: Reach = Reach::Unfollowed(Unfollowed::Folder);
/// Followed nowhere: an including macro given what is no literal.
const INCLUDED: Reach = Reach::Unfollowed(Unfollowed::Included);
/// Followed nowhere: a doc test that reads.
const DOC: Reach = Reach::Unfollowed(Unfollowed::DocTest);

/// A file that is brought in is named from the folder of the file that
/// holds the call, by whatever path and at whatever place the macro is
/// written, and one that is given anything but a literal is followed
/// nowhere.
///
/// Scenario: ast-grep's matches over the including macros of the sample,
/// read as `crates/a/src/deep/reads.rs` of the crate in `crates/a`. Lines
/// 4 to 15 without 10: `include_str!` of a file beside it and of one three
/// folders up; `include_bytes!` by a path, given a raw literal; a raw
/// `include_str!` given a raw literal with a comma after it; `include!`;
/// `include_str!` given `concat!` of the crate's folder and a literal; one
/// that climbs above the top and one given an absolute path; one given
/// `concat!` of another variable, one given a literal with an escape, and
/// one given another macro. Line 32: `include_bytes!` among the arguments
/// of `vec!`. Lines 37 to 45: `include_str!` as the value of a `doc`
/// attribute, under a `cfg_attr`, and in the body of a `macro_rules!`.
/// Lines 49 to 51: one given two literals, one given another macro that
/// holds the crate's folder, and one given `concat!` of a macro that is
/// not `env!`. Lines 56 to 59: `include_str!` with white space around its
/// parts, in square brackets, in braces, and with a comment before its
/// literal. Line 66: one given `concat!` by a path, of the crate's folder
/// under the raw name of `env!` and a literal. Lines 75 and 90: one with a
/// comment between its `!` and its bracket, where it stands as a call and
/// among the arguments of `vec!`. Line 124: one among the arguments of
/// `vec!` with a comment between its name and its `!`.
///
/// Expected behavior:
/// - the two plain ones lead to the file beside and to `crates/map.toml`;
/// - the raw spellings lead to `LICENSE` and `NOTICE`, and `include!` to
///   `tools/built.rs`;
/// - the one given `concat!` leads from the crate's folder, to
///   `GOVERNANCE.md`, and is named once: the `env!` that an including
///   macro holds names nothing by itself;
/// - the two that leave the repository lead out;
/// - the three that are given no literal are followed nowhere;
/// - the four among another macro's tokens, in an attribute or in a macro's
///   body lead where their literal says;
/// - the one given two literals, the one given another macro and the one
///   given `concat!` of no `env!` are followed nowhere;
/// - the ones with white space, in square brackets and in braces lead to
///   the file beside, and the one with a comment among what it is given
///   is followed nowhere;
/// - the one given `concat!` by a path leads to `by-a-path.md`, once;
/// - a comment between the `!` and the bracket, or between the name and
///   the `!`, changes nothing: all three lead to the file beside.
#[test]
fn a_file_that_is_brought_in_is_named_from_the_folder_of_the_file_that_holds_the_call() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");

    assert_eq!(
        over(&found, 4, 15, &[10]),
        [
            (4, to("crates/a/src/deep/beside.txt")),
            (5, to("crates/map.toml")),
            (6, to("LICENSE")),
            (7, to("NOTICE")),
            (8, to("tools/built.rs")),
            (9, to("GOVERNANCE.md")),
            (11, Reach::Out),
            (12, Reach::Out),
            (13, INCLUDED),
            (14, INCLUDED),
            (15, INCLUDED),
        ]
    );
    assert_eq!(
        over(&found, 32, 32, &[]),
        [(32, to("crates/a/src/deep/in/a/macro.bin"))]
    );
    assert_eq!(
        over(&found, 37, 45, &[]),
        [
            (37, to("crates/a/README.md")),
            (40, to("docs/guide.md")),
            (45, to("docs/from-a-macro.md")),
        ]
    );
    assert_eq!(
        over(&found, 49, 51, &[]),
        [(49, INCLUDED), (50, INCLUDED), (51, INCLUDED)]
    );
    assert_eq!(
        over(&found, 56, 59, &[]),
        [
            (56, to("crates/a/src/deep/spaced.txt")),
            (57, to("crates/a/src/deep/square.txt")),
            (58, to("crates/a/src/deep/curly.txt")),
            (59, INCLUDED),
        ]
    );
    assert_eq!(over(&found, 66, 66, &[]), [(66, to("by-a-path.md"))]);
    assert_eq!(
        over(&found, 75, 75, &[]),
        [(75, to("crates/a/src/deep/commented-call.txt"))]
    );
    assert_eq!(
        over(&found, 90, 90, &[]),
        [(90, to("crates/a/src/deep/among.txt"))]
    );
    assert_eq!(
        over(&found, 124, 124, &[]),
        [(124, to("crates/a/src/deep/early-among.txt"))]
    );
}

/// A path from the crate's folder is followed through a chain of `join`
/// while its steps are literals, and through `concat!` with literals; the
/// folder in any other place is followed nowhere.
///
/// Scenario: ast-grep's matches over line 10, lines 18 to 34 without 32,
/// 52 to 55, 62, 63, 69 and 70 of the sample, read as the same file: the
/// crate's folder in `concat!` with two literals; alone, given to
/// `Path::new`; given to `PathBuf::from` with two `join`s of a literal; by
/// a path of `std`, with `join("../..")`; with a `join` of a literal and
/// then one of a constant, over three lines; by a path of `core` with a
/// message, behind `&`, with a `join` of a raw literal; with `parent`
/// before its `join`; with another method between two `join`s; given to a
/// function that is neither `Path::new` nor `PathBuf::from`; `env!` of
/// another variable; `env!` whose variable is built by `concat!`;
/// `option_env!` of the folder, alone; the folder among the arguments of
/// `assert!`; a `join` of an absolute path; a `join` of texts; the folder
/// in `concat!` before a literal and another macro, alone in `concat!`,
/// before a literal that stays in the crate, and before one that opens
/// with no `/`; the folder given to `env!` itself; the folder given to a
/// function whose name only ends like `Path::new`; a `join` that climbs
/// above the top and then a `join` of a variable; and `option_env!` of the
/// folder, unwrapped, with a `join`.
///
/// Expected behavior:
/// - `concat!` with literals leads to `.claude/hooks/hook.sh`;
/// - the folder alone and `option_env!` alone are followed nowhere: no
///   `join` is given a literal where they stand;
/// - the `join`s of literals lead to `crates/a/tests/it/goldens`, to the
///   top, the empty path, and to `docs/spec`;
/// - the later `join` of a constant ends the path at the folder where the
///   literals before it end, `.github`, named at the line of the folder;
/// - `parent`, a method between two `join`s, another function, a variable
///   that is no one literal and a place among another macro's tokens are
///   each followed nowhere;
/// - an absolute `join` leads out;
/// - `env!` of another variable and a `join` of texts name nothing;
/// - `concat!` with another macro after the folder, and `concat!` of the
///   folder alone, are followed nowhere; before `/data/x.txt` it leads
///   into the crate, and before `x/y.txt` to `crates/ax/y.txt`, as the
///   text is written;
/// - the folder given to `env!` itself is followed nowhere, at both calls,
///   and so is the folder given to a function that is not `Path::new`;
/// - the path that climbs above the top leads out, whatever is joined to
///   it after; and `option_env!` with a `join` is followed nowhere.
#[test]
fn a_path_from_the_crate_s_folder_is_followed_while_its_steps_are_literals() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");
    let mut paths = over(&found, 10, 10, &[]);
    paths.extend(over(&found, 18, 34, &[32]));
    paths.extend(over(&found, 52, 55, &[]));
    paths.extend(over(&found, 62, 63, &[]));
    paths.extend(over(&found, 69, 70, &[]));

    assert_eq!(
        paths,
        [
            (10, to(".claude/hooks/hook.sh")),
            (18, FOLDER),
            (19, to("crates/a/tests/it/goldens")),
            (20, to("")),
            (21, to(".github")),
            (24, to("docs/spec")),
            (25, FOLDER),
            (26, FOLDER),
            (27, FOLDER),
            (29, FOLDER),
            (30, FOLDER),
            (31, FOLDER),
            (33, Reach::Out),
            (52, FOLDER),
            (53, FOLDER),
            (54, to("crates/a/data/x.txt")),
            (55, to("crates/ax/y.txt")),
            (62, FOLDER),
            (62, FOLDER),
            (63, FOLDER),
            (69, Reach::Out),
            (70, FOLDER),
        ]
    );
}

/// The crate's folder that no followed form consumes where it stands is
/// followed nowhere, and a later step that is no literal ends a chain at
/// the folder where its literals end.
///
/// Scenario: ast-grep's matches over lines 73 to 94 of the sample, without
/// the two including macros of lines 75 and 90, read as the same file: the
/// folder as a `const` and as a `static`; bound by `let` to a name that a
/// later line joins a climbing path to; given to `PathBuf::from` and
/// pushed to on the next line; in an array that is collected to a path;
/// made a `String` and added to; bound to a name that a later line
/// formats; given to `Path::join` called as a function; with a first
/// `join` of a constant and then one of a literal; with a `join` of a
/// literal that climbs to `probe`, then one of a variable, then one of a
/// literal; in `concat!` with a literal, given to `Path::new`, with a
/// `join` of a literal, and the same with a `join` of a variable; that
/// `concat!` among the arguments of `vec!`; `concat!` inside `concat!`;
/// `Path::new` of that `concat!` as the receiver of `parent`; and a chain
/// of a literal `join` as the receiver of `exists`. Line 128: a chain of a
/// literal `join` from `env!` of a variable that `concat!` builds.
///
/// Expected behavior:
/// - the `const`, the `static`, the `let`, the folder pushed to, collected,
///   added to, formatted later, and given to `Path::join` as a function
///   are each followed nowhere, at the line of the folder, and the lines
///   that build on a name, 79 and 81, name nothing;
/// - a first `join` that is given no literal is followed nowhere;
/// - the `join` of a variable after a literal ends the chain at `probe`,
///   whatever is joined after it;
/// - `concat!` with a literal starts a chain: its literal `join` leads to
///   `probe/t.txt`, and its `join` of a variable ends at `probe`;
/// - `concat!` among another macro's tokens, `concat!` inside `concat!`,
///   and `Path::new` of a `concat!` as the receiver of `parent` are each
///   followed nowhere;
/// - `exists` leaves a chain where it leads, `crates/a/data`;
/// - a chain from a variable that is no one literal is followed nowhere.
#[test]
fn the_crate_s_folder_that_no_followed_form_consumes_is_followed_nowhere() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");

    assert_eq!(
        over(&found, 73, 94, &[75, 90]),
        [
            (73, FOLDER),
            (74, FOLDER),
            (78, FOLDER),
            (80, FOLDER),
            (82, FOLDER),
            (83, FOLDER),
            (84, FOLDER),
            (85, FOLDER),
            (86, FOLDER),
            (87, to("probe")),
            (88, to("probe/t.txt")),
            (89, to("probe")),
            (91, FOLDER),
            (92, FOLDER),
            (93, FOLDER),
            (94, to("crates/a/data")),
        ]
    );
    assert_eq!(over(&found, 128, 128, &[]), [(128, FOLDER)]);
}

/// After a step that is no literal, a literal that climbs is seen, and
/// makes the read one that no form follows.
///
/// Scenario: lines 143 to 147 of the sample hold a chain each that joins
/// `src` and then a variable to the crate's folder, and after them: a
/// literal that climbs three folders; an absolute literal; a literal that
/// descends; a literal whose names hold `..` and that climbs nowhere; and
/// a second variable and then a literal that holds `..` between two names.
///
/// Expected behavior:
/// - the literal that climbs and the absolute one are followed nowhere;
/// - the one that descends leaves the chain at the folder where its
///   literals ended, `crates/a/src`, and so does the one whose names only
///   hold two dots;
/// - a `..` after two steps that are no literal is followed nowhere.
#[test]
fn a_literal_that_climbs_after_a_step_that_is_no_literal_is_followed_nowhere() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");

    assert_eq!(
        over(&found, 143, 147, &[]),
        [
            (143, FOLDER),
            (144, FOLDER),
            (145, to("crates/a/src")),
            (146, to("crates/a/src")),
            (147, FOLDER),
        ]
    );
}

/// A chain in whose statement a method of the standard library that gives
/// another path is named is followed nowhere, for each method that the
/// reader knows, wherever in the statement it stands.
///
/// Scenario: the methods are those of `MOVES`, written out here. Lines 98
/// to 105 of the sample hold, in that order, one chain of a literal `join`
/// as the receiver of each, the last with white space around its `.` and
/// its name. Lines 132 to 139 hold a chain of a literal `join` each: with
/// `to_path_buf` between it and `with_file_name`, inside a call; in
/// brackets, then `with_file_name`; given by reference to
/// `Path::with_file_name`, called as a function; made an `Option` and given
/// `Path::parent` by its path, not called; in a closure after
/// `Path::parent` in the same statement; bound to a name `parent`, with
/// `.parent` and `.iter` in its own literal; with `to_path_buf`
/// after it and nothing more; and `concat!` of the folder and a literal
/// inside a call whose result is given to `with_extension`.
///
/// Expected behavior:
/// - the list holds `parent`, `ancestors`, `with_file_name`,
///   `with_extension`, `with_added_extension`, `strip_prefix`,
///   `components` and `iter`, and no other;
/// - each of the eight chains of lines 98 to 105 is followed nowhere;
/// - the five chains of lines 132 to 136 are followed nowhere: the method
///   is named after a hop, after a bracket, before the chain as a function,
///   by its path alone, and before the chain in the statement;
/// - a name that the chain is bound to, and what its own literal spells,
///   are no method: line 137 leads to `crates/a/a.parent/b.iter`;
/// - a method that the list does not hold leaves the chain where it leads,
///   `crates/a/a/b`;
/// - `concat!` of the folder in such a statement is followed nowhere.
#[test]
fn a_chain_in_whose_statement_a_method_that_gives_another_path_is_named_is_followed_nowhere() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");

    assert_eq!(
        MOVES,
        [
            "parent",
            "ancestors",
            "with_file_name",
            "with_extension",
            "with_added_extension",
            "strip_prefix",
            "components",
            "iter",
        ]
    );
    assert_eq!(
        over(&found, 98, 105, &[]),
        (98..=105).map(|line| (line, FOLDER)).collect::<Vec<_>>()
    );
    assert_eq!(
        over(&found, 132, 139, &[]),
        [
            (132, FOLDER),
            (133, FOLDER),
            (134, FOLDER),
            (135, FOLDER),
            (136, FOLDER),
            (137, to("crates/a/a.parent/b.iter")),
            (138, to("crates/a/a/b")),
            (139, FOLDER),
        ]
    );
}

/// In a doc test, a call of `include_str!` or `include_bytes!`, the name
/// `CARGO_MANIFEST_DIR`, and a `use` that renames a followed macro are
/// each a read that is followed nowhere.
///
/// Scenario: lines 108 to 121 of the sample are one doc of two fences. The
/// first, which rustdoc compiles, holds `include_str!` given `concat!` of
/// the crate's folder, on one line; `include_bytes!` of a literal;
/// `use core::include_str as text;`; `env!` of another variable; and
/// `env!` of the crate's folder. The second is a `text` fence that holds
/// `include_str!`.
///
/// Expected behavior:
/// - four lines of the compiled fence are each followed nowhere, once, at
///   lines 111, 112, 113 and 115;
/// - `env!` of another variable names nothing, and neither does the fence
///   that rustdoc does not compile.
#[test]
fn in_a_doc_test_a_read_is_followed_nowhere() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");

    assert_eq!(
        over(&found, 108, 121, &[]),
        [(111, DOC), (112, DOC), (113, DOC), (115, DOC)]
    );
}

/// The lines of a file's docs are asked for only where a doc line spells a
/// read.
///
/// Scenario: seven texts of two lines each: a doc line that spells
/// `include_str`, one that spells `include_bytes`, one that spells
/// `CARGO_MANIFEST_DIR` alone, an inner doc line that renames `option_env`
/// and one that renames `concat`; a doc line of prose; and a line of code
/// that spells `include_str!` under a doc line of prose.
///
/// Expected behavior:
/// - each of the first five spells a read;
/// - the prose does not, and neither does the code: what stands in no doc
///   line is no doc test's.
#[test]
fn the_docs_of_a_file_are_read_only_where_a_doc_line_spells_a_read() {
    let spells = |line: &str| spells_a_read(&format!("{line}\nfn item() {{}}\n"));

    assert!(spells("/// let text = include_str!(\"a.txt\");"));
    assert!(spells("    /// let bytes = include_bytes!(\"a.bin\");"));
    assert!(spells("/// let dir = folder(\"CARGO_MANIFEST_DIR\");"));
    assert!(spells("//! use core::option_env as var;"));
    assert!(spells("/// use core::concat as glue;"));
    assert!(!spells(
        "/// Says what the item holds, as the tree holds it."
    ));
    assert!(!spells_a_read(
        "/// Says what the item holds.\nconst TEXT: &str = include_str!(\"a.txt\");\n"
    ));
}

/// In a doc test, a variable of the build that is not plainly another is
/// taken for the crate's folder.
///
/// Scenario: lines 150 to 160 of the sample are one doc whose fence, which
/// rustdoc compiles, holds: `env!` of the folder's name with one letter
/// spelt by an escape; `option_env!` of the name built by `concat!`;
/// `env!` of another variable with a message; `env!` of another variable
/// as a raw string; `option_env!` of another variable, with white space
/// and in square brackets; and a name `env` compared by `!=`.
///
/// Expected behavior:
/// - the escape, the `concat!` and the raw string are each followed
///   nowhere, at lines 153, 154 and 156: none is one plain string literal
///   with no escape;
/// - the two that plainly name another variable name nothing, and neither
///   does the comparison, which calls no macro.
#[test]
fn in_a_doc_test_a_variable_that_is_not_plainly_another_is_taken_for_the_folder() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");

    assert_eq!(
        over(&found, 150, 160, &[]),
        [(153, DOC), (154, DOC), (156, DOC)]
    );
}

/// In a crate at the repository's top, the crate's folder is the top, and
/// a path that climbs from it leads out.
///
/// Scenario: the same matches, read as the file `reads.rs` of a crate whose
/// folder is the top, the empty path: lines 4, 5, 9, 10, 18, 19, 20, 53, 54,
/// 55, 87 and 88.
///
/// Expected behavior:
/// - a file beside the sample is named at the top, and one above it leads
///   out;
/// - `concat!` of the folder and a path that climbs leads out, at both
///   lines that hold one;
/// - the folder alone is followed nowhere, and a `join` leads from the
///   top;
/// - `join("../..")` leads out;
/// - `concat!` of the folder alone is followed nowhere; before
///   `/data/x.txt` it leads to `data/x.txt`; and before a text that opens
///   with no `/` it leads out, beside the top;
/// - a chain that climbs out and is then given a variable leads out, and
///   so does a chain from a `concat!` that climbs out.
#[test]
fn in_a_crate_at_the_top_the_crate_s_folder_is_the_top() {
    let found = names("reads.rs", "");
    let at: Vec<(u32, Reach)> = found
        .into_iter()
        .filter(|(line, _)| [4, 5, 9, 10, 18, 19, 20, 53, 54, 55, 87, 88].contains(line))
        .collect();

    assert_eq!(
        at,
        [
            (4, to("beside.txt")),
            (5, Reach::Out),
            (9, Reach::Out),
            (10, Reach::Out),
            (18, FOLDER),
            (19, to("tests/it/goldens")),
            (20, Reach::Out),
            (53, FOLDER),
            (54, to("data/x.txt")),
            (55, Reach::Out),
            (87, Reach::Out),
            (88, Reach::Out),
        ]
    );
}
