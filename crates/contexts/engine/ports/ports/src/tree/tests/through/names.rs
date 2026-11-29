// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of how a name of a target is matched, and of a target that
//! names a link on its way, against 1.37, 1.38 and 1.54 of
//! `docs/spec/graph.md`.

use super::super::given::path;
use super::{at_links, file, left, link, standing, through};
use crate::tree::{Entry, NotThrough, Stands};

/// A file's name in a target is matched by its exact bytes, as a folder's is: a name that the tree holds in another case of its letters names nothing.
///
/// Scenario: the entries are `pkg/kept.py` and `data/Notes.txt`, and three links: `shout.py` to `pkg/KEPT.py`; `quiet.txt` to `data/notes.txt`; and `exact.py` to `pkg/kept.py`.
///
/// Expected behavior:
/// - `shout.py` and `quiet.txt`, each of which writes a file's name in another case, are left out as leading to nothing;
/// - `exact.py` is read through, with the path `pkg/kept.py`.
#[test]
fn a_file_s_name_in_another_case_of_its_letters_names_nothing() {
    let entries = [
        file("pkg/kept.py"),
        file("data/Notes.txt"),
        link("shout.py", "pkg/KEPT.py"),
        link("quiet.txt", "data/notes.txt"),
        link("exact.py", "pkg/kept.py"),
    ];

    let read = through(&entries);

    assert_eq!(
        read.left_out,
        left(&[
            ("quiet.txt", NotThrough::Nothing),
            ("shout.py", NotThrough::Nothing),
        ])
    );
    assert_eq!(at_links(&read), standing(&[("exact.py", "pkg/kept.py")]));
}

/// A NUL byte in a target is a byte of a name as any other: the target is not cut at it.
///
/// Scenario: the entries are `conf/base.toml`, the link `conf/live.toml` whose target is the bytes `base.toml`, a NUL byte and `.old`, and the link `conf/plain.toml` to `base.toml`. Git 2.50.1 stored such a target whole, and its checkout wrote the link cut at the NUL byte, which the system then followed to the file.
///
/// Expected behavior:
/// - `conf/live.toml` is left out as leading to nothing, since the tree holds no entry of that whole name;
/// - `conf/plain.toml` is read through, with the path `conf/base.toml`.
#[test]
fn a_nul_byte_in_a_target_is_a_byte_of_a_name_as_any_other() {
    let entries = [
        file("conf/base.toml"),
        Entry {
            path: path("conf/live.toml"),
            stands: Stands::Link(b"base.toml\0.old".to_vec()),
        },
        link("conf/plain.toml", "base.toml"),
    ];

    let read = through(&entries);

    assert_eq!(
        read.left_out,
        left(&[("conf/live.toml", NotThrough::Nothing)])
    );
    assert_eq!(
        at_links(&read),
        standing(&[("conf/plain.toml", "conf/base.toml")])
    );
}

/// A target that names, on its way, a link to the folder above leads on from that folder: that link leads inside the tree, though it is left out at its own path.
///
/// Scenario: the entries are `pkg/core.py` and `pkg/sub/x.py`, and three links in `pkg/sub`: `up` to `..`, the folder above its own; `via.py` to `up/core.py`; and `round.py` to `up/sub/up/core.py`, which names `up` twice.
///
/// Expected behavior:
/// - `via.py` and `round.py` are read through, each with the path `pkg/core.py`;
/// - `up` alone is left out, as a loop at its own path, and nothing stands under it.
#[test]
fn a_target_that_names_a_link_to_the_folder_above_leads_on_from_that_folder() {
    let entries = [
        file("pkg/core.py"),
        file("pkg/sub/x.py"),
        link("pkg/sub/up", ".."),
        link("pkg/sub/via.py", "up/core.py"),
        link("pkg/sub/round.py", "up/sub/up/core.py"),
    ];

    let read = through(&entries);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("pkg/sub/round.py", "pkg/core.py"),
            ("pkg/sub/via.py", "pkg/core.py"),
        ])
    );
    assert_eq!(read.left_out, left(&[("pkg/sub/up", NotThrough::Loop)]));
}

/// Each byte of a name counts: a `\`, a space at a name's end and a letter in another normal form of Unicode each make another name.
///
/// Scenario: the entries are `lib/core.py` and `lib/caf\u{e9}.py`, named with a composed letter, and four links in `links`: `back.py`, whose target writes `\` where a path has `/`; `spaced.py`, whose target is that of `plain.py` with a space after it; `other_form.py`, whose target names the second file with its letter decomposed, a plain letter and a combining accent; and `plain.py` to `../lib/core.py`.
///
/// Expected behavior:
/// - `back.py`, `spaced.py` and `other_form.py` are each left out as leading to nothing: the tree holds no entry of those bytes;
/// - `plain.py` is read through, with the path `lib/core.py`.
#[test]
fn a_backslash_a_space_and_another_normal_form_each_make_another_name() {
    let entries = [
        file("lib/core.py"),
        file("lib/caf\u{e9}.py"),
        link("links/back.py", "..\\lib\\core.py"),
        link("links/spaced.py", "../lib/core.py "),
        link("links/other_form.py", "../lib/cafe\u{301}.py"),
        link("links/plain.py", "../lib/core.py"),
    ];

    let read = through(&entries);

    assert_eq!(
        read.left_out,
        left(&[
            ("links/back.py", NotThrough::Nothing),
            ("links/other_form.py", NotThrough::Nothing),
            ("links/spaced.py", NotThrough::Nothing),
        ])
    );
    assert_eq!(
        at_links(&read),
        standing(&[("links/plain.py", "lib/core.py")])
    );
}
