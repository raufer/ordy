// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exclude file that a repository's own configuration states: read as
//! git reads it where it stands inside the repository, under the working
//! tree's top or under the repository's own folder, and before the
//! repository's own `info/exclude`; not read, and refusing nothing, where
//! it is stated outside the repository, however the path is written; and
//! nothing that the configuration includes is read. A path that a link
//! leads out of the repository is read all the same.

use std::ffi::OsStr;

use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, git, listed_by_git, repository};
use crate::home::{at_home, listed};
use crate::room::room;

/// Returns a repository named `name`, with a home beside it, that holds
/// `files`, none recorded, and whose own files ignore nothing.
fn holding(name: &str, files: &Prepared) -> Folder {
    let folder = Folder::fresh(room(), name);
    repository(folder.home(), folder.path());
    add(folder.home(), files, folder.path());
    folder
}

/// Returns `paths` as a listing gives them.
fn these<const N: usize>(paths: [&str; N]) -> Vec<Vec<u8>> {
    paths.map(|path| path.as_bytes().to_vec()).to_vec()
}

/// An exclude file that the repository's own configuration states inside the working tree is read as git reads it, however its path is written, and before the repository's own `info/exclude`.
///
/// Scenario: a repository holds `scratch.tmp`, `kept.tmp` and `tools/ignore`, which names `*.tmp`, none recorded, and its own `info/exclude` names `!kept.tmp`. The members are three ways of writing that file's path, each stated in turn as `core.excludesFile` by the repository's own configuration: `tools/ignore`, from the top; its whole path; and `tools/../tools/./ignore`, which names it once its `.` and `..` are resolved.
///
/// Expected behavior:
/// - under each, the tree's paths are `kept.tmp`, which the repository's own `info/exclude` takes back, and `tools/ignore`, with no `scratch.tmp`;
/// - under each, they are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn a_stated_exclude_file_inside_the_working_tree_is_read_as_git_reads_it() {
    let files = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("kept.tmp", "kept\n")
        .file("tools/ignore", "*.tmp\n");
    let folder = holding("stated-inside", &files);
    let (home, top) = (folder.home(), folder.path());
    std::fs::write(top.join(".git/info/exclude"), "!kept.tmp\n").expect("the file is written");
    let whole = top.join("tools/ignore");
    let whole = whole.to_str().expect("the room's path is text");

    for stated in ["tools/ignore", whole, "tools/../tools/./ignore"] {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let by_the_adapter = listed(top);

        assert_eq!(
            by_the_adapter,
            Ok(these(["kept.tmp", "tools/ignore"])),
            "{stated}"
        );
        assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)), "{stated}");
    }
}

/// An exclude file that the repository's own configuration states inside the repository's own folder is read, where that folder stands outside the working tree.
///
/// Scenario: a repository is made whose own folder stands apart from its working tree, which holds a `.git` file that names it. A file of that folder names `*.tmp`, and the repository's own configuration states it as `core.excludesFile` by its whole path; `scratch.tmp` and `kept.py` are made, unrecorded.
///
/// Expected behavior:
/// - the tree's one path is `kept.py`, with no `scratch.tmp`;
/// - it is what git itself lists as a user whose own files ignore nothing.
#[test]
fn a_stated_exclude_file_inside_the_repository_s_own_folder_is_read() {
    let folder = Folder::fresh(room(), "stated-own");
    let (home, top) = (folder.home(), folder.path());
    let own = home.join("own");
    let rules = own.join("rules");
    let made = ["init", "--quiet", "--separate-git-dir"].map(OsStr::new);
    let _ = git(home, top, &[&made[..], &[own.as_os_str()]].concat());
    std::fs::write(&rules, "*.tmp\n").expect("the file is written");
    let stating = ["config", "--local", "core.excludesFile"].map(OsStr::new);
    let _ = git(home, top, &[&stating[..], &[rules.as_os_str()]].concat());
    let files = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("kept.py", "kept = True\n");
    add(home, &files, top);

    let by_the_adapter = listed(top);

    assert_eq!(by_the_adapter, Ok(these(["kept.py"])));
    assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)));
}

/// An exclude file that the repository's own configuration states outside the repository is not read, however its path is written, and refuses nothing.
///
/// Scenario: a repository holds `kept.py` and `scratch.tmp`, none recorded, and three files that each name `*.tmp`, under folders of the working tree named `~`, `~root` and `%(prefix)`. Outside the repository, a file `ignore` of the home and a file `rules` beside it each name `*.tmp`. The members are five paths, each stated in turn as `core.excludesFile` by the repository's own configuration: `~/ignore`, which git reads under the home of whoever asks; the whole path of `rules`; a path from the top that leaves the repository by `..` and names `rules`; `~root/ignore`, under the home of a user by name; and `%(prefix)/ignore`, under the folder of a git program. Under the first three, git lists the working tree as the user of that home.
///
/// Expected behavior:
/// - under each, the repository is opened, and the tree's paths are all five files, `scratch.tmp` among them: no stated file is read, and no file of the working tree is taken for one;
/// - under each of the first three, git itself lists no `scratch.tmp`: the stated file is one that git reads.
#[test]
fn a_stated_exclude_file_outside_the_repository_is_not_read_and_refuses_nothing() {
    let files = ["kept.py", "scratch.tmp"]
        .iter()
        .fold(Prepared::new(), |files, path| files.file(path, "x = 1\n"));
    let files = ["~/ignore", "~root/ignore", "%(prefix)/ignore"]
        .iter()
        .fold(files, |files, path| files.file(path, "*.tmp\n"));
    let folder = holding("stated-outside", &files);
    let (home, top) = (folder.home(), folder.path());
    at_home(home, &[("ignore", "*.tmp\n"), ("beside/rules", "*.tmp\n")])
        .expect("the files are written");
    let whole = home.join("beside/rules");
    let whole = whole.to_str().expect("the room's path is text");
    let read_by_git = ["~/ignore", whole, "../stated-outside.home/beside/rules"];
    let all = [
        "%(prefix)/ignore",
        "kept.py",
        "scratch.tmp",
        "~/ignore",
        "~root/ignore",
    ];
    let without_the_scratch = ["%(prefix)/ignore", "kept.py", "~/ignore", "~root/ignore"];

    for stated in read_by_git
        .into_iter()
        .chain(["~root/ignore", "%(prefix)/ignore"])
    {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let by_the_adapter = listed(top);

        assert_eq!(by_the_adapter, Ok(these(all)), "{stated}");
        if read_by_git.contains(&stated) {
            assert_eq!(
                listed_by_git(home, top),
                these(without_the_scratch),
                "{stated}"
            );
        }
    }
}

/// Nothing that the repository's own configuration includes is read, a file outside the repository or one inside it.
///
/// Scenario: a repository holds `scratch.tmp` and `tools/ignore`, which names `*.tmp`, none recorded. Two files state `tools/ignore` as `core.excludesFile`: one outside the repository, and one in the repository's own folder. The members are those two files, each named in turn by its whole path as `include.path` of the repository's own configuration, which states no exclude file itself.
///
/// Expected behavior:
/// - under each, git itself lists `tools/ignore` alone: the include is one that git follows;
/// - under each, the tree's paths are `scratch.tmp` and `tools/ignore`, as if the include were not there.
#[test]
fn nothing_that_the_repository_s_own_configuration_includes_is_read() {
    let files = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("tools/ignore", "*.tmp\n");
    let folder = holding("stated-included", &files);
    let (home, top) = (folder.home(), folder.path());
    let stating = "[core]\n\texcludesFile = tools/ignore\n";
    at_home(home, &[("beside/more", stating)]).expect("the file is written");
    std::fs::write(top.join(".git/more"), stating).expect("the file is written");

    for included in [home.join("beside/more"), top.join(".git/more")] {
        let included = included.to_str().expect("the room's path is text");
        let _ = git(home, top, &["config", "--local", "include.path", included]);

        let by_the_adapter = listed(top);

        assert_eq!(
            listed_by_git(home, top),
            these(["tools/ignore"]),
            "{included}"
        );
        assert_eq!(
            by_the_adapter,
            Ok(these(["scratch.tmp", "tools/ignore"])),
            "{included}"
        );
    }
}

/// An exclude file that the repository's own configuration states as empty, or that is not there, ignores nothing.
///
/// Scenario: a repository holds `scratch.tmp`, not recorded. The members are two values, each stated in turn as `core.excludesFile` by the repository's own configuration: the empty one, and `tools/not-there`, a path inside the working tree at which nothing stands.
///
/// Expected behavior:
/// - under each, the repository is opened, and the tree's one path is `scratch.tmp`;
/// - under each, it is what git itself lists as a user whose own files ignore nothing.
#[test]
fn an_exclude_file_stated_as_empty_or_that_is_not_there_ignores_nothing() {
    let files = Prepared::new().file("scratch.tmp", "scratch\n");
    let folder = holding("stated-nothing", &files);
    let (home, top) = (folder.home(), folder.path());

    for stated in ["", "tools/not-there"] {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let by_the_adapter = listed(top);

        assert_eq!(by_the_adapter, Ok(these(["scratch.tmp"])), "{stated}");
        assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)), "{stated}");
    }
}

/// A stated path inside the working tree that a link leads out of the repository is read all the same: the path is judged as it is written.
///
/// Scenario: a repository holds `scratch.tmp`, not recorded, and a link `tools/out` to a folder outside the repository, in which a file `rules` names `*.tmp`. The repository's own configuration states `tools/out/rules` as `core.excludesFile`.
///
/// Expected behavior:
/// - the tree's one path is the link `tools/out`, with no `scratch.tmp`: the file beyond the link is read;
/// - it is what git itself lists as a user whose own files ignore nothing.
#[test]
fn a_stated_path_that_a_link_leads_out_of_the_repository_is_read_all_the_same() {
    let folder = Folder::fresh(room(), "stated-link");
    let (home, top) = (folder.home(), folder.path());
    at_home(home, &[("beside/rules", "*.tmp\n")]).expect("the file is written");
    let beside = home.join("beside");
    let beside = beside.to_str().expect("the room's path is text");
    let files = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .link("tools/out", beside);
    repository(home, top);
    add(home, &files, top);
    let stated = ["config", "--local", "core.excludesFile", "tools/out/rules"];
    let _ = git(home, top, &stated);

    let by_the_adapter = listed(top);

    assert_eq!(by_the_adapter, Ok(these(["tools/out"])));
    assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)));
}
