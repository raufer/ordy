// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of what reads a project's file.

use super::{MemoryProjects, Projects, Reading, StatedRoot};

/// The in-memory form gives the reading that a test gave for a file's bytes, nothing for any other, and reads bytes that are not UTF-8 as an invalid file.
///
/// Scenario: a form is given the reading `lib` for the bytes of one file and is asked of that file, of another file, and of bytes whose second byte is `0xff`, at the folder `p` with no path of the tree and nothing beside it; the first file is then given another reading, and asked again.
///
/// Expected behavior:
/// - the first file reads as stating `lib`, and then as the reading given after it;
/// - the other file reads as stating nothing;
/// - the bytes that are not UTF-8 read as an invalid file, from their byte at offset 1.
#[test]
fn the_form_in_memory_gives_the_reading_given_for_a_file_s_bytes() {
    let lib = Reading::Roots(vec![StatedRoot::itself("lib")]);
    let form = MemoryProjects::new().with(b"[tool]\n", lib.clone());

    let given = form.reading("p", b"[tool]\n", &[], &[]);
    let other = form.reading("p", b"[project]\n", &[], &[]);
    let odd = form.reading("p", b"a\xff", &[], &[]);
    let again = form
        .with(
            b"[tool]\n",
            Reading::NotRead("`setup.py` stands beside the file".to_owned()),
        )
        .reading("p", b"[tool]\n", &[], &[]);

    assert_eq!(
        (given, again),
        (
            lib,
            Reading::NotRead("`setup.py` stands beside the file".to_owned())
        )
    );
    assert_eq!(other, Reading::Nothing);
    assert_eq!(
        odd,
        Reading::Invalid("the file is not UTF-8 from its byte at offset 1".to_owned())
    );
}

/// A stated root is made only with a path judged that is the root itself or a path under it.
///
/// Scenario: a stated root is asked for with the root `pkgs/kit` and, in turn, the path judged `pkgs/kit`, `pkgs/kit/core/api`, `pkgs`, `pkgs/kitchen`, `pkgs/kit/../other`, `pkgs/kit/` and `pkgs/kit/./core`; and with the top `.` as the root and, in turn, `.`, `core/api.py`, `../core`, `/core` and the empty text.
///
/// Expected behavior:
/// - under `pkgs/kit`, the value is made for `pkgs/kit` and for `pkgs/kit/core/api`, each giving back its root and its path judged, and the first is the root judged by itself;
/// - under `pkgs/kit`, none is made for the folder above it, for a folder beside it whose name begins with its own, for a path that climbs, for a path that ends in `/` or for one with a part `.`;
/// - under the top, the value is made for `.` and for `core/api.py`, and none for `../core`, for `/core` or for the empty text.
#[test]
fn a_stated_root_is_made_only_with_a_path_judged_at_or_under_it() {
    let made = |root: &str, judged: &str| StatedRoot::judged_by(root, judged);

    let own = made("pkgs/kit", "pkgs/kit").expect("the root itself");
    let deep = made("pkgs/kit", "pkgs/kit/core/api").expect("a path under the root");
    assert_eq!(own, StatedRoot::itself("pkgs/kit"));
    assert_eq!((own.root(), own.judged()), ("pkgs/kit", "pkgs/kit"));
    assert_eq!(
        (deep.root(), deep.judged()),
        ("pkgs/kit", "pkgs/kit/core/api")
    );

    let outside = [
        "pkgs",
        "pkgs/kitchen",
        "pkgs/kit/../other",
        "pkgs/kit/",
        "pkgs/kit/./core",
    ];
    for judged in outside {
        assert_eq!(made("pkgs/kit", judged), None, "{judged}");
    }

    assert_eq!(made(".", "."), Some(StatedRoot::itself(".")));
    let file = made(".", "core/api.py").expect("a path under the top");
    assert_eq!((file.root(), file.judged()), (".", "core/api.py"));
    for judged in ["../core", "/core", ""] {
        assert_eq!(made(".", judged), None, "{judged:?}");
    }
}

/// The in-memory form gives the keys that a test gave for a table of a file's bytes, none for any other table, and refuses bytes that are not UTF-8.
///
/// Scenario: a form is given the keys `b` then `a` for the top of one file, and why it is invalid for another; the first is asked at its top and at `tool` and `ordy`, the second at its top, and bytes whose second byte is `0xff` at their top.
///
/// Expected behavior:
/// - the first file's top gives `b` then `a`, in the order given, and `tool` and `ordy` give none;
/// - the second gives why it is invalid;
/// - the bytes that are not UTF-8 are refused from their byte at offset 1.
#[test]
fn the_form_in_memory_gives_the_keys_given_for_a_table_of_a_file() {
    let form = MemoryProjects::new()
        .with_keys(
            b"b = 1\na = 2\n",
            &[],
            Ok(Some(vec!["b".to_owned(), "a".to_owned()])),
        )
        .with_keys(b"[open", &[], Err("the file is no TOML".to_owned()));

    let top = form.keys(b"b = 1\na = 2\n", &[]);

    assert_eq!(top, Ok(Some(vec!["b".to_owned(), "a".to_owned()])));
    assert_eq!(form.keys(b"b = 1\na = 2\n", &["tool", "ordy"]), Ok(None));
    assert_eq!(
        form.keys(b"[open", &[]),
        Err("the file is no TOML".to_owned())
    );
    assert_eq!(
        form.keys(b"a\xff", &[]),
        Err("the file is not UTF-8 from its byte at offset 1".to_owned())
    );
}
