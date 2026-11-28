// SPDX-License-Identifier: MIT OR Apache-2.0
//! A configuration that is not there, which refuses nothing; and which
//! configuration is judged where a folder offers the library two
//! repositories.

use std::ffi::OsStr;
use std::path::Path;

use ordy_tree_git::Repository;
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::{git, listed_by_git, states};
use crate::home::{listed, these};
use crate::own::made::led_out;
use crate::room::holding;

/// Returns the refusal of a repository whose `config` a link leads out
/// of the folder that holds it.
fn led_outside() -> Result<(), TreeError> {
    Err(TreeError::Unreadable {
        what: "The repository's own `config`".to_owned(),
        why: "the way to it leaves the folder that holds it, and no file reached so is read"
            .to_owned(),
    })
}

/// Makes the folder `place` a repository with no working tree, beside
/// whatever stands in it.
fn made_bare(home: &Path, place: &Path) {
    let _ = git(home, place, &["init", "--quiet", "--bare"].map(OsStr::new));
}

/// A configuration that is not there refuses nothing.
///
/// Scenario: the members are two repositories, each of which holds `main.py`. The first's `config` states that a working tree has a configuration of its own, and no `config.worktree` stands in its folder. The second's `config` is removed. Each working tree is listed, and git lists the first, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each lists `main.py`;
/// - git lists the first so too.
#[test]
fn a_configuration_that_is_not_there_refuses_nothing() {
    let files = Prepared::new().file("main.py", "main = 1\n");
    let none_of_its_own = holding("own-absent-worktree", &files);
    let none_at_all = holding("own-absent-config", &files);
    states(
        none_of_its_own.path(),
        "[extensions]\n\tworktreeConfig = true\n",
    );
    std::fs::remove_file(none_at_all.path().join(".git/config")).expect("the file is removed");

    let (of_the_first, of_the_second) =
        (listed(none_of_its_own.path()), listed(none_at_all.path()));

    assert_eq!(of_the_first, Ok(these(["main.py"])));
    assert_eq!(of_the_second, Ok(these(["main.py"])));
    assert_eq!(
        of_the_first,
        Ok(listed_by_git(
            none_of_its_own.home(),
            none_of_its_own.path()
        ))
    );
}

/// Where a folder offers the library two repositories, the configuration that is judged is that of the one which the library opens.
///
/// Scenario: the members are four folders, each of which is a repository's own folder and also holds a `.git` that is one, so that each holds two files `config`; in each, one of the two is moved outside the repository, with a link in its place that is written by its whole path. The first two are not named `.git`, and the library opens the `.git` inside such a folder: in the first the folder's own `config` leads out, and in the second the one inside its `.git`. The last two are named `.git`, each the own folder of a repository with a working tree, and the library opens such a folder itself: in the third the `config` inside its `.git` leads out, and in the fourth its own.
///
/// Expected behavior:
/// - the first is opened, as the `config` that leads out is not the one that is read;
/// - the second is refused as unreadable, by the repository's own `config`, whose way leaves the folder that holds it;
/// - the third is refused as a folder inside the repository whose top is the folder above it, as any repository's own folder is;
/// - the fourth is refused as the second is.
#[test]
fn where_a_folder_offers_two_repositories_the_configuration_of_the_one_opened_is_judged() {
    let two = |name: &str| {
        let folder = holding(name, &Prepared::new().file("main.py", "main = 1\n"));
        made_bare(folder.home(), folder.path());
        folder
    };
    let (outer_led, inner_led) = (two("own-two-outer"), two("own-two-inner"));
    let within = |name: &str| {
        let folder = holding(name, &Prepared::new().file("main.py", "main = 1\n"));
        let own = folder.path().join(".git");
        let _ = git(folder.home(), &own, &["init", "--quiet"].map(OsStr::new));
        (folder, own)
    };
    let ((deeper, deeper_own), (nearer, nearer_own)) =
        (within("own-two-deeper"), within("own-two-nearer"));
    let led = |folder: &Folder, config: &Path| led_out(folder.home(), config, "config");
    led(&outer_led, &outer_led.path().join("config")).expect("the file is moved");
    led(&inner_led, &inner_led.path().join(".git/config")).expect("the file is moved");
    led(&deeper, &deeper_own.join(".git/config")).expect("the file is moved");
    led(&nearer, &nearer_own.join("config")).expect("the file is moved");

    let asked = [outer_led.path(), inner_led.path(), &deeper_own, &nearer_own]
        .map(|folder| Repository::open(folder).map(|_| ()));

    let top = std::fs::canonicalize(deeper.path()).expect("the folder resolves");
    assert_eq!(
        asked,
        [
            Ok(()),
            led_outside(),
            Err(TreeError::InsideRepository {
                folder: deeper_own.display().to_string(),
                top: top.display().to_string(),
                resolved: true,
            }),
            led_outside(),
        ]
    );
}
