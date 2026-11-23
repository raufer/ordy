// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exclude rules of a listing, as the walk hands them over and asks
//! them, with no disk: what a disk that folds case cannot be made to
//! show.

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
