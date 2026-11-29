// SPDX-License-Identifier: MIT OR Apache-2.0
//! The control: a tree and a history that do not lie pass every check, and
//! the suite's own answers hold together.

use ports::Revision;

use super::history::{Kept, Lie, planted};
use crate::tree::prepared::reached;
use crate::tree::{
    Prepared, assert_follows_bytes, assert_gives, assert_holds, assert_is_cut, assert_knows_no,
    assert_names_one_revision, assert_reads_links_through, assert_refuses, assert_tells,
    assert_tokens_as_asked,
};

/// A tree that does not lie passes every check of a tree.
///
/// Scenario: the suite's base and its head stand in memory with no lie, and are held to every check of a tree.
///
/// Expected behavior:
/// - each holds its prepared entries, in the order of their paths, with their bytes and with tokens that are equal exactly where bytes are;
/// - each lists nothing beneath a link and each link with its prepared target, and its listing, read through, is the answer written out for it, with the prepared bytes at the path of the file whose bytes each file holds;
/// - the base gives its tokens as asked: one for each path asked, in the order asked, the refusal for the first path that is no file, and for a link asked before a path that is not there;
/// - each refuses what is no file of it, asked alone and after a file: `no/such/file.py`, each folder, what a disk reaches through `links/folder`, `inside.py` beneath each entry, each other spelling and each other reading of a name, and each link and nested tree;
/// - what changed is the suite's plain answer, which with no move is the plain comparison's, and nothing changed from the head to itself;
/// - of the paths that both trees hold as files, some kept their bytes and some did not, and each carries the same token in both exactly where it kept its bytes.
#[test]
fn a_tree_that_does_not_lie_passes_every_check_of_a_tree() {
    let in_memory = |prepared: &Prepared, id: &str| {
        prepared
            .in_memory(Revision::Fixed(id.to_owned()))
            .expect("a prepared tree stands in memory")
    };
    let base = in_memory(&Prepared::base(), "r1");
    let head = in_memory(&Prepared::head(), "r2");
    let plain = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_holds(&base, &Prepared::base());
    assert_holds(&head, &Prepared::head());
    assert_reads_links_through(&base, &Prepared::base(), &Prepared::base_read_through());
    assert_reads_links_through(&head, &Prepared::head(), &Prepared::head_read_through());
    assert_tokens_as_asked(&base, &Prepared::base());
    assert_refuses(&base, &Prepared::base());
    assert_refuses(&head, &Prepared::head());
    assert_tells(&base, &head, &plain);
    assert_follows_bytes(&base, &head);
}

/// A history that does not lie passes every check of a history.
///
/// Scenario: a whole history and a cut one, each of which holds the suite's base as `r1` under `main` and `v1` and its head as `r2` under `next`, with no lie, are held to the checks of a history.
///
/// Expected behavior:
/// - the whole history refuses `nope` as no such revision;
/// - in each, two names of one revision are asked, each tree is a fixed revision, `main` and `v1` give one id and list the same entries, and `next` gives another id;
/// - the whole history gives the suite's base under `main` and its head under `next`, each tree holding what was prepared;
/// - the cut history gives `main`, and refuses `main~5` as a cut history refuses.
#[test]
fn a_history_that_does_not_lie_passes_every_check_of_a_history() {
    let whole = planted(Kept::Whole, Lie::None);
    let cut = planted(Kept::Cut, Lie::None);

    assert_knows_no(&whole, "nope");
    assert_names_one_revision(&whole, &["main", "v1"], "next");
    assert_names_one_revision(&cut, &["main", "v1"], "next");
    assert_gives(&whole, "main", &Prepared::base());
    assert_gives(&whole, "next", &Prepared::head());
    assert_is_cut(&cut, "main", "main~5");
}

/// The suite's answer by likeness differs from its plain answer by the one guess.
///
/// Scenario: the suite's plain answer and its answer by likeness are each asked for with no guess, and with no move.
///
/// Expected behavior:
/// - with no guess, the answer by likeness is the plain answer, whose one move carried its bytes whole;
/// - with no move, the two answers are the same.
#[test]
fn the_suite_s_answer_by_likeness_differs_from_its_plain_answer_by_the_one_guess() {
    let plain = Prepared::plainly_changed().expect("the suite's paths are paths");
    let by_likeness = Prepared::changed_by_likeness().expect("the suite's paths are paths");

    assert_eq!(by_likeness.clone().with_no_guess(), plain);
    assert_eq!(by_likeness.with_no_move(), plain.with_no_move());
}

/// A link names a place inside the tree by its parts alone.
///
/// Scenario: the members are six links, each a path and a target: `links/folder` to `../pkg`; `links/near` to `./a/../b`; `top` to `pkg/sub`; `links/escape` to `../../outside.txt`, which climbs out of the tree; `links/root` to `/etc`, which is not relative; and `links/up` to `..`, which names the tree's top.
///
/// Expected behavior:
/// - the first three name `pkg`, `links/b` and `pkg/sub`;
/// - the last three name no place inside the tree.
#[test]
fn a_link_names_a_place_inside_the_tree_by_its_parts_alone() {
    let cases: [(&str, &str, Option<&str>); 6] = [
        ("links/folder", "../pkg", Some("pkg")),
        ("links/near", "./a/../b", Some("links/b")),
        ("top", "pkg/sub", Some("pkg/sub")),
        ("links/escape", "../../outside.txt", None),
        ("links/root", "/etc", None),
        ("links/up", "..", None),
    ];

    for (link, target, place) in cases {
        assert_eq!(
            reached(link.as_bytes(), target.as_bytes()),
            place.map(|place| place.as_bytes().to_vec()),
            "{link} to {target}"
        );
    }
}
