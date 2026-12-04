// SPDX-License-Identifier: MIT OR Apache-2.0
//! What decides the listing beside a folder's names, changed after a
//! memory was kept, none of which moves a folder's stamp: a nested
//! repository made, the exclude rules, the index, the repository's own
//! settings, and the text of a file that holds a link. Each is read anew
//! at every listing.

use std::ffi::OsStr;
use std::io::Write as _;
use std::path::Path;

use ports_suite::tree::Folder;

use super::given::{LATER, Outcome, kept, outcome, shape};
use crate::git::{checkout, git, nested, states};
use crate::room::room;

/// A change made to a repository, given its folder and its home.
type Change = fn(&Path, &Path) -> std::io::Result<()>;

/// Writes `text` over the file at `place` in place: the same file, so that
/// no folder's stamp moves.
fn rewritten(place: &Path, text: &str) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(place)?;
    file.write_all(text.as_bytes())
}

/// Returns, for the repository `folder`, whose memory is kept and which
/// `change` then changes, whether the tree given the memory lists as a
/// tree given none and as git, and whether it keeps a memory anew.
fn after(folder: &Folder, change: Change) -> Option<Outcome> {
    let memory = kept(folder, LATER)?;
    change(folder.path(), folder.home()).ok()?;
    outcome(folder, &memory, LATER).ok()
}

/// What decides the listing beside a folder's names, changed after a memory was kept, is read anew.
///
/// Scenario: on fresh checkouts of the shape, with an untracked `pkg/scratch.txt` and an ignored `pkg/x.log`, each with its memory kept: a nested repository is made in `pkg/sub/inner`; `.gitignore` is rewritten in place to ignore `scratch.txt`; the repository's `info/exclude` is made to ignore it; `pkg/x.log` is added to the index by force; `pkg/a.py` is taken out of the index; and the repository's own configuration states `core.ignorecase = true`. Each tree is then given the memory.
///
/// Expected behavior:
/// - after each change, the tree lists as a tree given none and as git;
/// - the nested repository moves a folder's names, so that tree keeps a memory anew; none of the others keeps one.
#[test]
fn what_decides_the_listing_beside_the_names_is_read_anew() {
    let cases: [(&str, Change, bool); 6] = [
        (
            "nested",
            |top, home| {
                std::fs::create_dir(top.join("pkg/sub/inner"))?;
                nested(home, &top.join("pkg/sub/inner"));
                Ok(())
            },
            true,
        ),
        (
            "ignore",
            |top, _| rewritten(&top.join(".gitignore"), "*.log\nscratch.txt\n"),
            false,
        ),
        (
            "exclude",
            |top, _| std::fs::write(top.join(".git/info/exclude"), "scratch.txt\n"),
            false,
        ),
        (
            "forced",
            |top, home| {
                let _ = git(home, top, &["add", "--force", "pkg/x.log"]);
                Ok(())
            },
            false,
        ),
        (
            "uncached",
            |top, home| {
                let _ = git(home, top, &["rm", "--quiet", "--cached", "pkg/a.py"]);
                Ok(())
            },
            false,
        ),
        (
            "ignorecase",
            |top, _| {
                states(top, "[core]\n\tignorecase = true\n");
                Ok(())
            },
            false,
        ),
    ];

    let outcomes: Vec<(&str, Option<Outcome>, bool)> = cases
        .iter()
        .map(|(name, change, moves)| {
            let folder = checkout(room(), &format!("memory-rules-{name}"), &shape());
            let extra = std::fs::write(folder.path().join("pkg/scratch.txt"), "")
                .and_then(|()| std::fs::write(folder.path().join("pkg/x.log"), "log\n"));
            (
                *name,
                extra.ok().and_then(|()| after(&folder, *change)),
                *moves,
            )
        })
        .collect();

    for (name, outcome, moves) in outcomes {
        let expected = Outcome {
            as_fresh: true,
            as_git: true,
            kept: moves,
        };
        assert_eq!(outcome, Some(expected), "{name}");
    }
}

/// The text of a file that holds a link, rewritten in place after a memory was kept, is read anew.
///
/// Scenario: the shape, recorded, is cloned by git with `core.symlinks = false` stated for the clone, so that the link `pkg/l` stands as a plain file holding its text; its memory is kept; the file is rewritten in place to hold `sub/b.py`; the tree is given the memory.
///
/// Expected behavior:
/// - the tree lists as a tree given none and as git, `pkg/l` a link to `sub/b.py`, and keeps no memory anew.
#[test]
fn the_text_of_a_file_that_holds_a_link_is_read_anew() {
    let with_links = checkout(room(), "memory-text-with", &shape());
    let folder = Folder::fresh(room(), "memory-text-without");
    let cloning = ["clone", "--quiet", "--config", "core.symlinks=false"].map(OsStr::new);
    let places = [with_links.path().as_os_str(), folder.path().as_os_str()];
    let _ = git(folder.home(), room(), &[&cloning[..], &places[..]].concat());

    let outcome = after(&folder, |top, _| rewritten(&top.join("pkg/l"), "sub/b.py"));
    let target = crate::home::held(folder.path()).ok().and_then(|held| {
        held.into_iter()
            .find(|(path, _)| path == "pkg/l")
            .map(|(_, stands)| stands)
    });

    assert_eq!(
        outcome,
        Some(Outcome {
            as_fresh: true,
            as_git: true,
            kept: false
        })
    );
    assert_eq!(target, Some(ports::Stands::Link(b"sub/b.py".to_vec())));
}

/// A folder that lists a `.git` is read and judged at every run, a nested repository among them.
///
/// Scenario: on a fresh checkout of the shape, a nested repository is made in `pkg/inner`; the memory is kept; a tree is given it.
///
/// Expected behavior:
/// - the tree lists as a tree given none and as git, `pkg/inner` a nested tree, and keeps no memory anew: the folders read again hold the stamps kept.
#[test]
fn a_nested_repository_is_judged_anew_at_every_run() {
    let folder = checkout(room(), "memory-rules-inner", &shape());
    std::fs::create_dir(folder.path().join("pkg/inner")).unwrap();
    nested(folder.home(), &folder.path().join("pkg/inner"));
    let memory = kept(&folder, LATER).unwrap();

    let listed = outcome(&folder, &memory, LATER).unwrap();
    let inner = crate::home::held(folder.path()).ok().and_then(|held| {
        held.into_iter()
            .find(|(path, _)| path == "pkg/inner")
            .map(|(_, stands)| stands)
    });

    let expected = Outcome {
        as_fresh: true,
        as_git: true,
        kept: false,
    };
    assert_eq!(listed, expected);
    assert_eq!(inner, Some(ports::Stands::Nested));
}
