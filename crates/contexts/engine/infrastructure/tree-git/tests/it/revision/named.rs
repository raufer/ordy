// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a name is read to its revision: through annotated tags, and as the
//! history holds each object, whatever replacements the repository keeps.

use ports::{Revision, Revisions, Tree, TreePath};
use ports_suite::tree::{Folder, Prepared};

use crate::git::{checkout, commit, git};
use crate::room::{opened, room};

/// Returns what `git` says in `folder`, as text with no line end.
fn said(folder: &Folder, words: &[&str]) -> String {
    String::from_utf8_lossy(&git(folder.home(), folder.path(), words))
        .trim()
        .to_owned()
}

/// An annotated tag, and a tag of that tag, each name the revision that they tag.
///
/// Scenario: the suite's base is recorded and tagged `v1` by an annotated tag, and `v1` is tagged `v2` by another; the trees at `v1`, `v2` and `HEAD` are asked.
///
/// Expected behavior:
/// - each of the three is the revision that `HEAD` names, by the history's own id;
/// - each holds its files under the id of the revision's tree.
#[test]
fn an_annotated_tag_and_a_tag_of_a_tag_name_the_revision_that_they_tag() {
    let folder = checkout(room(), "revision-tags", &Prepared::base());
    let _ = said(&folder, &["tag", "-a", "v1", "-m", "first"]);
    let _ = said(
        &folder,
        &[
            "-c",
            "advice.nestedTag=false",
            "tag",
            "-a",
            "v2",
            "v1",
            "-m",
            "of the first",
        ],
    );
    let head = said(&folder, &["rev-parse", "HEAD"]);
    let files = said(&folder, &["rev-parse", "HEAD^{tree}"]);

    let repository = opened(&folder).expect("the folder is a repository");

    for name in ["v1", "v2", "HEAD"] {
        let tree = repository
            .tree(name)
            .unwrap_or_else(|refused| panic!("{name}: {refused}"));
        assert_eq!(tree.revision(), Revision::Fixed(head.clone()), "{name}");
        assert_eq!(tree.files_id(), Some(files.clone()), "{name}");
    }
}

/// A replacement that the repository keeps, of a revision or of a file's bytes, is not followed: each object is read as the history holds it.
///
/// Scenario: `a.py` is recorded as `a = 1`, then recorded again as `a = 2`; the first revision is replaced by the second with `git replace`, and the first revision's `a.py` by an object of other bytes, `a = 3`; the tree at `HEAD~1` is asked for its files' id and the bytes of `a.py`.
///
/// Expected behavior:
/// - the tree is the first revision, by its own id, and holds its files under the id of the first revision's own tree, as git gives it with no replacement;
/// - `a.py` gives `a = 1`, the bytes that the history recorded.
#[test]
fn a_replacement_of_a_revision_or_of_a_file_s_bytes_is_not_followed() {
    let folder = checkout(
        room(),
        "revision-replaced",
        &Prepared::new().file("a.py", "a = 1\n"),
    );
    let first = said(&folder, &["rev-parse", "HEAD"]);
    let files = said(&folder, &["rev-parse", "HEAD^{tree}"]);
    let bytes = said(&folder, &["rev-parse", "HEAD:a.py"]);
    std::fs::write(folder.path().join("a.py"), "a = 2\n").unwrap();
    let second = commit(folder.home(), folder.path(), "a changed");
    std::fs::write(folder.path().join("other"), "a = 3\n").unwrap();
    let other = said(&folder, &["hash-object", "-w", "other"]);
    let _ = said(&folder, &["replace", &first, &second]);
    let _ = said(&folder, &["replace", &bytes, &other]);

    let tree = opened(&folder)
        .expect("the folder is a repository")
        .tree("HEAD~1")
        .expect("the first revision is held");

    assert_eq!(tree.revision(), Revision::Fixed(first));
    assert_eq!(tree.files_id(), Some(files));
    assert_eq!(
        tree.bytes(&TreePath::new("a.py").unwrap()),
        Ok(b"a = 1\n".to_vec())
    );
}
