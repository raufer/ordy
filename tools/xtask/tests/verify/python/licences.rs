// SPDX-License-Identifier: MIT OR Apache-2.0
//! The licence texts that the Python package's wheel carries. A wheel takes
//! its licence files from its own project's folder alone, so `python/`
//! holds a copy of each of the three files at the repository's top, and
//! each copy is held here to its original.

/// Each licence text that the Python package's wheel carries is the file at the top, byte for byte.
///
/// Scenario: the two licence texts and the notice at the repository's top,
/// and the copy of each under `python/`, are read as the tree holds them.
///
/// Expected behavior:
/// - each copy equals its original, byte for byte;
/// - no original is empty.
#[test]
fn each_licence_text_under_python_is_the_file_at_the_top_byte_for_byte() {
    let pairs: [(&str, &[u8], &[u8]); 3] = [
        (
            "LICENSE-APACHE",
            include_bytes!("../../../../../LICENSE-APACHE"),
            include_bytes!("../../../../../python/LICENSE-APACHE"),
        ),
        (
            "LICENSE-MIT",
            include_bytes!("../../../../../LICENSE-MIT"),
            include_bytes!("../../../../../python/LICENSE-MIT"),
        ),
        (
            "NOTICE",
            include_bytes!("../../../../../NOTICE"),
            include_bytes!("../../../../../python/NOTICE"),
        ),
    ];

    for (name, top, copy) in pairs {
        assert!(!top.is_empty(), "{name}");
        assert!(top == copy, "`python/{name}` differs from `{name}`");
    }
}
