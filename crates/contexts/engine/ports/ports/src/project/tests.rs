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
        .with(b"[tool]\n", Reading::NotRead)
        .reading("p", b"[tool]\n", &[], &[]);

    assert_eq!((given, again), (lib, Reading::NotRead));
    assert_eq!(other, Reading::Nothing);
    assert_eq!(
        odd,
        Reading::Invalid("the file is not UTF-8 from its byte at offset 1".to_owned())
    );
}
