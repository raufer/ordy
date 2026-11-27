// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repository's own configuration, judged before the library opens
//! anything: a `config`, or a `config.worktree` that is read, refuses
//! the repository where it is reached from outside, where the system
//! will not place it, where it cannot be read and where it holds no
//! configuration, each by the file's name and in words that hold nothing
//! of the file; whatever layout the repository has; and one that a link
//! leads to inside the repository is read as git reads it.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;
use std::path::Path;

use ordy_tree_git::Repository;
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, commit, git, listed_by_git, states};
use crate::home::{at_home, listed, these};
use crate::room::{Locked, holding, room};

/// Why a configuration that is reached from outside refuses.
const REACHED: &str = "it is reached from outside the repository, and no file that is, is read";

/// Why a file that holds no configuration refuses.
const NONE: &str = "what it holds is no configuration in git's form";

/// What a configuration states that gives a working tree one of its own.
const OF_ITS_OWN: &str = "[extensions]\n\tworktreeConfig = true\n";

/// Returns a repository named `name`, with a home beside it, that holds
/// `main.py`, not recorded.
fn of_one_file(name: &str) -> Folder {
    holding(name, &Prepared::new().file("main.py", "main = 1\n"))
}

/// Returns the refusal of a repository whose file `name` is not its own
/// to read, for `why`.
fn refusal(name: &str, why: &str) -> Result<(), TreeError> {
    Err(TreeError::Unreadable {
        what: format!("The repository's own `{name}`"),
        why: why.to_owned(),
    })
}

/// Returns how the repository at `folder` is opened: as it is, or how it
/// is refused.
fn asked(folder: &Path) -> Result<(), TreeError> {
    Repository::open(folder).map(|_| ())
}

/// Returns a repository named `name` whose own folder stands apart from
/// its working tree, in the folder `own` of its home, and which holds
/// `files`, none recorded.
fn apart(name: &str, files: &Prepared) -> Folder {
    let folder = Folder::fresh(room(), name);
    let own = folder.home().join("own");
    let made = ["init", "--quiet", "--separate-git-dir"].map(OsStr::new);
    let words = [&made[..], &[own.as_os_str()]].concat();
    let _ = git(folder.home(), folder.path(), &words);
    add(folder.home(), files, folder.path());
    folder
}

/// Returns a linked working tree named `name` of the repository `of`, in
/// which what stands in it is recorded first, for the tree to check out.
fn linked(of: &Folder, name: &str) -> Folder {
    let tree = Folder::fresh(room(), name);
    let _ = commit(of.home(), of.path(), "what the linked tree checks out");
    let adding = ["worktree", "add", "--quiet", "--detach"].map(OsStr::new);
    let words = [&adding[..], &[tree.path().as_os_str()]].concat();
    let _ = git(of.home(), of.path(), &words);
    tree
}

/// Puts, in place of the file `file` of the folder `own`, a link to a
/// file of that name in the folder `apart` of `home`, outside the
/// repository: a file that holds `text`, or, where none is given, the
/// file itself, moved there.
fn leads_out(own: &Path, home: &Path, file: &str, text: Option<&str>) -> std::io::Result<()> {
    let apart = home.join("apart");
    std::fs::create_dir_all(&apart)?;
    match text {
        Some(text) => {
            let _ = std::fs::remove_file(own.join(file));
            std::fs::write(apart.join(file), text)?;
        }
        None => std::fs::rename(own.join(file), apart.join(file))?,
    }
    symlink(apart.join(file), own.join(file))
}

/// A repository whose own configuration a link leads out of it is refused by the file's name, and nothing of the file is told; a `config.worktree` that nobody reads refuses nothing.
///
/// Scenario: the members are four repositories, each of which holds `main.py`, with one file of its own folder replaced by a link to a file outside the repository. The first's `config` leads to its own former configuration, moved outside. The second's `config` leads to a letter, which is no configuration. The third's `config` states that a working tree has a configuration of its own, and its `config.worktree` leads to a file outside that states an exclude file. The fourth's `config.worktree` leads to the same, and its `config` states no such thing, so that nobody reads the file. Each is opened; git itself, as a user whose own files ignore nothing, lists the first; and the fourth's working tree is listed.
///
/// Expected behavior:
/// - each of the four links is made;
/// - git itself lists the first's `main.py`: the link is one that git reads through;
/// - the first and the second are each refused as unreadable: the refusal opens with the repository's own `config` and says that it is reached from outside the repository, in exactly those words;
/// - the third is refused so, by its own `config.worktree`;
/// - the fourth is opened, and its one path is `main.py`.
#[test]
fn a_repository_whose_own_configuration_is_reached_from_outside_is_refused_by_the_file_s_name() {
    let moved = of_one_file("configuration-moved");
    let letter = of_one_file("configuration-letter");
    let second = of_one_file("configuration-second");
    let unread = of_one_file("configuration-unread");
    states(second.path(), OF_ITS_OWN);
    let stating = Some("[core]\n\texcludesFile = main.py\n");
    let no_configuration = Some("Dear friend,\nthis is no configuration.\n");
    let own = |folder: &Folder| folder.path().join(".git");
    let led_out = [
        leads_out(&own(&moved), moved.home(), "config", None),
        leads_out(&own(&letter), letter.home(), "config", no_configuration),
        leads_out(&own(&second), second.home(), "config.worktree", stating),
        leads_out(&own(&unread), unread.home(), "config.worktree", stating),
    ];

    let by_git = listed_by_git(moved.home(), moved.path());
    let refused = [&moved, &letter, &second].map(|folder| asked(folder.path()));
    let unread = listed(unread.path());

    assert!(led_out.iter().all(Result::is_ok), "{led_out:?}");
    assert_eq!(by_git, these(["main.py"]));
    assert_eq!(
        refused,
        [
            refusal("config", REACHED),
            refusal("config", REACHED),
            refusal("config.worktree", REACHED),
        ]
    );
    assert_eq!(unread, Ok(these(["main.py"])));
}

/// The configuration that is judged is the one that the library will open, whatever layout the repository has.
///
/// Scenario: the members are four folders, each asked as a repository, and in each the configuration that the library reads for it leads, by a link, to a file outside the repository. The first is the working tree of a repository whose own folder stands apart from it, named by a `.git` file: the `config` of that folder leads out. The second is that kind of folder itself, asked by its own path, which holds no `.git` and is a repository's own: its `config` leads out. The third is a linked working tree, made before the `config` that it shares with its repository was moved outside. The fourth is a linked working tree of a repository that states that a working tree has a configuration of its own: the `config.worktree` of the linked tree's own folder leads out.
///
/// Expected behavior:
/// - each of the four links is made;
/// - the first three are each refused as unreadable, by the repository's own `config`, as reached from outside the repository;
/// - the fourth is refused so, by its own `config.worktree`.
#[test]
fn the_configuration_that_is_judged_is_the_one_that_the_library_opens_in_each_layout() {
    let one_file = Prepared::new().file("main.py", "main = 1\n");
    let named = apart("configuration-named", &one_file);
    let itself = apart("configuration-itself", &one_file);
    let shared = of_one_file("configuration-shared");
    let sharing = linked(&shared, "configuration-shared-linked");
    let fourth = of_one_file("configuration-fourth");
    states(fourth.path(), OF_ITS_OWN);
    let owning = linked(&fourth, "configuration-fourth-linked");
    let own_of = |folder: &Folder| folder.home().join("own");
    let of_the_linked = fourth
        .path()
        .join(".git/worktrees/configuration-fourth-linked");
    let stating = Some("[core]\n\texcludesFile = main.py\n");
    let led_out = [
        leads_out(&own_of(&named), named.home(), "config", None),
        leads_out(&own_of(&itself), itself.home(), "config", None),
        leads_out(&shared.path().join(".git"), shared.home(), "config", None),
        leads_out(&of_the_linked, fourth.home(), "config.worktree", stating),
    ];

    let refused = [
        asked(named.path()),
        asked(&own_of(&itself)),
        asked(sharing.path()),
        asked(owning.path()),
    ];

    assert!(led_out.iter().all(Result::is_ok), "{led_out:?}");
    assert_eq!(
        refused,
        [
            refusal("config", REACHED),
            refusal("config", REACHED),
            refusal("config", REACHED),
            refusal("config.worktree", REACHED),
        ]
    );
}

/// A configuration that is reached by a way which leaves the repository and returns is refused, whatever the link outside leads to.
///
/// Scenario: a repository holds `main.py`. Its `config` is moved to `settings` of its own folder, and a copy of it stands there as `spare`; outside the repository stands a link `hop`, to `settings`; and the repository's `config` is a link to `hop`. The repository is opened; then `hop` is made to lead to `spare`, and it is opened once more.
///
/// Expected behavior:
/// - each time, the repository is refused as unreadable, by its own `config`, as reached from outside the repository: the file at the end stands inside, and the way to it does not.
#[test]
fn a_configuration_reached_by_a_way_that_leaves_the_repository_and_returns_is_refused() {
    let folder = of_one_file("configuration-returns");
    let (home, own) = (folder.home(), folder.path().join(".git"));
    std::fs::rename(own.join("config"), own.join("settings")).expect("the file is moved");
    std::fs::copy(own.join("settings"), own.join("spare")).expect("the file is copied");
    at_home(home, &[("apart/kept", "")]).expect("the folder is made");
    let hop = home.join("apart/hop");
    symlink(own.join("settings"), &hop).expect("the link is made");
    symlink(&hop, own.join("config")).expect("the link is made");

    let before = asked(folder.path());
    std::fs::remove_file(&hop).expect("the link is removed");
    symlink(own.join("spare"), &hop).expect("the link is made");
    let after = asked(folder.path());

    assert_eq!(before, refusal("config", REACHED));
    assert_eq!(after, refusal("config", REACHED));
}

/// A configuration of which the system will not say where it stands refuses the repository by the file's name, in the system's own words.
///
/// Scenario: the members are two repositories, each of which holds `main.py`. The first's `config` is moved outside the repository, and in its place stands a link whose target climbs in and out of two folders of the repository's own folder, as many times as fill what a link may hold, and then leads to the file outside: the system follows it, and the folder's path with that target before it is longer than the system reads. The second's `config` is moved into a folder `vault` of its own folder, a link to it stands in its place, and `vault` is set to the mode `000` while the repository is asked. Beside each, the system is asked the same thing once by the test itself.
///
/// Expected behavior:
/// - the first's link is made, and the system follows it to the file outside;
/// - the folder at the mode `000` is one that the test's user cannot enter;
/// - each is refused as unreadable: the refusal opens with the repository's own `config`, and gives the words in which the system refuses the test the same: a name too long, and no permission.
#[test]
fn a_configuration_that_the_system_will_not_place_refuses_the_repository_by_the_file_s_name() {
    let limit = if cfg!(target_os = "macos") {
        1024
    } else {
        4096
    };
    let long = of_one_file("configuration-long");
    let own = long.path().join(".git");
    let home_name = long.home().file_name().expect("the home has a name");
    let ending = format!("../../{}/apart/config", home_name.to_string_lossy());
    let filled = limit - 2 - ending.len();
    let (turn, turns) = (format!("{}/../", "w".repeat(100)), filled / 104 - 1);
    let last = "v".repeat(filled - turns * 104 - 4);
    let target = format!("{}{last}/../{ending}", turn.repeat(turns));
    let made = std::fs::create_dir(own.join("w".repeat(100)))
        .and_then(|()| std::fs::create_dir(own.join(&last)))
        .and_then(|()| std::fs::create_dir_all(long.home().join("apart")))
        .and_then(|()| std::fs::rename(own.join("config"), long.home().join("apart/config")))
        .and_then(|()| symlink(&target, own.join("config")));
    let followed = std::fs::read(own.join("config")).map(|_| ());
    let too_long = std::fs::metadata(own.join(&target)).map(|_| ());
    let closed = of_one_file("configuration-closed");
    let vault = closed.path().join(".git/vault");
    std::fs::create_dir(&vault).expect("the folder is made");
    std::fs::rename(closed.path().join(".git/config"), vault.join("settings"))
        .expect("the file is moved");
    symlink("vault/settings", closed.path().join(".git/config")).expect("the link is made");

    let unplaced = asked(long.path());
    let (not_entered, behind) = {
        let _closed = Locked::at(&vault, 0o000).expect("the folder's mode is set");
        (
            std::fs::metadata(vault.join("settings")).map(|_| ()),
            asked(closed.path()),
        )
    };

    assert_eq!((made.ok(), followed.ok()), (Some(()), Some(())));
    let name_too_long = too_long.expect_err("the system reads no path that long");
    let no_permission = not_entered.expect_err("the test's user cannot enter the folder");
    assert_eq!(unplaced, refusal("config", &name_too_long.to_string()));
    assert_eq!(behind, refusal("config", &no_permission.to_string()));
}

/// A configuration inside the repository that cannot be read refuses the repository by the file's name, and gives no listing in silence.
///
/// Scenario: the members are three repositories, each of which holds `main.py`. The first's `config` is set to the mode `000` while the repository is asked. The second's `config` is replaced by a link to itself. The third's `config` is replaced by a link to `objects`, a folder of its own folder. Beside the first and the third, the test itself asks the system for the file's bytes.
///
/// Expected behavior:
/// - the first's `config` is one that the test's user cannot read;
/// - the first is refused as unreadable, by the repository's own `config`, in the words in which the system refuses the test its bytes;
/// - the second is refused so, in the judgment's own words: the way passes more links than the system follows, 32 on a Mac and 40 elsewhere;
/// - the third is refused so, in the words in which the system refuses the test the bytes of a folder.
#[test]
fn a_configuration_inside_the_repository_that_cannot_be_read_refuses_the_repository() {
    let follows = if cfg!(target_os = "macos") { 32 } else { 40 };
    let closed = of_one_file("configuration-no-read");
    let circle = of_one_file("configuration-circle");
    let folder = of_one_file("configuration-folder");
    let config = |of: &Folder| of.path().join(".git/config");
    std::fs::remove_file(config(&circle)).expect("the file is removed");
    symlink("config", config(&circle)).expect("the link is made");
    std::fs::remove_file(config(&folder)).expect("the file is removed");
    symlink("objects", config(&folder)).expect("the link is made");

    let its_config = config(&closed);
    let (not_read, without_reading) = {
        let _closed = Locked::at(&its_config, 0o000).expect("the file's mode is set");
        (std::fs::read(&its_config).map(|_| ()), asked(closed.path()))
    };
    let (in_a_circle, to_a_folder) = (asked(circle.path()), asked(folder.path()));
    let no_bytes_of_a_folder = std::fs::read(config(&folder)).map(|_| ());

    let no_permission = not_read.expect_err("the test's user cannot read the file");
    let a_folder = no_bytes_of_a_folder.expect_err("a folder has no bytes to give");
    assert_eq!(
        without_reading,
        refusal("config", &no_permission.to_string())
    );
    let passes = format!(
        "the way to it passes more than {follows} links, and the system follows no more on one path"
    );
    assert_eq!(in_a_circle, refusal("config", &passes));
    assert_eq!(to_a_folder, refusal("config", &a_folder.to_string()));
}

/// A configuration that holds no configuration is refused by the file's name, in words that hold nothing of it.
///
/// Scenario: the members are two repositories, each of which holds `main.py`. The first's `config` is overwritten with a letter. The second's `config` states that a working tree has a configuration of its own, and its `config.worktree` holds a letter.
///
/// Expected behavior:
/// - the first is refused as unreadable: the refusal opens with the repository's own `config` and says that what it holds is no configuration in git's form, in exactly those words;
/// - the second is refused so, by its own `config.worktree`.
#[test]
fn a_configuration_that_holds_no_configuration_is_refused_in_words_that_hold_nothing_of_it() {
    let letter = "Dear friend,\nthe key is under [the mat = = =\n";
    let first = of_one_file("configuration-none");
    std::fs::write(first.path().join(".git/config"), letter).expect("the file is written");
    let second = of_one_file("configuration-none-of-its-own");
    states(second.path(), OF_ITS_OWN);
    std::fs::write(second.path().join(".git/config.worktree"), letter)
        .expect("the file is written");

    let refused = [asked(first.path()), asked(second.path())];

    assert_eq!(
        refused,
        [refusal("config", NONE), refusal("config.worktree", NONE)]
    );
}

/// A configuration that the library refuses for what it states is refused in words that hold nothing of it.
///
/// Scenario: the members are two repositories, each of which holds `main.py`, and each of whose `config` is a configuration in git's form. The first's states the repository's format as version 77, which the library does not open. The second's states `seven words that name no format` as the format by which the repository names its objects.
///
/// Expected behavior:
/// - the first is refused as unreadable: the refusal names the repository by the folder that was given, and says no more than that the git library does not open it;
/// - the second is refused so, and says that its objects are named by a format whose name is no word: the words stated are not said again.
#[test]
fn a_configuration_that_the_library_refuses_for_what_it_states_holds_none_of_it_in_the_refusal() {
    let version = of_one_file("configuration-version");
    states(version.path(), "[core]\n\trepositoryformatversion = 77\n");
    let format = of_one_file("configuration-format");
    let stated = "[extensions]\n\tobjectFormat = seven words that name no format\n";
    states(format.path(), stated);
    let unreadable = |folder: &Folder, why: &str| -> Result<(), TreeError> {
        Err(TreeError::Unreadable {
            what: format!("The repository `{}`", folder.path().display()),
            why: why.to_owned(),
        })
    };

    let refused = [asked(version.path()), asked(format.path())];

    let no_word = "its objects are named by a format whose name is no word, and a repository of `sha1` alone is read";
    assert_eq!(
        refused,
        [
            unreadable(&version, "the git library does not open it"),
            unreadable(&format, no_word),
        ]
    );
}

/// A repository whose own configuration a link leads to inside it is read as git reads it.
///
/// Scenario: the members are two repositories, each of which holds `draft.bak` and `main.py`, none recorded, and states an exclude file that names `*.bak`, and each of whose `config` is then moved and replaced by a link to where it went. The first's goes to `policy/settings` of its working tree, beside the stated file, `policy/hidden`. The second's own folder stands apart from its working tree, and its `config` goes to `settings` of that folder, beside the stated file, `hidden`.
///
/// Expected behavior:
/// - the first's paths are `main.py`, `policy/hidden` and `policy/settings`, with no `draft.bak`: the configuration is read through the link, under the working tree's top;
/// - the second's one path is `main.py`: the configuration is read through the link, under the repository's own folder;
/// - each listing is the one that git itself gives as a user whose own files ignore nothing.
#[test]
fn a_repository_whose_own_configuration_a_link_leads_to_inside_it_is_read() {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n");
    let within = holding(
        "configuration-within",
        &files.clone().file("policy/hidden", "*.bak\n"),
    );
    let stating = |home: &Path, top: &Path, stated: &OsStr| {
        let words = ["config", "--local", "core.excludesFile"].map(OsStr::new);
        let _ = git(home, top, &[&words[..], &[stated]].concat());
    };
    stating(within.home(), within.path(), OsStr::new("policy/hidden"));
    let own = within.path().join(".git");
    std::fs::rename(own.join("config"), within.path().join("policy/settings"))
        .expect("the file is moved");
    symlink("../policy/settings", own.join("config")).expect("the link is made");
    let apart = apart("configuration-apart", &files);
    let own = apart.home().join("own");
    at_home(&own, &[("hidden", "*.bak\n")]).expect("the file is written");
    stating(apart.home(), apart.path(), own.join("hidden").as_os_str());
    std::fs::rename(own.join("config"), own.join("settings")).expect("the file is moved");
    symlink("settings", own.join("config")).expect("the link is made");

    let (under_the_top, under_its_own) = (listed(within.path()), listed(apart.path()));

    assert_eq!(
        under_the_top,
        Ok(these(["main.py", "policy/hidden", "policy/settings"]))
    );
    assert_eq!(under_its_own, Ok(these(["main.py"])));
    assert_eq!(
        under_the_top,
        Ok(listed_by_git(within.home(), within.path()))
    );
    assert_eq!(under_its_own, Ok(listed_by_git(apart.home(), apart.path())));
}
