// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader asked for texts on the fake machine, and the answers of
//! ast-grep that every test of the tool gives it.

use xtask::context::Context;
use xtask::syntax::scan::{Asked, Scanned, Text, scan};

use crate::fake::Fake;

/// The folder of copies that these tests name, and the rules they send.
pub(super) const FOLDER: &str = "xtask/sample";

/// Where the copy of `path` is kept on the fake machine.
pub(super) fn copy(path: &str) -> String {
    format!("/r/target/{FOLDER}/{path}")
}

/// A text to read, shown by its path.
pub(super) fn text(path: &str, text: &str) -> Text {
    Text {
        copy: path.to_owned(),
        shown: format!("`{path}`"),
        text: text.to_owned(),
    }
}

/// ast-grep's answer that it read a copy: the match of its language's rule
/// `file`. Every test that answers for ast-grep takes it from here.
pub(crate) fn read_at(copy: &str, language: &str) -> String {
    format!(
        r#"{{"file":"{copy}","range":{{"byteOffset":{{"end":900,"start":0}},"start":{{"line":0}}}},"ruleId":"{language}-file"}}"#
    )
}

/// ast-grep's match of a test named `name` in a copy, by the rule `rule`,
/// at the place `slot`: the first place is line 1, the second line 11, and
/// so on, each a hundred bytes after the one before.
pub(crate) fn test_at(copy: &str, rule: &str, name: &str, slot: u64) -> String {
    let (start, end, line) = (slot * 100 + 10, slot * 100 + 90, slot * 10);
    format!(
        r#"{{"file":"{copy}","metaVariables":{{"single":{{"NAME":{{"text":"{name}"}}}}}},"range":{{"byteOffset":{{"end":{end},"start":{start}}},"start":{{"line":{line}}}}},"ruleId":"{rule}"}}"#
    )
}

/// Asks the reader for `texts` on `fake`, with `rules`, for "its tests";
/// what failed as a whole is returned as its messages.
pub(super) fn asked(fake: &Fake, rules: &str, texts: &[Text]) -> Result<Scanned, Vec<String>> {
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
