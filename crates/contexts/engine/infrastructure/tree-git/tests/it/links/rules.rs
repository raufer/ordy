// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder's file of exclude rules that the index holds as a link: it
//! states no rules, where a link stands there and where a plain file
//! holds the link's text, in a folder beneath the top and in the top
//! itself.

use ports_suite::tree::Prepared;

use crate::git::{checkout, listed_by_git};
use crate::home::{held, these};
use crate::links::made::{file, link, without_links};
use crate::room::room;

/// A folder's `.gitignore` that the index holds as a link states no rules where a plain file holds the link's text, as it states none where the link stands: one repository hides the same untracked paths on both systems.
///
/// Scenario: a repository records `pkg/mod.py` and a link `pkg/.gitignore` whose target is written `local.cfg`, which read as a rule would name a file `local.cfg`. Git clones it into a second folder with `core.symlinks = false` stated for the clone, so that `pkg/.gitignore` is there a plain file that holds `local.cfg`. An untracked file `pkg/local.cfg` is then written in both checkouts. Both working trees are listed, and git lists both, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the first working tree holds the link `pkg/.gitignore` to `local.cfg` and the files `pkg/local.cfg` and `pkg/mod.py`;
/// - the second working tree holds the same entries: the file's text is read as no rule;
/// - git lists the three paths where the link stands, and leaves `pkg/local.cfg` out where the plain file stands, whose text it reads as a rule there.
#[test]
fn a_rules_file_that_is_a_link_s_text_states_no_rules() {
    let recorded = Prepared::new()
        .file("pkg/mod.py", "mod = 1\n")
        .link("pkg/.gitignore", "local.cfg");
    let with_links = checkout(room(), "links-rules-with", &recorded);
    let without = without_links(&with_links, "links-rules-without");
    for top in [with_links.path(), without.path()] {
        std::fs::write(top.join("pkg/local.cfg"), "local = 1\n").expect("the file is written");
    }

    let (first, second) = (held(with_links.path()), held(without.path()));
    let by_git_with = listed_by_git(with_links.home(), with_links.path());
    let by_git_without = listed_by_git(without.home(), without.path());

    let entries = vec![
        link("pkg/.gitignore", "local.cfg"),
        file("pkg/local.cfg"),
        file("pkg/mod.py"),
    ];
    assert_eq!(first, Ok(entries.clone()));
    assert_eq!(second, Ok(entries));
    assert_eq!(
        by_git_with,
        these(["pkg/.gitignore", "pkg/local.cfg", "pkg/mod.py"])
    );
    assert_eq!(by_git_without, these(["pkg/.gitignore", "pkg/mod.py"]));
}

/// The `.gitignore` of the top folder, which stands under no folder's name, states no rules either where a plain file holds the text of the link that the index holds there.
///
/// Scenario: a repository records `app.py` and, at its top, a link `.gitignore` whose target is written `draft.cfg`. Git clones it into a second folder with `core.symlinks = false` stated for the clone. An untracked file `draft.cfg` is then written at the top of both checkouts. Both working trees are listed, and git lists both, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each working tree holds the link `.gitignore` to `draft.cfg` and the files `app.py` and `draft.cfg`;
/// - git lists the three paths where the link stands, and leaves `draft.cfg` out where the plain file stands.
#[test]
fn a_link_s_text_that_stands_as_the_top_folder_s_rules_states_no_rules() {
    let recorded = Prepared::new()
        .file("app.py", "app = 1\n")
        .link(".gitignore", "draft.cfg");
    let with_links = checkout(room(), "links-rules-top-with", &recorded);
    let without = without_links(&with_links, "links-rules-top-without");
    for top in [with_links.path(), without.path()] {
        std::fs::write(top.join("draft.cfg"), "draft = 1\n").expect("the file is written");
    }

    let (first, second) = (held(with_links.path()), held(without.path()));
    let by_git_with = listed_by_git(with_links.home(), with_links.path());
    let by_git_without = listed_by_git(without.home(), without.path());

    let entries = vec![
        link(".gitignore", "draft.cfg"),
        file("app.py"),
        file("draft.cfg"),
    ];
    assert_eq!(first, Ok(entries.clone()));
    assert_eq!(second, Ok(entries));
    assert_eq!(by_git_with, these([".gitignore", "app.py", "draft.cfg"]));
    assert_eq!(by_git_without, these([".gitignore", "app.py"]));
}
