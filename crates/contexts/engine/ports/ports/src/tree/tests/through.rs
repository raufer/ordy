// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the reading of a tree through its links: each expected
//! value is written out from 1.33 to 1.66 of `docs/spec/graph.md`. Where
//! a link leads is here and in `through/names.rs`; what stands at each path, and the links left
//! out, in `through/standing.rs`; the bound, in `through/bound.rs`, and
//! what it counts, in `through/counted.rs`; entries that are no tree's,
//! in `through/refused.rs`; the shapes whose links, read with no
//! bound, would add more than a machine holds, in `through/shapes.rs`;
//! and what the reading costs, counted by itself, in `through/cost.rs`.
//!
//! Where Python has an answer for a tree, the test's doc states it:
//! `CPython` 3.15.2 was asked, isolated, for the module at each link's path
//! of the tree as it stands on a disk, and for the file that the module
//! was loaded from as the system resolves it.

use super::given::path;
use crate::tree::{Entry, LeftOut, NotThrough, ReadThrough, Stands, TreePath, read_through};

mod bound;
mod cost;
mod counted;
mod names;
mod refused;
mod shapes;
mod standing;

/// Returns `entries` read through their links; a test that calls it gives
/// a tree's entries.
fn through(entries: &[Entry]) -> ReadThrough<'_> {
    read_through(entries).expect("the entries are a tree's")
}

/// Returns the entry of a file at `at`.
fn file(at: &str) -> Entry {
    let stands = Stands::File;
    Entry {
        path: path(at),
        stands,
    }
}

/// Returns the entry of a link at `at` whose target is `target`.
fn link(at: &str, target: &str) -> Entry {
    let stands = Stands::Link(target.as_bytes().to_vec());
    Entry {
        path: path(at),
        stands,
    }
}

/// Returns the entry of a nested tree at `at`.
fn nested(at: &str) -> Entry {
    let stands = Stands::Nested;
    Entry {
        path: path(at),
        stands,
    }
}

/// Returns each path with the path of the file whose bytes it holds.
fn standing(files: &[(&str, &str)]) -> Vec<(TreePath, TreePath)> {
    let made = |(at, of): &(&str, &str)| (path(at), path(of));
    files.iter().map(made).collect()
}

/// Returns each path with why the link there is left out.
fn left(links: &[(&str, NotThrough)]) -> Vec<LeftOut> {
    let made = |(at, why): &(&str, NotThrough)| LeftOut {
        path: path(at),
        why: *why,
    };
    links.iter().map(made).collect()
}

/// Returns each file of `read`, its path with the path of the file whose
/// bytes it holds.
fn files(read: &ReadThrough<'_>) -> Vec<(TreePath, TreePath)> {
    let pair = |file: &crate::tree::Standing<'_>| (file.path.clone(), file.bytes_of.clone());
    read.files.iter().map(pair).collect()
}

/// Returns the files of `read` that stand at a path through a link, where
/// the tree lists no file, each with the path of the file whose bytes it
/// holds.
fn at_links(read: &ReadThrough<'_>) -> Vec<(TreePath, TreePath)> {
    let mut files = files(read);
    files.retain(|(at, of)| at != of);
    files
}

/// A link to a link, and a link through a link, lead where those links lead.
///
/// Scenario: the entries are `pkg/kept.py` and `pkg/sub/deep.py`, and five links at the top: `folder` to `pkg`; `again` to `folder`, a link; `once_more` to `again`; `through.py` to `again/kept.py`, through two links; and `tolink.py` to `through.py`. Python loads `folder.kept`, `again.kept`, `through` and `tolink` of such a tree from `pkg/kept.py`.
///
/// Expected behavior:
/// - under each of `again`, `folder` and `once_more` stand the two files of `pkg`, each with the path of the file whose bytes it holds;
/// - `through.py` and `tolink.py` hold the bytes of `pkg/kept.py`;
/// - no link is left out, and the reading is not cut at the bound.
#[test]
fn a_link_to_a_link_and_a_link_through_a_link_lead_where_those_links_lead() {
    let entries = [
        file("pkg/kept.py"),
        file("pkg/sub/deep.py"),
        link("folder", "pkg"),
        link("again", "folder"),
        link("once_more", "again"),
        link("through.py", "again/kept.py"),
        link("tolink.py", "through.py"),
    ];

    let read = through(&entries);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("again/kept.py", "pkg/kept.py"),
            ("again/sub/deep.py", "pkg/sub/deep.py"),
            ("folder/kept.py", "pkg/kept.py"),
            ("folder/sub/deep.py", "pkg/sub/deep.py"),
            ("once_more/kept.py", "pkg/kept.py"),
            ("once_more/sub/deep.py", "pkg/sub/deep.py"),
            ("through.py", "pkg/kept.py"),
            ("tolink.py", "pkg/kept.py"),
        ])
    );
    assert_eq!((read.left_out, read.cut), (Vec::new(), false));
}

/// A target's parts `.` and empty count for nothing, a part `..` names the folder above, and a `/` after a file leads to nothing.
///
/// Scenario: the entries are `pkg/kept.py` and `pkg/sub/deep.py`, and seven links: `slash` to `pkg/`; `dots.py` to `./pkg//sub/../kept.py`; `pkg/sub/up.py` to `../kept.py`; `fileslash.py` to `pkg/kept.py/`; `onfile.py` to `pkg/kept.py/../kept.py`; `dotfile.py` to `pkg/kept.py/.`; and `linkslash.py` to `dots.py/`, a `/` after a link to a file. Python loads `slash.kept` of such a tree from `pkg/kept.py`, and finds no module `fileslash` and none `onfile`.
///
/// Expected behavior:
/// - `dots.py` and `pkg/sub/up.py` hold the bytes of `pkg/kept.py`, and under `slash` stands what stands under `pkg`;
/// - the four links whose targets write a `/` after a file are left out, each as leading to nothing.
#[test]
fn a_target_is_read_part_by_part_and_a_slash_after_a_file_leads_to_nothing() {
    let entries = [
        file("pkg/kept.py"),
        file("pkg/sub/deep.py"),
        link("slash", "pkg/"),
        link("dots.py", "./pkg//sub/../kept.py"),
        link("pkg/sub/up.py", "../kept.py"),
        link("fileslash.py", "pkg/kept.py/"),
        link("onfile.py", "pkg/kept.py/../kept.py"),
        link("dotfile.py", "pkg/kept.py/."),
        link("linkslash.py", "dots.py/"),
    ];

    let read = through(&entries);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("dots.py", "pkg/kept.py"),
            ("pkg/sub/up.py", "pkg/kept.py"),
            ("slash/kept.py", "pkg/kept.py"),
            ("slash/sub/deep.py", "pkg/sub/deep.py"),
            ("slash/sub/up.py", "pkg/kept.py"),
        ])
    );
    assert_eq!(
        read.left_out,
        left(&[
            ("dotfile.py", NotThrough::Nothing),
            ("fileslash.py", NotThrough::Nothing),
            ("linkslash.py", NotThrough::Nothing),
            ("onfile.py", NotThrough::Nothing),
        ])
    );
}

/// A link whose target names what the tree does not hold, by its exact bytes, leads to nothing.
///
/// Scenario: the entries are `pkg/kept.py`, a file whose name is the bytes `caf\xe9.py`, which are no UTF-8, and six links: `nothing.py` to `pkg/absent.py`; `case` to `PKG`, the folder's name in another case; `empty.py`, whose target is empty; `bytes.py`, whose target is the bytes `caf\xe9.py`; `other.py`, whose target is that letter as UTF-8; and `beyond.py` to `pkg/absent/../kept.py`. Python finds no module `nothing` in such a tree; on a disk that folds case it loads `case.kept`, which this reading does not follow.
///
/// Expected behavior:
/// - `bytes.py` holds the bytes of the file named by those exact bytes;
/// - the other five are left out, each as leading to nothing.
#[test]
fn a_link_to_what_the_tree_does_not_hold_by_its_exact_bytes_leads_to_nothing() {
    let named =
        TreePath::new(b"caf\xe9.py".to_vec()).expect("the bytes name a place inside a tree");
    let entries = [
        file("pkg/kept.py"),
        Entry {
            path: named.clone(),
            stands: Stands::File,
        },
        link("nothing.py", "pkg/absent.py"),
        link("case", "PKG"),
        link("empty.py", ""),
        Entry {
            path: path("bytes.py"),
            stands: Stands::Link(b"caf\xe9.py".to_vec()),
        },
        link("other.py", "caf\u{e9}.py"),
        link("beyond.py", "pkg/absent/../kept.py"),
    ];

    let read = through(&entries);

    assert_eq!(at_links(&read), [(path("bytes.py"), named)]);
    assert_eq!(
        read.left_out,
        left(&[
            ("beyond.py", NotThrough::Nothing),
            ("case", NotThrough::Nothing),
            ("empty.py", NotThrough::Nothing),
            ("nothing.py", NotThrough::Nothing),
            ("other.py", NotThrough::Nothing),
        ])
    );
}

/// A link whose target is written from a system's root, climbs above the top, or meets a nested tree leads outside.
///
/// Scenario: the entries are `pkg/__init__.py`, a nested tree at `vendor/kept`, and seven links: `whole.py` to `/srv/far.py`; `dots.py` to `../far.py`, from the top; `back.py` to `../tree/pkg/__init__.py`, which climbs above the top and names the tree's own folder again; `pkg/deep.py` to `../../far.py`; `vendored` to `vendor/kept`; `under.py` to `vendor/kept/inside.py`; and `across.py` to `vendor/kept/../../pkg/__init__.py`, which comes back out of the nested tree. On the disk where such links were made, Python loads `dots`, `whole` and `back`, each from a file that the system reaches: this reading follows none of them.
///
/// Expected behavior:
/// - no file stands at a path through a link;
/// - each of the seven is left out as leading outside.
#[test]
fn a_link_that_leaves_the_tree_by_its_root_by_a_climb_or_by_a_nested_tree_leads_outside() {
    let entries = [
        file("pkg/__init__.py"),
        nested("vendor/kept"),
        link("whole.py", "/srv/far.py"),
        link("dots.py", "../far.py"),
        link("back.py", "../tree/pkg/__init__.py"),
        link("pkg/deep.py", "../../far.py"),
        link("vendored", "vendor/kept"),
        link("under.py", "vendor/kept/inside.py"),
        link("across.py", "vendor/kept/../../pkg/__init__.py"),
    ];

    let read = through(&entries);

    assert_eq!(at_links(&read), Vec::new());
    assert_eq!(
        read.left_out,
        left(&[
            ("across.py", NotThrough::Outside),
            ("back.py", NotThrough::Outside),
            ("dots.py", NotThrough::Outside),
            ("pkg/deep.py", NotThrough::Outside),
            ("under.py", NotThrough::Outside),
            ("vendored", NotThrough::Outside),
            ("whole.py", NotThrough::Outside),
        ])
    );
}

/// A link whose target comes back to the link itself leads nowhere, and a link whose target meets a link that does not lead inside the tree leads as that one does.
///
/// Scenario: the entries are `pkg/kept.py` and ten links: `one` to `two` and `two` to `one`; `self.py` to `self.py`; `third.py` to `one/kept.py`; `ring/a` to `b/x`, `ring/b` to `c/x` and `ring/c` to `a/x`, three that lead round; `out` to `/srv` and `via_out.py` to `out/kept.py`; `gone` to `absent` and `via_gone.py` to `gone/kept.py`. Python finds no module `one` in such a tree.
///
/// Expected behavior:
/// - `one`, `two`, `self.py` and the three of `ring` are loops, and so is `third.py`, whose way meets one;
/// - `out` and `via_out.py` lead outside, and `gone` and `via_gone.py` to nothing;
/// - no file stands at a path through a link.
#[test]
fn a_link_back_to_itself_is_a_loop_and_a_way_that_meets_a_link_leads_as_that_link() {
    let entries = [
        file("pkg/kept.py"),
        link("one", "two"),
        link("two", "one"),
        link("self.py", "self.py"),
        link("third.py", "one/kept.py"),
        link("ring/a", "b/x"),
        link("ring/b", "c/x"),
        link("ring/c", "a/x"),
        link("out", "/srv"),
        link("via_out.py", "out/kept.py"),
        link("gone", "absent"),
        link("via_gone.py", "gone/kept.py"),
    ];

    let read = through(&entries);

    assert_eq!(
        read.left_out,
        left(&[
            ("gone", NotThrough::Nothing),
            ("one", NotThrough::Loop),
            ("out", NotThrough::Outside),
            ("ring/a", NotThrough::Loop),
            ("ring/b", NotThrough::Loop),
            ("ring/c", NotThrough::Loop),
            ("self.py", NotThrough::Loop),
            ("third.py", NotThrough::Loop),
            ("two", NotThrough::Loop),
            ("via_gone.py", NotThrough::Nothing),
            ("via_out.py", NotThrough::Outside),
        ])
    );
    assert_eq!(at_links(&read), Vec::new());
}

/// A link to the folder in which it stands, or to a folder above that one, is a loop.
///
/// Scenario: the entries are `pkg/helper.py` and `pkg/sub/deep.py`, and five links: `pkg/loop` to `.`, the folder in which it stands; `pkg/sub/up` to `..`, the folder above; `pkg/sub/top` to `../..`, the tree's top; `pkg/sub/down` to `../sub/../../pkg/sub`, its own folder by another way; and `pkg/below` to `sub`, a folder beneath its own, which is none of these. `CPython` 3.15.2, asked on a disk for a package whose folder holds a link to the folder itself, loaded a module under the link's name and went on so through 32 links one under another, and found no module through a 33rd: this reading leaves each of the four out at every path.
///
/// Expected behavior:
/// - each of the first four is left out as a loop, at its own path and at its path under `pkg/below`;
/// - `pkg/below` is read through: `pkg/below/deep.py` holds the bytes of `pkg/sub/deep.py`, and no other file stands at a path through a link.
#[test]
fn a_link_to_the_folder_in_which_it_stands_or_to_one_above_is_a_loop() {
    let entries = [
        file("pkg/helper.py"),
        file("pkg/sub/deep.py"),
        link("pkg/loop", "."),
        link("pkg/sub/up", ".."),
        link("pkg/sub/top", "../.."),
        link("pkg/sub/down", "../sub/../../pkg/sub"),
        link("pkg/below", "sub"),
    ];

    let read = through(&entries);

    assert_eq!(
        read.left_out,
        left(&[
            ("pkg/below/down", NotThrough::Loop),
            ("pkg/below/top", NotThrough::Loop),
            ("pkg/below/up", NotThrough::Loop),
            ("pkg/loop", NotThrough::Loop),
            ("pkg/sub/down", NotThrough::Loop),
            ("pkg/sub/top", NotThrough::Loop),
            ("pkg/sub/up", NotThrough::Loop),
        ])
    );
    assert_eq!(
        at_links(&read),
        standing(&[("pkg/below/deep.py", "pkg/sub/deep.py")])
    );
}

/// Two links that lead to each other's folders are each read through once.
///
/// Scenario: the entries are `left/l.py` and `right/r.py`, the link `left/to_right` to `../right` and the link `right/to_left` to `../left`. `CPython` 3.15.2, asked on a disk for two packages whose folders each hold a link to the other's, loaded `left.to_right`, `left.to_right.to_left` and so on through 32 links one under another, and found no module through a 33rd: this reading leaves a link out at a path where it leads to a folder in which the tree lists a link that is read through on the way.
///
/// Expected behavior:
/// - `left/to_right/r.py` holds the bytes of `right/r.py`, and `right/to_left/l.py` those of `left/l.py`;
/// - the link `right/to_left` stands at `left/to_right/to_left`, and is left out there as a loop, as `left/to_right` is at `right/to_left/to_right`;
/// - neither link is left out at its own path.
#[test]
fn two_links_that_lead_to_each_other_s_folders_are_each_read_through_once() {
    let entries = [
        file("left/l.py"),
        file("right/r.py"),
        link("left/to_right", "../right"),
        link("right/to_left", "../left"),
    ];

    let read = through(&entries);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("left/to_right/r.py", "right/r.py"),
            ("right/to_left/l.py", "left/l.py"),
        ])
    );
    assert_eq!(
        read.left_out,
        left(&[
            ("left/to_right/to_left", NotThrough::Loop),
            ("right/to_left/to_right", NotThrough::Loop),
        ])
    );
}

/// A link met under a link that is read through leads from the folder in which it stands itself, and is a loop where it leads to a folder in which a link read through on the way stands.
///
/// Scenario: the entries are `lib/x.py`, `store/y.py`, the link `store/alias` to `../lib`, the link `app/s` to `../store`, and the link `lib/home` to `../app`. Read from the folder `app/s`, where it is met, `../lib` would name `app/lib`, which the tree does not hold. Python loads `app.s.y` of such a tree from `store/y.py`, and `app.s.alias.x` and `store.alias.x` from `lib/x.py`.
///
/// Expected behavior:
/// - `app/s/y.py` holds the bytes of `store/y.py`, and `app/s/alias/x.py` and `store/alias/x.py` those of `lib/x.py`;
/// - under `lib/home`, which leads to `app`, the link `app/s` is read through, and `lib/home/s/y.py` holds the bytes of `store/y.py`;
/// - each of the three links is left out as a loop where it is met after the two others were read through on the way, since it leads to the folder in which the first of them stands: `lib/home` at `app/s/alias/home`, `store/alias` at `lib/home/s/alias`, and `app/s` at `store/alias/home/s`.
#[test]
fn a_link_met_under_a_link_read_through_leads_from_the_folder_in_which_it_stands() {
    let entries = [
        file("lib/x.py"),
        file("store/y.py"),
        link("store/alias", "../lib"),
        link("app/s", "../store"),
        link("lib/home", "../app"),
    ];

    let read = through(&entries);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("app/s/alias/x.py", "lib/x.py"),
            ("app/s/y.py", "store/y.py"),
            ("lib/home/s/y.py", "store/y.py"),
            ("store/alias/x.py", "lib/x.py"),
        ])
    );
    assert_eq!(
        read.left_out,
        left(&[
            ("app/s/alias/home", NotThrough::Loop),
            ("lib/home/s/alias", NotThrough::Loop),
            ("store/alias/home/s", NotThrough::Loop),
        ])
    );
}
