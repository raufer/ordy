// SPDX-License-Identifier: MIT OR Apache-2.0
//! How every repository is opened: what its own configuration states is
//! honoured whoever owns the folders, and a program that it names is
//! never started.

use std::os::unix::fs::PermissionsExt as _;
use std::process::Command;

use ordy_tree_git::Repository;
use ports::{Tree, TreeError, TreePath};
use ports_suite::tree::Prepared;

use crate::git::{checkout, states};
use crate::home::{at_home, paths, these};
use crate::room::{holding, room};

/// A repository that states a working tree which another user owns is refused as one that states any other folder is, by the file that states it.
///
/// Scenario: a repository that holds `main.py` states the system's root as its working tree, in its own configuration: a folder that the user who runs the tests does not own, unless the tests run as the system's own user. The library, left to decide by who owns what, passes such a statement over and opens the folder asked. The repository is opened by its top.
///
/// Expected behavior:
/// - the folder is refused as unreadable, by the repository at the folder asked, whose own `config` states a working tree elsewhere, and the refusal does not give the folder stated as a top.
#[test]
fn a_repository_that_states_a_working_tree_of_another_user_s_is_refused_by_the_file_that_states_it()
{
    let folder = holding(
        "own-trust-root",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    states(folder.path(), "[core]\n\tworktree = /\n");

    let opened = Repository::open(folder.path()).map(|_| ());

    assert_eq!(
        opened,
        Err(TreeError::Unreadable {
            what: format!("The repository `{}`", folder.path().display()),
            why: "its own `config` states a working tree elsewhere, and a repository is read at the top of its working tree alone".to_owned(),
        })
    );
}

/// The keys of a configuration by which git starts a program, each with
/// `{program}` where the program's path goes.
const STARTING: &str = "[core]\n\tfsmonitor = {program}\n\thooksPath = {hooks}\n\teditor = {program}\n\tpager = {program}\n\tsshCommand = {program}\n\taskPass = {program}\n\tgitProxy = {program}\n\talternateRefsCommand = {program}\n[filter \"mark\"]\n\tclean = {program}\n\tsmudge = {program}\n\tprocess = {program}\n\trequired = true\n[diff]\n\texternal = {program}\n[diff \"mark\"]\n\ttextconv = {program}\n\tcommand = {program}\n[merge \"mark\"]\n\tdriver = {program}\n[credential]\n\thelper = {program}\n[gpg]\n\tprogram = {program}\n[gpg \"ssh\"]\n\tdefaultKeyCommand = {program}\n[sequence]\n\teditor = {program}\n[uploadpack]\n\tpackObjectsHook = {program}\n[alias]\n\tmark = !{program}\n";

/// A configuration that names a program for each key by which git starts one starts none.
///
/// Scenario: a repository records `main.py` and a `.gitattributes` that gives every file the filter and the diff and merge drivers named `mark`, and holds an untracked `new.py`. After its last run of git, its own configuration is given one script for each key by which git starts a program: the file-system monitor, the editors, the pager, the SSH command, the program that asks for a password, the proxy, the command that lists alternate refs, the filter's three commands, the external diff, the driver's text converter and command, the merge driver, the credential helper, the two signing programs, the hook of an upload, an alias, and a folder of hooks that holds the script under the names of four hooks. The script writes a file `started` in the repository's home. It is first run by hand and its file removed; then the repository is opened, its working tree listed, and the token and the bytes of each file asked.
///
/// Expected behavior:
/// - run by hand, the script writes its file;
/// - the working tree lists its three files;
/// - a token is given for each of them;
/// - the bytes of `main.py` are those on disk;
/// - no file `started` stands after that.
#[test]
fn a_configuration_that_names_a_program_for_each_key_that_starts_one_starts_none() {
    let recorded = Prepared::new()
        .file(".gitattributes", "* filter=mark diff=mark merge=mark\n")
        .file("main.py", "main = 1\n");
    let folder = checkout(room(), "own-trust-programs", &recorded);
    let (home, top) = (folder.home(), folder.path());
    std::fs::write(top.join("new.py"), "new = 1\n").expect("the file is written");
    let (started, program) = (home.join("started"), home.join("program"));
    let script = format!("#!/bin/sh\n: > '{}'\n", started.display());
    let hooks = [
        "post-index-change",
        "fsmonitor-watchman",
        "pre-commit",
        "post-checkout",
    ];
    at_home(
        &home.join("hooks"),
        &hooks.map(|hook| (hook, script.as_str())),
    )
    .expect("the hooks are written");
    std::fs::write(&program, &script).expect("the script is written");
    let runs = std::fs::Permissions::from_mode(0o755);
    for hook in hooks {
        std::fs::set_permissions(home.join("hooks").join(hook), runs.clone())
            .expect("the hook may be run");
    }
    std::fs::set_permissions(&program, runs).expect("the script may be run");
    let by_hand = Command::new(&program).status().map(|ended| ended.success());
    let written_by_hand = started.exists();
    std::fs::remove_file(&started).expect("the file is removed");
    let settings = STARTING
        .replace("{program}", &program.display().to_string())
        .replace("{hooks}", &home.join("hooks").display().to_string());
    states(top, &settings);

    let tree = Repository::open(top)
        .and_then(|repository| repository.working_tree())
        .expect("the repository has a working tree");
    let listed = paths(&tree);
    let asked = these([".gitattributes", "main.py", "new.py"])
        .into_iter()
        .map(TreePath::new)
        .collect::<Result<Vec<_>, _>>()
        .expect("each is a path of a tree");
    let tokens = tree.tokens(&asked).map(|tokens| tokens.len());
    let main = TreePath::new(b"main.py".to_vec()).expect("it is a path of a tree");
    let bytes = tree.bytes(&main);

    assert_eq!((by_hand.ok(), written_by_hand), (Some(true), true));
    assert_eq!(listed, Ok(these([".gitattributes", "main.py", "new.py"])));
    assert_eq!(tokens, Ok(3));
    assert_eq!(bytes, Ok(b"main = 1\n".to_vec()));
    assert!(!started.exists(), "a program was started");
}
