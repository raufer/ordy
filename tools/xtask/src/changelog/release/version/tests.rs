// SPDX-License-Identifier: MIT OR Apache-2.0
//! A version: how it reads and prints, in Cargo's spelling and in Python's,
//! the version that follows it, and their order.

use super::{Step, Version};

/// Returns the release of three numbers.
const fn version(major: u64, minor: u64, patch: u64) -> Version {
    Version {
        major,
        minor,
        patch,
        alpha: None,
    }
}

/// Returns the alpha `alpha` of the release of three numbers.
const fn alpha(major: u64, minor: u64, patch: u64, alpha: u64) -> Version {
    Version {
        alpha: Some(alpha),
        ..version(major, minor, patch)
    }
}

/// A version reads as three numbers joined by `.`, and prints as it reads.
///
/// Scenario: `0.1.0`, `0.12.3` and `1.0.0` are read, and each is printed again.
///
/// Expected behavior:
/// - they read as the numbers 0, 1, 0; then 0, 12, 3; then 1, 0, 0;
/// - each prints as the text it was read from.
#[test]
fn a_version_reads_as_three_numbers_and_prints_as_it_reads() {
    assert_eq!(Version::read("0.1.0"), Some(version(0, 1, 0)));
    assert_eq!(Version::read("0.12.3"), Some(version(0, 12, 3)));
    assert_eq!(Version::read("1.0.0"), Some(version(1, 0, 0)));
    assert_eq!(version(0, 1, 0).to_string(), "0.1.0");
    assert_eq!(version(0, 12, 3).to_string(), "0.12.3");
    assert_eq!(version(1, 0, 0).to_string(), "1.0.0");
}

/// An alpha reads as its release's three numbers with `-alpha.N` after them, prints as it reads, and is spelt `aN` for Python's index.
///
/// Scenario: `0.1.0-alpha.1` and `0.2.3-alpha.12` are read; each is printed again, and spelt as Python's index spells it, beside the release `0.2.0`.
///
/// Expected behavior:
/// - they read as the alpha 1 of 0, 1, 0, and the alpha 12 of 0, 2, 3;
/// - each prints as the text it was read from;
/// - Python's index spells them `0.1.0a1` and `0.2.3a12`, and the release `0.2.0` as `0.2.0`.
#[test]
fn an_alpha_reads_with_its_number_after_the_three_and_is_spelt_a_n_for_python() {
    assert_eq!(Version::read("0.1.0-alpha.1"), Some(alpha(0, 1, 0, 1)));
    assert_eq!(Version::read("0.2.3-alpha.12"), Some(alpha(0, 2, 3, 12)));
    assert_eq!(alpha(0, 1, 0, 1).to_string(), "0.1.0-alpha.1");
    assert_eq!(alpha(0, 2, 3, 12).to_string(), "0.2.3-alpha.12");
    assert_eq!(alpha(0, 1, 0, 1).python(), "0.1.0a1");
    assert_eq!(alpha(0, 2, 3, 12).python(), "0.2.3a12");
    assert_eq!(version(0, 2, 0).python(), "0.2.0");
}

/// A text that is not three numbers in digits alone, with an alpha's number or none after them, is no version.
///
/// Scenario: sixteen texts are read: two numbers, four numbers, an empty part, a release candidate, a beta, a build, a leading zero, a sign, a space, a number too large to hold; then an alpha with no number, with a leading zero, with two numbers, in Python's spelling, with a capital, and an alpha's number with no mark.
///
/// Expected behavior:
/// - none of `0.1`, `0.1.0.0`, `0..1`, `0.2.0-rc.1`, `0.2.0-beta.1`, `0.2.0+build`, `0.01.0`, `0.+1.0`, `0.1.0 `, `0.1.99999999999999999999`, `0.2.0-alpha.`, `0.2.0-alpha.01`, `0.2.0-alpha.1.2`, `0.2.0a1`, `0.2.0-Alpha.1` and `0.2.0-1` reads as a version.
#[test]
fn a_text_that_is_not_three_numbers_and_an_alpha_s_or_none_is_no_version() {
    for text in [
        "0.1",
        "0.1.0.0",
        "0..1",
        "0.2.0-rc.1",
        "0.2.0-beta.1",
        "0.2.0+build",
        "0.01.0",
        "0.+1.0",
        "0.1.0 ",
        "0.1.99999999999999999999",
        "0.2.0-alpha.",
        "0.2.0-alpha.01",
        "0.2.0-alpha.1.2",
        "0.2.0a1",
        "0.2.0-Alpha.1",
        "0.2.0-1",
    ] {
        assert_eq!(Version::read(text), None, "{text}");
    }
}

/// The version that follows is the next patch, or the next minor with its patch at zero, and none from 1.0 on.
///
/// Scenario: the version after `0.1.0` and after `0.2.9` is asked for, as a patch and as a minor; then the version after `1.0.0`, each way.
///
/// Expected behavior:
/// - after `0.1.0` come `0.1.1` and `0.2.0`;
/// - after `0.2.9` come `0.2.10` and `0.3.0`;
/// - after `1.0.0` comes none, as a patch or as a minor.
#[test]
fn the_version_that_follows_is_the_next_patch_or_the_next_minor() {
    assert_eq!(version(0, 1, 0).next(Step::Patch), Some(version(0, 1, 1)));
    assert_eq!(version(0, 1, 0).next(Step::Minor), Some(version(0, 2, 0)));
    assert_eq!(version(0, 2, 9).next(Step::Patch), Some(version(0, 2, 10)));
    assert_eq!(version(0, 2, 9).next(Step::Minor), Some(version(0, 3, 0)));
    assert_eq!(version(1, 0, 0).next(Step::Patch), None);
    assert_eq!(version(1, 0, 0).next(Step::Minor), None);
}

/// After an alpha, the next patch is the release that it leads to, and so is the next minor of an alpha of a minor; and none from 1.0 on.
///
/// Scenario: the version after `0.2.0-alpha.3`, an alpha of a minor, and after `0.2.4-alpha.1`, an alpha of a patch, is asked for, as a patch and as a minor; then the version after `1.0.0-alpha.1`, each way.
///
/// Expected behavior:
/// - after `0.2.0-alpha.3` comes `0.2.0`, as a patch and as a minor;
/// - after `0.2.4-alpha.1` come `0.2.4` as a patch and `0.3.0` as a minor;
/// - after `1.0.0-alpha.1` comes none, as a patch or as a minor.
#[test]
fn after_an_alpha_the_next_patch_is_its_release_and_so_is_the_next_minor_of_an_alpha_of_a_minor() {
    assert_eq!(alpha(0, 2, 0, 3).next(Step::Patch), Some(version(0, 2, 0)));
    assert_eq!(alpha(0, 2, 0, 3).next(Step::Minor), Some(version(0, 2, 0)));
    assert_eq!(alpha(0, 2, 4, 1).next(Step::Patch), Some(version(0, 2, 4)));
    assert_eq!(alpha(0, 2, 4, 1).next(Step::Minor), Some(version(0, 3, 0)));
    assert_eq!(alpha(1, 0, 0, 1).next(Step::Patch), None);
    assert_eq!(alpha(1, 0, 0, 1).next(Step::Minor), None);
}

/// Versions order as their numbers do, and not as their texts do; an alpha comes before its release, and after a lower alpha of it.
///
/// Scenario: `0.9.0`, `0.10.0`, `0.10.1` and `1.0.0` are compared, each with the next; then `0.1.0`, `0.1.1-alpha.2`, `0.1.1-alpha.10`, `0.1.1` and `0.2.0-alpha.1`, each with the next.
///
/// Expected behavior:
/// - `0.9.0` is before `0.10.0`, which is before `0.10.1`, which is before `1.0.0`;
/// - `0.1.0` is before `0.1.1-alpha.2`, which is before `0.1.1-alpha.10`, which is before `0.1.1`, which is before `0.2.0-alpha.1`.
#[test]
fn versions_order_as_their_numbers_do_and_an_alpha_before_its_release() {
    assert!(version(0, 9, 0) < version(0, 10, 0));
    assert!(version(0, 10, 0) < version(0, 10, 1));
    assert!(version(0, 10, 1) < version(1, 0, 0));
    assert!(version(0, 1, 0) < alpha(0, 1, 1, 2));
    assert!(alpha(0, 1, 1, 2) < alpha(0, 1, 1, 10));
    assert!(alpha(0, 1, 1, 10) < version(0, 1, 1));
    assert!(version(0, 1, 1) < alpha(0, 2, 0, 1));
}
