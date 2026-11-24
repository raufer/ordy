// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a project's file, held to the suite of the reader.

use ordy_project_files::ProjectFiles;
use ports_suite::project::assert_reads_by_content;

/// The reader reads each file by its content alone.
///
/// Scenario: the reader is held to the suite with a file of hatchling that names its packages, a file of `uv_build` that names its root, and a file that is no TOML, beside the check's own two files.
///
/// Expected behavior:
/// - two files of different bytes are given;
/// - each file asked twice gives the same reading, and a reader that has read nothing gives the same;
/// - the file of no bytes states nothing;
/// - the file that is not UTF-8 cannot be read.
#[test]
fn the_reader_reads_each_file_by_its_content_alone() {
    let files: [&[u8]; 3] = [
        b"[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"lib/pkg\"]\n",
        b"[build-system]\nbuild-backend = \"uv_build\"\n[tool.uv.build-backend]\nmodule-root = \"lib\"\n",
        b"[project\n",
    ];

    assert_reads_by_content(|| ProjectFiles, &files);
}
