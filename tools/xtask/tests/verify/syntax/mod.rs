// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of syntax on the fake machine, asked directly: what it writes
//! and starts for texts of both languages, what it answers for each text,
//! and what a failure says. The parts that read through it hold the rest:
//! `known/reader.rs` and `known/copies.rs` the batches, the failures of git
//! and of a copy, and `upstream/stage.rs` a text that is never given.

mod run;

use xtask::context::Context;
use xtask::syntax::scan::{Asked, Scanned, Text, scan};

use crate::fake::Fake;

/// The folder of copies that these tests name, and the rules they send.
const FOLDER: &str = "xtask/sample";

/// Where the copy of `path` is kept on the fake machine.
fn copy(path: &str) -> String {
    format!("/r/target/{FOLDER}/{path}")
}

/// A text to read, shown by its path.
fn text(path: &str, text: &str) -> Text {
    Text {
        copy: path.to_owned(),
        shown: format!("`{path}`"),
        text: text.to_owned(),
    }
}

/// ast-grep's answer that it read a copy: the match of its language's rule
/// `file`.
fn read_at(copy: &str, language: &str) -> String {
    format!(
        r#"{{"file":"{copy}","range":{{"byteOffset":{{"end":9,"start":0}},"start":{{"line":0}}}},"ruleId":"{language}-file"}}"#
    )
}

/// Asks the reader for `texts` on `fake`, with `rules`, for "its tests";
/// what failed as a whole is returned as its messages.
fn asked(fake: &Fake, rules: &str, texts: &[Text]) -> Result<Scanned, Vec<String>> {
    let context = Context::load(fake).map_err(|failed| vec![failed.message])?;
    let asked = Asked {
        folder: FOLDER,
        rules,
        wanted: "its tests",
    };
    scan(&context, fake, &asked, texts).map_err(|failed| {
        failed
            .failures
            .iter()
            .map(|failure| failure.message.clone())
            .collect()
    })
}
