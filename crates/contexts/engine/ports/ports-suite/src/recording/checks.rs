// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that every reader of recordings passes. It panics where the
//! reader fails it, and its doc lists what it checks, which a test that
//! calls it lists as its outcomes.

use std::path::Path;

use ports::{Recordings, RecordingsError};

/// Asserts that a reader of recordings reads each file as it stands: `absent` names a path where no file stands, `file` one where a recording stands, and `rewrite` writes another recording there.
///
/// It checks that:
///
/// - a path where no file stands has no stamp, and reading it is refused
///   as absent, naming the path;
/// - the file has a stamp, and is read as a recording;
/// - the file asked twice gives the same stamp and the same recording;
/// - once rewritten, the file has another stamp, and is read as another
///   recording.
///
/// # Panics
///
/// Where the reader fails one of these.
pub fn assert_reads_each_file_as_it_stands(
    recordings: &impl Recordings,
    absent: &Path,
    file: &Path,
    rewrite: impl FnOnce(),
) {
    assert_eq!(
        (recordings.stamp(absent), recordings.read(absent)),
        (
            None,
            Err(RecordingsError::Absent {
                file: absent.to_path_buf()
            })
        ),
        "a path where no file stands has no stamp, and reading it is refused as absent"
    );
    let (stamp, read) = (recordings.stamp(file), recordings.read(file));
    assert!(
        stamp.is_some() && read.is_ok(),
        "the file has a stamp, and is read as a recording"
    );
    assert_eq!(
        (recordings.stamp(file), recordings.read(file)),
        (stamp, read.clone()),
        "the file asked twice gives the same stamp and the same recording"
    );
    rewrite();
    let again = (recordings.stamp(file), recordings.read(file));
    assert!(
        again.0.is_some() && again.0 != stamp && again.1.is_ok() && again.1 != read,
        "once rewritten, the file has another stamp, and is read as another recording"
    );
}
