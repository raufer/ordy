// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a change adds or changes and that the head does not read whole, which refuse a check, and those that it does not touch, which refuse nothing (4.3 of `docs/spec/check.md`).

use ports::MemoryProjects;

use super::{FOLDER, engine, history, judged};
use crate::check::Unjudged;
use crate::spell::Refused;

/// Returns the text of a statement that nests past the bound, which caps the file that holds it.
fn deep() -> String {
    format!("x = {}0{}\n", "(".repeat(1_025), ")".repeat(1_025))
}

/// A file that the change adds or changes and that the head does not read whole refuses the check, each named in the order of the paths; one that the change does not touch refuses nothing.
///
/// Scenario: the base holds `old.py`, which the grammar refuses, and `bad.py` and `nested.py`, plain; the head keeps `old.py` as it is, changes `bad.py` into one that the grammar refuses and `nested.py` into one that nests past the bound, and adds one of each, `new_bad.py` and `new_nested.py`. The check is asked, and its refusal spelled; then of a head that changes nothing but a plain file.
///
/// Expected behavior:
/// - the first is refused as an unread change of the folder, naming `bad.py`, `nested.py`, `new_bad.py` and `new_nested.py`, and not `old.py`; spelled, its files are joined by `, ` and counted;
/// - the second runs, and its profile counts `old.py` as not admitted.
#[test]
fn a_file_that_the_change_touches_and_that_is_not_read_whole_refuses_the_check() {
    let deep = deep();
    let base = [
        ("shop/__init__.py", ""),
        ("shop/old.py", "def (\n"),
        ("shop/bad.py", "x = 1\n"),
        ("shop/nested.py", "y = 1\n"),
    ];
    let head = [
        ("shop/__init__.py", ""),
        ("shop/old.py", "def (\n"),
        ("shop/bad.py", "def (\n"),
        ("shop/nested.py", deep.as_str()),
        ("shop/new_bad.py", "def (\n"),
        ("shop/new_nested.py", deep.as_str()),
    ];
    let mut quiet = base.to_vec();
    quiet[2] = ("shop/bad.py", "x = 2\n");
    let touched = engine(&head, history(&base, &head), MemoryProjects::new());
    let untouched = engine(&quiet, history(&base, &quiet), MemoryProjects::new());

    let refused = judged(&touched).unwrap_err();
    let profile = judged(&untouched).unwrap().profile;

    let files = ["bad", "nested", "new_bad", "new_nested"].map(|name| format!("shop/{name}.py"));
    assert_eq!(
        refused,
        Unjudged::UnreadChange {
            folder: FOLDER.to_owned(),
            files: files.to_vec(),
        }
    );
    let spelled = Refused::unjudged(FOLDER, refused).refusal;
    assert_eq!(spelled.details()["files"], files.join(", "));
    assert_eq!(spelled.details()["count"], "4");
    assert_eq!(profile.unread().not_admitted(), ["shop/old.py"]);
}
