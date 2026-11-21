// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the sample of `cases/selection/reads-sample.txt` names where the
//! crate's folder is built on: what no followed form consumes, a literal
//! that climbs after a step that is no literal, and a method that moves a
//! path in a chain's statement.

use xtask::affected::follow::MOVES;

use super::sample::{FOLDER, names, over, to};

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
