// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the fake machine answers the stage `source`, which reads every Rust
//! file of a crate that a change affects, and the reading of what each crate
//! reads, which reads every Rust file of every crate: that ast-grep read
//! each copy and found nothing in it.

use std::path::Path;

use xtask::system::Output;

/// What marks a command line of ast-grep as the stage `source`'s, or as the
/// reading of what each crate reads: its own folder of copies under the
/// target directory.
const OWN: [&str; 2] = ["/xtask/source/", "/xtask/reads/"];

/// Returns what the fake machine answers the command line `line` when it is
/// one of those two and no test answers for it itself, `key` being the key
/// of the answer that a test gave for the line: ast-grep read each copy it
/// was given and found nothing in it. `None` for any other line, which the
/// machine answers as its test said.
pub(super) fn answered(line: &str, key: Option<&str>) -> Option<Output> {
    let own = OWN
        .iter()
        .any(|folder| line.contains(folder) && !key.is_some_and(|key| key.contains(folder)));
    own.then(|| Output {
        code: Some(0),
        stdout: read_and_found_nothing(line),
        stderr: String::new(),
    })
}

/// What ast-grep prints when it reads each copy after the two dashes of
/// `line` and no rule but that of a file matches.
fn read_and_found_nothing(line: &str) -> String {
    let (_, copies) = line.split_once(" --json=stream -- ").unwrap_or_default();
    copies
        .split(' ')
        .map(|copy| {
            let python = Path::new(copy)
                .extension()
                .is_some_and(|extension| extension == "py" || extension == "pyi");
            let language = if python { "python" } else { "rust" };
            format!(
                r#"{{"file":"{copy}","range":{{"byteOffset":{{"end":0,"start":0}},"start":{{"line":0}}}},"ruleId":"{language}-file"}}"#
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
