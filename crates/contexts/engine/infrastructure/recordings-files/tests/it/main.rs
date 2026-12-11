// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of recordings through its public surface, on files that each test writes under cargo's folder for a test's files: `suite.rs` holds it to the suite of a reader of recordings, and `read.rs` what a file is read as, and each reason that it is not.

use std::fs;
use std::path::PathBuf;

mod read;
mod suite;

/// Returns a folder for the test `name` that holds nothing, made anew.
fn fresh(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("recordings-files")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    let made = fs::create_dir_all(&folder);
    assert!(made.is_ok(), "{} is made: {made:?}", folder.display());
    folder
}
