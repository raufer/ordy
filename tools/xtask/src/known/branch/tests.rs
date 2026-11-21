// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the trailers' reader, of what names, and of the batches.

use super::{Named, Spelling, Trailer, batches, named, read_trailers};

/// What git 2.50.1 printed for four commits, the latest first: two
/// trailers, the first folded over two lines; none; a `Test-Change:` line
/// in the body and not in the last paragraph, which git does not read as
/// a trailer; and a key in lower case.
const LOG: &str = "Known-Finding: TEST-017 \"a.rs: fn f() {\" kept until the parser has a reader\nTest-Change: a.rs::tests::old folded into the family\n\n\n\ntest-change: b.rs::tests::x the oracle moved\n\n";

fn trailer(key: &str, value: &str) -> Trailer {
    Trailer {
        key: key.to_owned(),
        value: value.to_owned(),
    }
}

/// Each line that git printed is one trailer, and a key matches whatever
/// its case.
///
/// Scenario: git's output for four commits, of which two carry trailers,
/// one of them with its key in lower case.
///
/// Expected behavior:
/// - three trailers, in git's order, each with its key as spelt and its
///   value trimmed;
/// - both `Test-Change` trailers answer to that key.
#[test]
fn each_trailer_line_is_a_key_and_a_value_and_keys_ignore_case() {
    let found = read_trailers(LOG);

    assert_eq!(
        found,
        [
            trailer(
                "Known-Finding",
                "TEST-017 \"a.rs: fn f() {\" kept until the parser has a reader"
            ),
            trailer("Test-Change", "a.rs::tests::old folded into the family"),
            trailer("test-change", "b.rs::tests::x the oracle moved"),
        ]
    );
    assert!(
        found
            .iter()
            .skip(1)
            .all(|trailer| trailer.is("Test-Change"))
    );
}

/// A trailer names what its value opens with, when a reason follows.
///
/// Scenario: one name, `a b.rs::tests::x`, whose path holds a space, and
/// trailers whose values are: the name and a reason; the name alone; the
/// name and only white space; the name and the place that a fix leaves for
/// the reason; a longer name that this one opens; another name; the name
/// under the other key.
///
/// Expected behavior:
/// - the first names it with a reason;
/// - the second, the third and the fourth name it without one;
/// - the three others do not name it.
#[test]
fn a_trailer_names_what_its_value_opens_with_when_a_reason_follows() {
    let name = "a b.rs::tests::x";
    let names =
        |key: &str, value: &str| trailer(key, value).names("Test-Change", name, Spelling::Flat);

    assert_eq!(
        names("Test-Change", "a b.rs::tests::x <reason>"),
        Named::WithoutReason
    );
    assert_eq!(
        names("Test-Change", "a b.rs::tests::x <reason> and why"),
        Named::WithReason
    );

    assert_eq!(
        names("Test-Change", "a b.rs::tests::x moved to c.rs"),
        Named::WithReason
    );
    assert_eq!(
        names("Test-Change", "a b.rs::tests::x"),
        Named::WithoutReason
    );
    assert_eq!(
        names("Test-Change", "a b.rs::tests::x   "),
        Named::WithoutReason
    );
    assert_eq!(
        names("Test-Change", "a b.rs::tests::x_too moved"),
        Named::No
    );
    assert_eq!(names("Test-Change", "b.rs::tests::x moved"), Named::No);
    assert_eq!(names("Known-Finding", "a b.rs::tests::x moved"), Named::No);
}

/// Runs of white space count as one when a name is compared flat, and not
/// when it is compared as it is spelt.
///
/// Scenario: a name that holds two spaces in a row, and a trailer whose
/// value holds one there; then the reverse; each compared flat, and then as
/// spelt.
///
/// Expected behavior:
/// - flat, each names the other with its reason;
/// - as spelt, neither names the other, and each names itself: with its
///   reason, and without one when white space alone follows the name.
#[test]
fn runs_of_white_space_count_as_one_when_flat_and_not_as_spelt() {
    let wide = "a  b.rs::tests::x";
    let narrow = "a b.rs::tests::x";
    let names = |value: &str, name: &str, spelling| {
        trailer("Test-Change", &format!("{value} moved")).names("Test-Change", name, spelling)
    };

    assert_eq!(names(narrow, wide, Spelling::Flat), Named::WithReason);
    assert_eq!(names(wide, narrow, Spelling::Flat), Named::WithReason);
    assert_eq!(
        trailer("Test-Change", &format!("{wide} \t ")).names("Test-Change", wide, Spelling::Exact),
        Named::WithoutReason
    );
    assert_eq!(names(narrow, wide, Spelling::Exact), Named::No);
    assert_eq!(names(wide, narrow, Spelling::Exact), Named::No);
    assert_eq!(names(wide, wide, Spelling::Exact), Named::WithReason);
}

/// Of several trailers, one with a reason outranks one without.
///
/// Scenario: three trailers: one that names another test, one that names
/// this test with no reason, one that names it with a reason; then the first
/// two alone; then the first alone.
///
/// Expected behavior:
/// - with a reason; without a reason; not named.
#[test]
fn of_several_trailers_one_with_a_reason_outranks_one_without() {
    let all = [
        trailer("Test-Change", "a.rs::other moved"),
        trailer("Test-Change", "a.rs::x"),
        trailer("Test-Change", "a.rs::x moved"),
    ];

    let of = |trailers: &[Trailer]| named(trailers, "Test-Change", "a.rs::x", Spelling::Flat);

    assert_eq!(of(&all), Named::WithReason);
    assert_eq!(of(&all[..2]), Named::WithoutReason);
    assert_eq!(of(&all[..1]), Named::No);
}

/// Paths go in runs that each fit the allowance, in their order, none lost.
///
/// Scenario: five paths of four bytes each and an allowance of ten bytes, a
/// path counted with the space after it; then one path longer than the
/// allowance between two short ones; then such a path before a short one;
/// then no path.
///
/// Expected behavior:
/// - runs of two, two and one;
/// - the long path is a run of its own;
/// - the long path that comes first is a run of its own too, and no run
///   stands empty before it;
/// - no run for no path.
#[test]
fn paths_go_in_runs_that_each_fit_the_allowance_in_their_order() {
    let five = ["a.rs", "b.rs", "c.rs", "d.rs", "e.rs"];
    let long = ["a.rs", "a_long_path.rs", "b.rs"];
    let first = ["a_long_path.rs", "b.rs"];

    assert_eq!(batches(&five, 10), [&five[0..2], &five[2..4], &five[4..5]]);
    assert_eq!(batches(&long, 10), [&long[0..1], &long[1..2], &long[2..3]]);
    assert_eq!(batches(&first, 10), [&first[0..1], &first[1..2]]);
    assert_eq!(batches(&[], 10), Vec::<&[&str]>::new());
}
