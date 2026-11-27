// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exclude file that a repository's own configuration states: read as
//! git reads it, from the top where it is not absolute and before the
//! repository's own `info/exclude`; none where it is stated as empty or
//! is not there; and refused where it is stated under a home or under
//! the folder of a git program, neither of which the adapter knows.

use ordy_tree_git::Repository;
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared, assert_holds};

use crate::git::{add, git, listed_by_git, repository};
use crate::home::{at_home, listed};
use crate::room::{room, working};

/// Returns a repository named `name`, with a home beside it, that holds
/// `files`, none recorded, and whose own files ignore nothing.
fn holding(name: &str, files: &Prepared) -> Folder {
    let folder = Folder::fresh(room(), name);
    repository(folder.home(), folder.path());
    add(folder.home(), files, folder.path());
    folder
}

/// The exclude file that the repository's own configuration states is read as git reads it, whether it stands outside the working tree or in it, and before the repository's own `info/exclude`.
///
/// Scenario: a repository holds `scratch.tmp`, `kept.tmp`, `scratch.log` and `tools/ignore`, which names `*.log`, none recorded; a file outside the working tree names `*.tmp`, and the repository's own `info/exclude` names `!kept.tmp`. The members are the two files, each stated in turn as `core.excludesFile` by the repository's own configuration: the one outside by its whole path, and the other as `tools/ignore`, a path that is not absolute.
///
/// Expected behavior:
/// - under the first, the tree holds `tools/ignore`, `scratch.log` and `kept.tmp`, which the repository's own `info/exclude` takes back, and no `scratch.tmp`;
/// - under the second, it holds `tools/ignore`, `scratch.tmp` and `kept.tmp`, and no `scratch.log`;
/// - under each, its paths are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn the_exclude_file_that_the_repository_s_own_configuration_states_is_read_as_git_reads_it() {
    let unrecorded = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("kept.tmp", "kept\n")
        .file("scratch.log", "scratch\n")
        .file("tools/ignore", "*.log\n");
    let folder = holding("stated-read", &unrecorded);
    let (home, top) = (folder.home(), folder.path());
    let beside = home.join("beside");
    at_home(&beside, &[("rules", "*.tmp\n")]).expect("the file is written");
    let whole = beside.join("rules");
    let whole = whole.to_str().expect("the room's path is text");
    std::fs::write(top.join(".git/info/exclude"), "!kept.tmp\n").expect("the file is written");
    let kept = Prepared::new()
        .file("kept.tmp", "kept\n")
        .file("tools/ignore", "*.log\n");
    let members = [
        (whole, kept.clone().file("scratch.log", "scratch\n")),
        ("tools/ignore", kept.file("scratch.tmp", "scratch\n")),
    ];

    for (stated, held) in members {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let tree = working(&folder).expect("the repository has a working tree");

        assert_holds(&tree, &held);
        assert_eq!(listed(top), Ok(listed_by_git(home, top)), "{stated}");
    }
}

/// An exclude file that the repository's own configuration states as empty, or that is not there, ignores nothing.
///
/// Scenario: a repository holds `scratch.tmp`, not recorded. The members are two values, each stated in turn as `core.excludesFile` by the repository's own configuration: the empty one, and the whole path of a file that does not stand.
///
/// Expected behavior:
/// - under each, the tree holds `scratch.tmp`: the repository is opened, and no rule is read;
/// - under each, its paths are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn an_exclude_file_stated_as_empty_or_that_is_not_there_ignores_nothing() {
    let unrecorded = Prepared::new().file("scratch.tmp", "scratch\n");
    let folder = holding("stated-nothing", &unrecorded);
    let (home, top) = (folder.home(), folder.path());
    let absent = home.join("not-there");
    let absent = absent.to_str().expect("the room's path is text");

    for stated in ["", absent] {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let tree = working(&folder).expect("the repository has a working tree");

        assert_holds(&tree, &unrecorded);
        assert_eq!(listed(top), Ok(listed_by_git(home, top)), "{stated}");
    }
}

/// An exclude file that the repository's own configuration states under a home, or under the folder of a git program, is refused, the adapter knowing neither.
///
/// Scenario: the members are three paths, each stated in turn as `core.excludesFile` by the own configuration of a repository that holds nothing: `~/ignore`, under the home of whoever asks; `~root/ignore`, under the home of a user by name; and `%(prefix)/ignore`, under the folder of a git program. The repository is opened under each.
///
/// Expected behavior:
/// - under each, the repository is refused as unreadable: the refusal names the exclude file that the repository states, and says that its path, as it is stated, stands under a home or under the folder of a git program, neither of which is read, where a whole path or a path from the repository's top is.
#[test]
fn an_exclude_file_stated_under_a_home_or_under_the_folder_of_a_git_program_is_refused() {
    let folder = holding("stated-nowhere", &Prepared::new());
    let (home, top) = (folder.home(), folder.path());

    for stated in ["~/ignore", "~root/ignore", "%(prefix)/ignore"] {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let refused = Repository::open(top).map(|_| ());

        assert_eq!(
            refused,
            Err(TreeError::Unreadable {
                what: format!(
                    "The exclude file that the repository `{}` states",
                    top.display()
                ),
                why: format!(
                    "its path `{stated}` stands under a home or under the folder of a git program, neither of which is read, where a whole path or a path from the repository's top is"
                ),
            }),
            "{stated}"
        );
    }
}
