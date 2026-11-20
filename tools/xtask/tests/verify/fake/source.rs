// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the fake machine answers the stage `source`, which reads every Rust
//! file of a crate that a change affects: that ast-grep read each copy and
//! found nothing in it.

use std::path::Path;

/// What marks a command line of ast-grep as the stage `source`'s: its own
/// folder of copies under the target directory.
pub(super) const SOURCE: &str = "/xtask/source/";

/// What ast-grep prints when it reads each copy after the two dashes of
/// `line` and no rule but that of a file matches.
pub(super) fn read_and_found_nothing(line: &str) -> String {
    let (_, copies) = line.split_once(" --json=stream -- ").unwrap_or_default();
    copies
        .split(' ')
        .map(|copy| {
            let python = Path::new(copy)
                .extension()
                .is_some_and(|extension| extension == "py");
            let language = if python { "python" } else { "rust" };
            format!(
                r#"{{"file":"{copy}","range":{{"byteOffset":{{"end":0,"start":0}},"start":{{"line":0}}}},"ruleId":"{language}-file"}}"#
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
