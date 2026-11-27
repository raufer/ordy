// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exclude rules of a listing, as the walk hands them over and asks
//! them, with no disk: what a disk that folds case cannot be made to
//! show; and what a folder is, by its device and its number, which no
//! test can make two devices show.

use gix::ignore::Search;

use super::disk::What;
use super::fold::Fold;
use super::rules::Excludes;
use super::walk::Rules;

/// The rules of a folder that the walk has left are asked no longer.
///
/// Scenario: rules that match a name in any case, as a repository that ignores case has them, with none outside the folders and none in the index, are handed the top's rules, which state nothing; then those of the folder `dir`, which name `*.log`; and then those of its sibling `Dir`, which state nothing, as a disk that keeps case apart holds the two. `dir/x.log` is asked while the walk is at `dir`, and `Dir/x.log` once it is at `Dir`.
///
/// Expected behavior:
/// - each folder's rules are taken;
/// - `dir/x.log` is ignored while the walk is at `dir`;
/// - `Dir/x.log` is not ignored once the walk is at `Dir`: the rules of `dir` went when the walk left it.
#[test]
fn the_rules_of_a_folder_that_the_walk_has_left_are_asked_no_longer() {
    let none_in_the_index = |_: &[u8]| Ok(None);
    let any_case = Fold {
        case: true,
        composed: false,
    };
    let mut rules = Excludes::over(&none_in_the_index, &Search::default(), any_case);

    let at_the_top = rules.enter(0, b"", None);
    let at_dir = rules.enter(1, b"dir", Some(b"*.log\n"));
    let in_dir = rules.ignores(b"dir/x.log", What::File);
    let at_its_sibling = rules.enter(1, b"Dir", None);
    let in_its_sibling = rules.ignores(b"Dir/x.log", What::File);

    assert_eq!(
        (at_the_top, at_dir, at_its_sibling),
        (Ok(()), Ok(()), Ok(()))
    );
    assert!(in_dir);
    assert!(!in_its_sibling);
}

/// A folder is told by the device that holds it and by its number there, both.
///
/// Scenario: four folders are named as the system names one: the first on device 7 under the number 31; the second by those same two; the third on device 8 under the number 31, as another disk may hold a folder under a number that the first disk uses; and the fourth on device 7 under the number 32.
///
/// Expected behavior:
/// - the first and the second are one folder;
/// - the first and the third are two folders, though their numbers are alike;
/// - the first and the fourth are two folders, though one device holds both.
#[cfg(unix)]
#[test]
fn a_folder_is_told_by_the_device_that_holds_it_and_by_its_number_there() {
    use super::place::Is;

    let (first, second) = (Is::of(7, 31), Is::of(7, 31));
    let (on_another_device, under_another_number) = (Is::of(8, 31), Is::of(7, 32));

    assert_eq!(first, second);
    assert_ne!(first, on_another_device);
    assert_ne!(first, under_another_number);
}
