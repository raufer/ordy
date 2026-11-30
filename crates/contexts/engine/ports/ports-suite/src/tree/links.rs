// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check of a tree's listing read through its links, with the tree
//! that every adapter is given for it and that tree's reading written
//! out by hand. The check panics where the tree fails it, and its doc
//! lists what it checks, which a test that calls it lists as its
//! outcomes. The tree stands apart from the two of `prepared.rs`, so
//! that no other check prepares its links.

use ports::{Entry, LeftOut, NotThrough, Stands, Tree, TreePath, read_through};

use super::asked::{listed, path};
use super::prepared::{Placed, Prepared};

/// Holds what a prepared tree gives once it is read through its links,
/// written out by hand: what a check holds an adapter's listing to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThroughLinks {
    /// Each file that stands, with the path of the file whose bytes it
    /// holds, in the order of the paths.
    pub files: Vec<(TreePath, TreePath)>,
    /// Each nested tree, in the order of the paths.
    pub nested: Vec<TreePath>,
    /// Each link that is left out at a path, with why, in the order of
    /// the paths.
    pub left_out: Vec<LeftOut>,
    /// Whether the reading is cut at the bound.
    pub cut: bool,
}

/// The files of [`Prepared::linked`] at paths through a link, each with
/// the path of the file whose bytes it holds.
const THROUGH: [(&str, &str); 15] = [
    ("links/accent.py", "lib/caf\u{e9}.py"),
    ("links/again/caf\u{e9}.py", "lib/caf\u{e9}.py"),
    ("links/again/core.py", "lib/core.py"),
    ("links/again/sub/deep.py", "lib/sub/deep.py"),
    ("links/dotted.py", "lib/core.py"),
    ("links/doubled.py", "lib/core.py"),
    ("links/file.py", "lib/core.py"),
    ("links/folder/caf\u{e9}.py", "lib/caf\u{e9}.py"),
    ("links/folder/core.py", "lib/core.py"),
    ("links/folder/sub/deep.py", "lib/sub/deep.py"),
    ("links/long.py", "lib/core.py"),
    ("links/slash/deep.py", "lib/sub/deep.py"),
    ("links/through.py", "lib/sub/deep.py"),
    ("ring/east/to_west/w.py", "ring/west/w.py"),
    ("ring/west/to_east/e.py", "ring/east/e.py"),
];

/// The links that [`Prepared::linked`] leaves out, each at a path and
/// with why.
const LEFT: [(&str, NotThrough); 22] = [
    ("links/backslash.py", NotThrough::Nothing),
    ("links/bytes.py", NotThrough::Nothing),
    ("links/climb", NotThrough::Outside),
    ("links/decomposed.py", NotThrough::Nothing),
    ("links/fileslash.py", NotThrough::Nothing),
    ("links/gone.py", NotThrough::Nothing),
    ("links/led.py", NotThrough::Nothing),
    ("links/lined.py", NotThrough::Nothing),
    ("links/one", NotThrough::Loop),
    ("links/othercase.py", NotThrough::Nothing),
    ("links/own", NotThrough::Loop),
    ("links/percent.py", NotThrough::Nothing),
    ("links/rooted", NotThrough::Outside),
    ("links/spaced.py", NotThrough::Nothing),
    ("links/struck.py", NotThrough::Nothing),
    ("links/tabbed.py", NotThrough::Nothing),
    ("links/two", NotThrough::Loop),
    ("links/under.py", NotThrough::Outside),
    ("links/up", NotThrough::Loop),
    ("links/vendored", NotThrough::Outside),
    ("ring/east/to_west/to_east", NotThrough::Loop),
    ("ring/west/to_east/to_west", NotThrough::Loop),
];

impl Prepared {
    /// Returns the tree that every adapter is given for the check of its
    /// links: six files, one nested tree and thirty-one links, one of
    /// each kind that a reading through links meets, and one for each
    /// way in which an adapter of a disk may give a target otherwise than
    /// the link holds it.
    ///
    /// The files are `app/main.py`, `lib/core.py`, `lib/café.py`, named
    /// with a composed letter, `lib/sub/deep.py`, `ring/east/e.py` and
    /// `ring/west/w.py`, and the nested tree is `vendor/kept`. Of the
    /// links in `links`: `file.py` leads to a file, `folder` to the
    /// folder `lib`, `again` to the link `folder`, `through.py` through
    /// that link to a file, and `slash`, whose target ends in `/`, to the
    /// folder `lib/sub`. Five hold a target that a careless adapter
    /// would give otherwise than the link holds it: `accent.py` names
    /// `lib/café.py` by the composed letter, as text, and leads to it;
    /// `backslash.py` writes `\` between its parts, and so one name that
    /// the tree does not hold; `spaced.py` ends in a space, which is a
    /// byte of its last name; `dotted.py` opens with `./` and leads
    /// through the link `file.py`; and `doubled.py` writes `//` twice and
    /// leads to `lib/core.py`. `fileslash.py` writes a `/` after a file;
    /// `gone.py` names a file that is not there; `othercase.py` names
    /// `lib` in another case; `bytes.py` names `lib/café.py` by a byte
    /// that is no UTF-8. Seven more hold what an adapter may change in
    /// every target that it gives. `decomposed.py` names `lib/café.py`
    /// by a plain letter and a combining accent, other bytes than the
    /// file's name holds, and leads to nothing. `lined.py` ends in a line
    /// feed, which is a byte of its last name, and leads to nothing.
    /// `long.py` holds 36 bytes, eleven parts `.` before `../lib/core.py`,
    /// and leads to that file. `struck.py` names `absent`, which the tree
    /// does not hold, before a part `..`, and leads to nothing, where the
    /// target with the name and the `..` struck would lead to a file.
    /// `led.py` opens with a space, so that its first part is no `..` but
    /// a name that the tree does not hold. `tabbed.py` writes a tab at
    /// the start of its last name, and `percent.py` writes `%20` at the
    /// end of a folder's: each is a name that the tree does not hold.
    /// `climb` climbs above the top, `rooted` is
    /// written from a system's root, and `vendored` and `under.py` meet
    /// the nested tree. `up` leads to the top and `own` to its own
    /// folder; `one` and `two` lead to each other. And the two links of
    /// `ring` lead to each other's folders.
    #[must_use]
    pub fn linked() -> Self {
        Self::new()
            .file("app/main.py", "main = 1\n")
            .file("lib/caf\u{e9}.py", "accent = True\n")
            .file("lib/core.py", "core = 1\n")
            .file("lib/sub/deep.py", "deep = 1\n")
            .link("links/accent.py", "../lib/caf\u{e9}.py")
            .link("links/again", "folder")
            .link("links/backslash.py", "..\\lib\\core.py")
            .link("links/bytes.py", b"../lib/caf\xe9.py")
            .link("links/climb", "../../outside.txt")
            .link("links/decomposed.py", "../lib/cafe\u{301}.py")
            .link("links/dotted.py", "./file.py")
            .link("links/doubled.py", "..//lib//core.py")
            .link("links/file.py", "../lib/core.py")
            .link("links/fileslash.py", "../lib/core.py/")
            .link("links/folder", "../lib")
            .link("links/gone.py", "../lib/absent.py")
            .link("links/led.py", " ../lib/core.py")
            .link("links/lined.py", "../lib/core.py\n")
            .link("links/long.py", "./././././././././././../lib/core.py")
            .link("links/one", "two")
            .link("links/othercase.py", "../LIB/core.py")
            .link("links/own", ".")
            .link("links/percent.py", "../lib%20/core.py")
            .link("links/rooted", "/outside/rooted.txt")
            .link("links/slash", "../lib/sub/")
            .link("links/spaced.py", "../lib/core.py ")
            .link("links/struck.py", "../absent/../lib/core.py")
            .link("links/tabbed.py", "../lib/\tcore.py")
            .link("links/through.py", "folder/sub/deep.py")
            .link("links/two", "one")
            .link("links/under.py", "../vendor/kept/inside.py")
            .link("links/up", "..")
            .link("links/vendored", "../vendor/kept")
            .file("ring/east/e.py", "east = 1\n")
            .link("ring/east/to_west", "../west")
            .link("ring/west/to_east", "../east")
            .file("ring/west/w.py", "west = 1\n")
            .nested("vendor/kept")
    }

    /// Returns [`Prepared::linked`] read through its links, written out
    /// by hand: each of its six files at its own path; under
    /// `links/folder` and under `links/again` the three files of `lib`;
    /// `links/slash/deep.py`; a file at the path of each of the six
    /// links that lead to one; under each link of `ring` the other
    /// folder's file; the one nested tree; and the twenty-two links left
    /// out, each with why, the two of `ring` each at its path under the
    /// other. The reading is not cut at the bound.
    #[must_use]
    pub fn linked_read_through() -> ThroughLinks {
        let prepared = Self::linked();
        let own = prepared.placed().filter_map(|(at, placed)| match placed {
            Placed::File(_) => Some((path(at), path(at))),
            Placed::Link(_) | Placed::Nested => None,
        });
        let through = THROUGH
            .iter()
            .map(|(at, of)| (path(at.as_bytes()), path(of.as_bytes())));
        let mut files: Vec<(TreePath, TreePath)> = own.chain(through).collect();
        files.sort();
        let left = |(at, why): &(&str, NotThrough)| LeftOut {
            path: path(at.as_bytes()),
            why: *why,
        };
        ThroughLinks {
            files,
            nested: vec![path(b"vendor/kept")],
            left_out: LEFT.iter().map(left).collect(),
            cut: false,
        }
    }
}

/// Asserts that `tree`, which holds what `prepared` says, lists its links
/// so that its listing, read through them, is `expected`, the reading
/// written out for the prepared tree. It checks that:
///
/// - nothing is listed beneath a link;
/// - each link that the tree lists is a prepared link, listed with its
///   prepared target byte for byte: nothing resolved, tidied, trimmed or
///   written in another form;
/// - the listing is a tree's: [`read_through`] gives it a reading;
/// - that reading is the one written out: each file with the path of the
///   file whose bytes it holds, each nested tree, each link left out with
///   why, and whether it is cut at the bound;
/// - the bytes that the tree gives at the path of the file whose bytes a
///   file holds are the prepared bytes of that file.
///
/// # Panics
///
/// Where the tree fails one of these.
pub fn assert_reads_links_through<T: Tree>(tree: &T, prepared: &Prepared, expected: &ThroughLinks) {
    let entries = listed(tree);
    let links = entries
        .iter()
        .filter(|entry| matches!(entry.stands, Stands::Link(_)));
    for Entry { path: link, stands } in links {
        let beneath = [link.as_bytes(), b"/"].concat();
        let under = |entry: &&Entry| entry.path.as_bytes().starts_with(&beneath);
        assert_eq!(
            entries.iter().find(under),
            None,
            "nothing is listed beneath the link {link:?}"
        );
        let placed = prepared.placed().find(|(at, _)| *at == link.as_bytes());
        let target = placed.and_then(|(_, placed)| match placed {
            Placed::Link(target) => Some(Stands::Link(target.clone())),
            Placed::File(_) | Placed::Nested => None,
        });
        assert_eq!(
            Some(stands),
            target.as_ref(),
            "the link {link:?} is listed with its prepared target, byte for byte"
        );
    }
    let read = read_through(&entries);
    assert_eq!(read.as_ref().err(), None, "the listing is a tree's");
    let Ok(read) = read else { return };
    let files = read.files.iter();
    let read = ThroughLinks {
        files: files
            .map(|file| (file.path.clone(), file.bytes_of.clone()))
            .collect(),
        nested: read.nested,
        left_out: read.left_out,
        cut: read.cut,
    };
    assert_eq!(
        &read, expected,
        "the listing, read through its links, is the reading written out"
    );
    for (at, bytes_of) in &read.files {
        let placed = prepared.placed().find(|(of, _)| *of == bytes_of.as_bytes());
        let bytes = placed.and_then(|(_, placed)| match placed {
            Placed::File(bytes) => Some(bytes),
            Placed::Link(_) | Placed::Nested => None,
        });
        assert_eq!(
            tree.bytes(bytes_of).as_ref().ok(),
            bytes,
            "the bytes of the file at {at:?} are those of {bytes_of:?}"
        );
    }
}
