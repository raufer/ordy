// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of what reads a recording: held to the suite of a reader of recordings, its reader's number, and how many files it read.

use std::path::Path;

use impact::{Ran, Recorded, Recording};
use ordy_ports::{MemoryRecordings, Recordings, RecordingsError, Stamp};
use ports_suite::recording::assert_reads_each_file_as_it_stands;

/// Returns the stamp of a file written at the `written`th second.
const fn stamp(written: i128) -> Stamp {
    Stamp {
        size: 10,
        modified: written,
        changed: written,
        device: 1,
        record: 1,
        mode: 0o644,
    }
}

/// Returns a recording of no path, named `name`.
fn named(name: &str) -> Recording {
    let recorded = Recorded {
        name: name.to_owned(),
        revision: "9a0b".to_owned(),
        ran: Ran::Whole,
        actors: Vec::new(),
    };
    Recording::new(recorded, [])
}

/// The in-memory form passes the suite of a reader of recordings, a file given again standing in the place of the first.
///
/// Scenario: the form is given `r.jsonl`, stamped at the first second, holding `r1`, and held to the suite on the absent path `none.jsonl`; its rewrite gives `r.jsonl` again, stamped at the second second, holding `r2`.
///
/// Expected behavior:
/// - a path where no file stands has no stamp, and reading it is refused as absent;
/// - the file has a stamp, and is read as a recording, the same asked twice;
/// - once rewritten, the file has another stamp, and is read as another recording.
#[test]
fn the_in_memory_form_reads_each_file_as_it_stands() {
    let recordings = MemoryRecordings::new();
    let file = Path::new("r.jsonl");
    recordings.give(file, stamp(1), Ok(named("r1")));

    assert_reads_each_file_as_it_stands(&recordings, Path::new("none.jsonl"), file, || {
        recordings.give(file, stamp(2), Ok(named("r2")));
    });
}

/// The in-memory form reads a file that it was given as refused as refused, states its reader's number, and counts the files that it read.
///
/// Scenario: the form, of reader 7, is given `bad.jsonl`, refused as of an unknown version; it is read once, and `none.jsonl` once.
///
/// Expected behavior:
/// - `bad.jsonl` has its stamp, and is refused as it was given;
/// - the reader's number is 7, and it read two files.
#[test]
fn the_in_memory_form_gives_a_refusal_as_given_its_reader_and_its_count() {
    let recordings = MemoryRecordings::new().with_reader(7);
    let file = Path::new("bad.jsonl");
    let refused = RecordingsError::UnknownVersion {
        file: file.to_path_buf(),
        found: "1".to_owned(),
    };
    recordings.give(file, stamp(1), Err(refused.clone()));

    let read = recordings.read(file);
    let _ = recordings.read(Path::new("none.jsonl"));

    assert_eq!(recordings.stamp(file), Some(stamp(1)));
    assert_eq!(read, Err(refused));
    assert_eq!((recordings.reader(), recordings.read_count()), (7, 2));
}
