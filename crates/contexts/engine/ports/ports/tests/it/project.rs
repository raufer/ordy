// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of what reads a project's file, held to the suite of the reader.

use ordy_ports::{Empty, MemoryProjects, Reading};
use ports_suite::project::assert_reads_by_content;

/// The reader in memory reads each file by its content alone.
///
/// Scenario: a reader in memory that was given the reading `lib` for one file is held to the suite with that file and another, for which it was given nothing, beside the check's own two files.
///
/// Expected behavior:
/// - two files of different bytes are given;
/// - each file asked twice gives the same reading, and a reader that has read nothing gives the same;
/// - the file of no bytes states nothing;
/// - the file that is not UTF-8 is invalid.
#[test]
fn the_reader_in_memory_reads_each_file_by_its_content_alone() {
    let lib = Reading::Roots(vec!["lib".to_owned()], Empty::Dropped);
    let reader = MemoryProjects::new().with(b"[tool]\n", lib);

    assert_reads_by_content(|| reader.clone(), &[b"[tool]\n", b"[project]\n"]);
}
