// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is held with no disk: the exclude rules of a listing, as the walk
//! hands them over and asks them, which a disk that folds case cannot be
//! made to show; and the words in which a failure of the library's is
//! said.

use gix::error::ResultExt as _;
use gix::ignore::Search;

use super::disk::What;
use super::failure::in_no_words_of_a_file;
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

/// A failure of the library's is said in the system's own words where the system refused the library something, and otherwise in the adapter's words alone.
///
/// Scenario: the members are three failures as the library gives them, each said with the adapter's words `the library does not read it` for where the system refused nothing. The first carries an error of the system's with its code, that of a permission denied. The second carries an input and output error that has no code of the system's and whose text is a line as a file might hold it. The third is the library's own, of a `.git` file whose text is no `gitdir:` line, and carries no error of the system's.
///
/// Expected behavior:
/// - the first is said in the words that the system has for its code;
/// - the second and the third are said in the adapter's words alone, with nothing of the line.
#[test]
fn a_failure_of_the_library_s_is_said_in_the_system_s_words_or_in_the_adapter_s_alone() {
    let denied = || std::io::Error::from_raw_os_error(13);
    let by_the_system = Err::<(), _>(denied()).or_error();
    let with_no_code = Err::<(), _>(std::io::Error::other("token = a line of a file")).or_error();
    let of_the_library = gix::discover::parse::gitdir(b"token = a line of a file").map(|_| ());
    let otherwise = "the library does not read it";

    let said = [by_the_system, with_no_code, of_the_library].map(|failed| {
        failed
            .err()
            .map(|error| in_no_words_of_a_file(&error, otherwise))
    });

    assert_eq!(
        said,
        [
            Some(denied().to_string()),
            Some(otherwise.to_owned()),
            Some(otherwise.to_owned()),
        ]
    );
}
