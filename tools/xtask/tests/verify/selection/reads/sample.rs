// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each form of a call names, over the sample `reads.rs` of
//! `cases/selection/reads-sample.txt`: what the real ast-grep printed for
//! it, with the rules that the reading sends, is read here and held to what
//! the judgment says.

use xtask::affected::follow::{Named, Reach, named};
use xtask::affected::reads::RULES;
use xtask::syntax::found::read;

/// Each recorded case was recorded with the rules that the reading sends.
///
/// Scenario: the three cases of the reads are read: the sample, the
/// stand-in tree, and the tree with a file whose paths are followed to no
/// file. Each holds the command line that ast-grep was started with.
///
/// Expected behavior:
/// - each command line gives ast-grep exactly the three rules that the
///   reading sends, in their order, joined as the tool joins them: so a
///   rule whose text changes fails here until its cases are recorded again.
#[test]
fn each_recorded_case_was_recorded_with_the_rules_that_the_reading_sends() {
    let sent = format!(
        " --inline-rules {} --json=stream -- ",
        xtask::syntax::set(&RULES).replace('\n', "\\n")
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
            "the tree with paths followed to no file",
            include_str!("../../cases/selection/reads-unfollowed.txt"),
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

fn under(folder: &str) -> Reach {
    Reach::Under(folder.to_owned())
}

/// A file that is brought in is named from the folder of the file that
/// holds the call, by whatever path and at whatever place the macro is
/// written.
///
/// Scenario: ast-grep's matches over lines 4 to 15, 32, 37 to 45, 49 to 51,
/// 56 to 59 and 66 of the sample, read as `crates/a/src/deep/reads.rs` of
/// the crate in `crates/a`:
/// `include_str!` of a file beside it and of one three folders up;
/// `include_bytes!` by a path, given a raw literal; a raw `include_str!`
/// given a raw literal with a comma after it; `include!`; `include_str!`
/// given `concat!` of the crate's folder and a literal; one that climbs
/// above the top and one given an absolute path; one given `concat!` of
/// another variable, one given a literal with an escape, and one given
/// another macro; `include_bytes!` among the arguments of `vec!`;
/// `include_str!` as the value of a `doc` attribute, under a `cfg_attr`,
/// and in the body of a `macro_rules!`; one given two literals, one given
/// another macro that holds the crate's folder, and one given `concat!` of
/// a macro that is not `env!`; `include_str!` with white space around its
/// parts, in square brackets, in braces, and with a comment before its
/// literal; and one given `concat!` by a path, of the crate's folder under
/// the raw name of `env!` and a literal.
///
/// Expected behavior:
/// - the two plain ones lead to the file beside and to `crates/map.toml`;
/// - the raw spellings lead to `LICENSE` and `NOTICE`, and `include!` to
///   `tools/built.rs`;
/// - the one given `concat!` leads from the crate's folder, to
///   `GOVERNANCE.md`, and is named twice at its line: by the file brought
///   in, and by the folder;
/// - the two that leave the repository lead out;
/// - the three that are given no literal are followed nowhere: under the
///   top;
/// - the four among another macro's tokens, in an attribute or in a macro's
///   body lead where their literal says;
/// - the one given two literals, the one given another macro and the one
///   given `concat!` of no `env!` are followed nowhere: under the top;
/// - the ones with white space, in square brackets and in braces lead to
///   the file beside, and the one with a comment is followed nowhere;
/// - the one given `concat!` by a path leads to `by-a-path.md`, named
///   twice at its line as the first one is.
#[test]
fn a_file_that_is_brought_in_is_named_from_the_folder_of_the_file_that_holds_the_call() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");
    let at = |first: u32, last: u32| -> Vec<(u32, Reach)> {
        found
            .iter()
            .filter(|(line, _)| (first..=last).contains(line))
            .filter(|(line, _)| *line != 10)
            .cloned()
            .collect()
    };

    assert_eq!(
        at(4, 15),
        [
            (4, to("crates/a/src/deep/beside.txt")),
            (5, to("crates/map.toml")),
            (6, to("LICENSE")),
            (7, to("NOTICE")),
            (8, to("tools/built.rs")),
            (9, to("GOVERNANCE.md")),
            (9, to("GOVERNANCE.md")),
            (11, Reach::Out),
            (12, Reach::Out),
            (13, under("")),
            (14, under("")),
            (15, under("")),
        ]
    );
    assert_eq!(at(32, 32), [(32, to("crates/a/src/deep/in/a/macro.bin"))]);
    assert_eq!(
        at(37, 45),
        [
            (37, to("crates/a/README.md")),
            (40, to("docs/guide.md")),
            (45, to("docs/from-a-macro.md")),
        ]
    );
    assert_eq!(
        at(49, 51),
        [(49, under("")), (50, under("")), (51, under(""))]
    );
    assert_eq!(
        at(56, 59),
        [
            (56, to("crates/a/src/deep/spaced.txt")),
            (57, to("crates/a/src/deep/square.txt")),
            (58, to("crates/a/src/deep/curly.txt")),
            (59, under("")),
        ]
    );
    assert_eq!(
        at(66, 66),
        [(66, to("by-a-path.md")), (66, to("by-a-path.md"))]
    );
}

/// A path from the crate's folder is followed as far as its literals go,
/// and then is the folder where they end.
///
/// Scenario: ast-grep's matches over line 10, lines 18 to 34, 52 to 55,
/// 62, 63, 69 and 70 of the sample, read as the same file: the crate's
/// folder in `concat!` with two literals; alone, given to `Path::new`;
/// given to `PathBuf::from` with two `join`s of a literal; by a path of
/// `std`, with `join("../..")`; with a
/// `join` of a literal and then one of a constant, over three lines; by a
/// path of `core` with a message, behind `&`, with a `join` of a raw
/// literal; with `parent` before its `join`; with another method between
/// two `join`s; given to a function that is neither `Path::new` nor
/// `PathBuf::from`; `env!` of another variable; `env!` whose variable is
/// built by `concat!`; `option_env!` of the folder, alone; the folder among
/// the arguments of `assert!`; a `join` of an absolute path; a `join` of
/// texts; the folder in `concat!` before a literal and another macro, alone
/// in `concat!`, before a literal that stays in the crate, and before one
/// that opens with no `/`; the folder given to `env!` itself; the folder
/// given to a function whose name only ends like `Path::new`; a `join`
/// that climbs above the top and then a `join` of a variable; and
/// `option_env!` of the folder, unwrapped, with a `join`.
///
/// Expected behavior:
/// - `concat!` leads to `.claude/hooks/hook.sh`;
/// - alone, and as `option_env!` alone, it is the crate's own folder;
/// - the `join`s of literals lead to `crates/a/tests/it/goldens`, to the
///   top, the empty path, and to `docs/spec`;
/// - the `join` of a constant ends the path under `.github`, named at the
///   line of the folder, 21;
/// - `parent`, a method between two `join`s, another function, a variable
///   that is no one literal and a place among another macro's tokens are
///   each followed nowhere: under the top;
/// - an absolute `join` leads out;
/// - `env!` of another variable and a `join` of texts name nothing;
/// - `concat!` with another macro after the folder is followed nowhere;
///   alone it is the crate's folder; before `/data/x.txt` it leads into the
///   crate, and before `x/y.txt` to `crates/ax/y.txt`, as the text is
///   written;
/// - the folder given to `env!` itself is followed nowhere, at both calls,
///   and so is the folder given to a function that is not `Path::new`;
/// - the path that climbs above the top leads out, whatever is joined to
///   it after; and `option_env!` with a `join` is followed nowhere.
#[test]
fn a_path_from_the_crate_s_folder_is_followed_as_far_as_its_literals_go() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");
    let paths: Vec<(u32, Reach)> = found
        .into_iter()
        .filter(|(line, _)| {
            *line == 10
                || (18..=34).contains(line)
                || (52..=55).contains(line)
                || (62..=63).contains(line)
                || (69..=70).contains(line)
        })
        .filter(|(line, _)| *line != 32)
        .collect();

    assert_eq!(
        paths,
        [
            (10, to(".claude/hooks/hook.sh")),
            (18, to("crates/a")),
            (19, to("crates/a/tests/it/goldens")),
            (20, to("")),
            (21, under(".github")),
            (24, to("docs/spec")),
            (25, under("")),
            (26, under("")),
            (27, under("")),
            (29, under("")),
            (30, to("crates/a")),
            (31, under("")),
            (33, Reach::Out),
            (52, under("")),
            (53, to("crates/a")),
            (54, to("crates/a/data/x.txt")),
            (55, to("crates/ax/y.txt")),
            (62, under("")),
            (62, under("")),
            (63, under("")),
            (69, Reach::Out),
            (70, under("")),
        ]
    );
}

/// In a crate at the repository's top, the crate's folder is the top, and
/// a path that climbs from it leads out.
///
/// Scenario: the same matches, read as the file `reads.rs` of a crate whose
/// folder is the top, the empty path: lines 4, 5, 9, 10, 18, 19, 20, 53, 54
/// and 55.
///
/// Expected behavior:
/// - a file beside the sample is named at the top, and one above it leads
///   out;
/// - `concat!` of the folder and a path that climbs leads out, at both
///   lines that hold one, the first of them twice;
/// - the folder alone is the top, the empty path, and a `join` leads from
///   it;
/// - `join("../..")` leads out;
/// - `concat!` of the folder alone is the top; before `/data/x.txt` it
///   leads to `data/x.txt`; and before a text that opens with no `/` it
///   leads out, beside the top.
#[test]
fn in_a_crate_at_the_top_the_crate_s_folder_is_the_top() {
    let found = names("reads.rs", "");
    let at: Vec<(u32, Reach)> = found
        .into_iter()
        .filter(|(line, _)| [4, 5, 9, 10, 18, 19, 20, 53, 54, 55].contains(line))
        .collect();

    assert_eq!(
        at,
        [
            (4, to("beside.txt")),
            (5, Reach::Out),
            (9, Reach::Out),
            (9, Reach::Out),
            (10, Reach::Out),
            (18, to("")),
            (19, to("tests/it/goldens")),
            (20, Reach::Out),
            (53, to("")),
            (54, to("data/x.txt")),
            (55, Reach::Out),
        ]
    );
}
