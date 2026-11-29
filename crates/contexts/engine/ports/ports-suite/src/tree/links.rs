// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check of a tree's listing with its links read through, and the
//! answer written out for each of the two trees that every adapter is
//! given. The check panics where the tree fails it, and its doc lists what
//! it checks, which a test that calls it lists as its outcomes.

use ports::{Entry, LeftOut, NotThrough, ReadThrough, Standing, Stands, Tree, read_through};

use super::asked::{listed, path};
use super::prepared::{Placed, Prepared};

/// What stands under `links/folder` in both trees: each file of `pkg`
/// that both hold.
const BOTH: [&str; 6] = [
    "__init__.py",
    "caf\u{e9}.py",
    "cafz.py",
    "kept.py",
    "twin_a.py",
    "twin_b.py",
];

/// The links that both trees leave out, each with why: `links/escape`
/// climbs above the top; `links/letter` names `pkg/café.py` by a byte
/// that is no UTF-8, and `links/othercase` the folder `pkg` in another
/// case, neither of which the tree holds; `links/nothing` names a file
/// that is not there; `links/one` and `links/two` lead to each other;
/// `links/under` and `links/vendored` meet the nested tree `vendor/kept`;
/// `links/up` leads to the top, a folder above its own; `links/whole` is
/// written from a system's root; and each of the two links of `round`
/// stands under the other, where it leads back to the folder in which
/// that one stands.
const LEFT: [(&str, NotThrough); 12] = [
    ("links/escape", NotThrough::Outside),
    ("links/letter", NotThrough::Nothing),
    ("links/nothing", NotThrough::Nothing),
    ("links/one", NotThrough::Loop),
    ("links/othercase", NotThrough::Nothing),
    ("links/two", NotThrough::Loop),
    ("links/under", NotThrough::Outside),
    ("links/up", NotThrough::Loop),
    ("links/vendored", NotThrough::Outside),
    ("links/whole", NotThrough::Outside),
    ("round/left/to_right/to_left", NotThrough::Loop),
    ("round/right/to_left/to_right", NotThrough::Loop),
];

impl Prepared {
    /// Returns [`Prepared::base`] with its links read through, written
    /// out: under `links/folder` stands each of the eleven files of
    /// `pkg`; `links/more`, a link to the link `links/moving`, and that
    /// link hold the bytes of `pkg/kept.py`, and so does
    /// `links/through.py`, which leads through `links/folder`;
    /// `links/slash`, whose target ends in `/`, gives what stands under
    /// `a`; and each link of `round` gives the other folder's file.
    #[must_use]
    pub fn base_read_through() -> ReadThrough {
        let only = [
            "before.py",
            "edited.py",
            "gone.py",
            "old_empty.py",
            "old_name.py",
        ];
        let moving = [
            ("links/more", "pkg/kept.py"),
            ("links/moving", "pkg/kept.py"),
        ];
        Self::base().read_as(&only, &moving)
    }

    /// Returns [`Prepared::head`] with its links read through, written
    /// out as [`Prepared::base_read_through`] is: under `links/folder`
    /// stand the twelve files of the head's `pkg`, two of them in its
    /// folder `sub`; `links/moving` and `links/more` hold the bytes of
    /// `pkg/edited.py`; and `links/was_file.py` those of `pkg/kept.py`.
    #[must_use]
    pub fn head_read_through() -> ReadThrough {
        let only = [
            "added.py",
            "copy.py",
            "edited.py",
            "new_name.py",
            "sub/after.py",
            "sub/new_empty.py",
        ];
        let moving = [
            ("links/more", "pkg/edited.py"),
            ("links/moving", "pkg/edited.py"),
            ("links/was_file.py", "pkg/kept.py"),
        ];
        Self::head().read_as(&only, &moving)
    }

    /// Returns this tree read through: each file and each nested tree
    /// that it places, at its own path; under `links/folder`, each file
    /// of `pkg` that both trees hold and each of `only`; each of `moving`,
    /// a link's path and the path of the file whose bytes it holds; what
    /// both trees hold at the other links' paths; and the links that both
    /// leave out.
    fn read_as(&self, only: &[&str], moving: &[(&str, &str)]) -> ReadThrough {
        let standing = |at: &str, of: &str| Standing {
            path: path(at.as_bytes()),
            bytes_of: path(of.as_bytes()),
        };
        let mut files: Vec<Standing> = Vec::new();
        let mut nested = Vec::new();
        for (at, placed) in self.placed() {
            match placed {
                Placed::File(_) => files.push(Standing {
                    path: path(at),
                    bytes_of: path(at),
                }),
                Placed::Nested => nested.push(path(at)),
                Placed::Link(_) => {}
            }
        }
        for name in BOTH.iter().chain(only) {
            let (at, of) = (format!("links/folder/{name}"), format!("pkg/{name}"));
            files.push(standing(&at, &of));
        }
        files.extend(moving.iter().map(|(at, of)| standing(at, of)));
        files.push(standing("links/slash/x.py", "a/x.py"));
        files.push(standing("links/through.py", "pkg/kept.py"));
        files.push(standing("round/left/to_right/two.py", "round/right/two.py"));
        files.push(standing("round/right/to_left/one.py", "round/left/one.py"));
        files.sort();
        let left = |(at, why): &(&str, NotThrough)| LeftOut {
            path: path(at.as_bytes()),
            why: *why,
        };
        ReadThrough {
            files,
            nested,
            left_out: LEFT.iter().map(left).collect(),
            whole: true,
        }
    }
}

/// Asserts that `tree`, which holds what `prepared` says, lists its links
/// so that they are read through to `expected`, the answer written out for
/// the prepared tree. It checks that:
///
/// - nothing is listed beneath a link;
/// - each link that the tree lists is a prepared link, listed with its
///   prepared target byte for byte: nothing resolved, and nothing tidied;
/// - the tree's own listing, read through by [`read_through`], is the
///   answer written out: each file with the path of the file whose bytes
///   it holds, each nested tree, each link left out with why, and the tree
///   read whole;
/// - the bytes that the tree gives at the path of the file whose bytes a
///   link's file holds are the prepared bytes of that file.
///
/// # Panics
///
/// Where the tree fails one of these.
pub fn assert_reads_links_through<T: Tree>(tree: &T, prepared: &Prepared, expected: &ReadThrough) {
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
    assert_eq!(
        &read, expected,
        "the listing, read through, is the answer written out"
    );
    for Standing { path: at, bytes_of } in &read.files {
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
