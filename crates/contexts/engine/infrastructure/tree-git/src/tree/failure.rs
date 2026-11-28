// SPDX-License-Identifier: MIT OR Apache-2.0
//! The library's and the system's failures, said in the trait's words.

use std::io::ErrorKind;
use std::path::Path;

use ports::{TreeError, TreePath};
use written::Written;

/// Returns the refusal of a read of `what` that failed for `why`, which is
/// the library's or the system's own text.
pub(super) fn unreadable(what: &str, why: &dyn std::fmt::Display) -> TreeError {
    TreeError::Unreadable {
        what: what.to_owned(),
        why: why.to_string(),
    }
}

/// Returns whether `error` says that nothing stands at a place: no entry
/// of that name, or a part of the path that is no folder.
pub(super) fn absent(error: &std::io::Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
}

/// Returns the library's failure `error` as text, with each cause that it
/// names after it, the system's own text among them.
pub(super) fn said(error: &gix::Error) -> String {
    format!("{error:#}")
}

/// Returns the refusal of a read of the file at `path` of the working tree
/// that failed for `why`.
pub(super) fn file(path: &TreePath, why: &dyn std::fmt::Display) -> TreeError {
    unreadable(&format!("The file `{path}` of the working tree"), why)
}

/// Returns the refusal of a listing of the folder at `path` of the working
/// tree, its top where `path` is empty, that failed for `why`.
pub(super) fn folder(path: &[u8], why: &dyn std::fmt::Display) -> TreeError {
    if path.is_empty() {
        return unreadable("The top folder of the working tree", why);
    }
    let named = Written(path);
    unreadable(&format!("The folder `{named}` of the working tree"), why)
}

/// Returns the refusal of a look at what stands at `path` of the working
/// tree that failed for `why`.
pub(super) fn place(path: &[u8], why: &dyn std::fmt::Display) -> TreeError {
    let named = Written(path);
    unreadable(
        &format!("What stands at `{named}` of the working tree"),
        why,
    )
}

/// Returns `path`, a place on disk, as a refusal writes a path: the way
/// in which the tree writes a path that is no text, each byte that is no
/// UTF-8 as `\x` and its two hexadecimal digits and a backslash as two.
pub(super) fn written(path: &Path) -> String {
    Written(path.as_os_str().as_encoded_bytes()).to_string()
}
