// SPDX-License-Identifier: MIT OR Apache-2.0
use std::path::Path;

use serde_json::json;

use super::{ATTRIBUTES, READ_ALL, RULES, View};

/// A view holds its rules, its attributes, the file and each document once.
///
/// Scenario: a view is made of one rule, the file `crates/a/src/lib.rs`
/// and two documents, the second at the file's own path.
///
/// Expected behavior:
/// - the view holds four files, in this order: the rules, as one line of
///   JSON that is a list of the one rule; the attributes, which declare
///   every file neither generated nor vendored; the file; and the first
///   document;
/// - the document at the file's path is not taken: the file's text stands.
#[test]
fn a_view_holds_its_rules_its_attributes_the_file_and_each_document_once() {
    let rule = json!({"name": "R-1", "where": "crates/a/src/lib.rs"});
    let documents = [
        ("crates/AGENTS.md".to_owned(), "The crates.\n".to_owned()),
        (
            "crates/a/src/lib.rs".to_owned(),
            "Another text.\n".to_owned(),
        ),
    ];

    let view = View::of(
        vec![rule],
        "crates/a/src/lib.rs",
        "// The file.\n",
        &documents,
    );

    let held: Vec<(&str, &str)> = view
        .files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    assert_eq!(
        held,
        [
            (
                ".perch/rules/asked.yaml",
                "[{\"name\":\"R-1\",\"where\":\"crates/a/src/lib.rs\"}]\n"
            ),
            (
                ".gitattributes",
                "* -linguist-generated -linguist-vendored\n"
            ),
            ("crates/a/src/lib.rs", "// The file.\n"),
            ("crates/AGENTS.md", "The crates.\n"),
        ]
    );
    assert_eq!((RULES, ATTRIBUTES), (held[0].0, held[1].0));
    assert_eq!(READ_ALL, held[1].1);
}

/// A view's folder is named for its paths and its texts.
///
/// Scenario: three views of the file `src/lib.rs` under no rule: two of
/// the same text, and one of another text at the same path.
///
/// Expected behavior:
/// - the two views of the same text have one folder, directly under
///   `views` in the scratch folder;
/// - the view of another text has another folder.
#[test]
fn a_view_s_folder_is_named_for_its_paths_and_its_texts() {
    let scratch = Path::new("/r/target/xtask/semantic");
    let of = |text: &str| View::of(Vec::new(), "src/lib.rs", text, &[]).folder(scratch);

    assert_eq!(of("// One.\n"), of("// One.\n"));
    assert_eq!(
        of("// One.\n").parent(),
        Some(Path::new("/r/target/xtask/semantic/views"))
    );
    assert_ne!(of("// One.\n"), of("// Two.\n"));
}
