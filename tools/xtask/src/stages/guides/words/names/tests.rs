// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which code span under `## Language` `WORD-002` reads as a code name, and
//! where such a name resolves.

use super::{code_name, findings, holds};
use crate::stages::guides::Scope;
use crate::stages::guides::stub::{Stub, context};
use crate::stages::guides::tree::Tree;

/// The lines that `WORD-002` prints for a tree whose one hub, of `tools`,
/// is `hub`, and which holds `files` beside it.
fn printed(hub: &str, files: Vec<(&'static str, &'static str)>) -> Vec<String> {
    let mut tree = Tree::default();
    tree.hubs.insert("tools".to_owned(), hub.to_owned());
    tree.entries = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    let stub = Stub {
        files,
        ..Stub::default()
    };
    findings(&tree, &Scope::All, &context(), &stub)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A hub of `tools` whose `## Language` names `names`, each in a code span of an owned item.
fn hub(names: &str) -> String {
    format!("The tools.\n\n## Language\n\nOwns:\n\n- **generator**: one entry of {names}.\n")
}

/// A span has a code name's form when it is one identifier with a capital letter or an underscore.
///
/// Scenario: seven spans of that form: a constant, a type, a name with an underscore, one with `()` after it, one with space around it, one that opens with an underscore, and one with a digit; then twelve of another: three plain words in small letters, one of them a keyword; a path; a file's name; a name with `::`; a lint id; a key and its value; a word with a hyphen; a name that opens with a digit; underscores alone; and an empty span.
///
/// Expected behavior:
/// - each of the seven is a code name, read without its `()` and its spaces;
/// - none of the twelve is.
#[test]
fn a_span_has_a_code_name_s_form_when_it_is_one_identifier_with_a_capital_or_an_underscore() {
    for (span, name) in [
        ("GENERATORS", "GENERATORS"),
        ("Outcome", "Outcome"),
        ("next_actions", "next_actions"),
        ("from_metadata()", "from_metadata"),
        (" Finding ", "Finding"),
        ("_private", "_private"),
        ("Sha256", "Sha256"),
    ] {
        assert_eq!(code_name(span), Some(name), "{span}");
    }
    for span in [
        "verify",
        "application",
        "mod",
        "src/stages/",
        "PIN.toml",
        "formats::Output",
        "MAP-001",
        "Key: value",
        "port-suite",
        "9Lives",
        "__",
        "",
    ] {
        assert_eq!(code_name(span), None, "{span}");
    }
}

/// A text holds a name as a whole identifier, and never as a part of a longer one.
///
/// Scenario: a line of Rust that defines a constant, calls a method and holds a key in a string.
///
/// Expected behavior:
/// - the constant, the method and the key are held;
/// - the start of a name, the end of one, and a name in another case are not.
#[test]
fn a_text_holds_a_name_as_a_whole_identifier() {
    let text = "pub const GENERATORS: u8 = line.next_actions(); fields.insert(\"format_version\");";

    for name in ["GENERATORS", "next_actions", "format_version"] {
        assert!(holds(text, name), "{name}");
    }
    for name in ["GENERATOR", "actions", "generators", "format"] {
        assert!(!holds(text, name), "{name}");
    }
}

/// A code name under `## Language` resolves in a source of the hub's own part, and a name that no such source holds is a finding.
///
/// Scenario: the hub of `tools` names four code names under `## Language`: one that a source of the tool defines, one that a source holds in a string, one that no file holds, and one that only a source under `crates` holds.
///
/// Expected behavior:
/// - the first two give nothing;
/// - the third and the fourth are each a finding at the hub's line 7, which names the part and what to do.
#[test]
fn a_code_name_resolves_in_a_source_of_the_hub_s_own_part() {
    let lines = printed(
        &hub("`GENERATORS`, `format_version`, `Missing` and `Elsewhere`"),
        vec![
            (
                "tools/xtask/src/gen.rs",
                "pub const GENERATORS: u8 = 0;\nlet key = \"format_version\";\n",
            ),
            ("crates/formats/src/lib.rs", "pub struct Elsewhere;\n"),
        ],
    );

    assert_eq!(
        lines,
        [
            "[WORD-002] tools/AGENTS.md:7: `Missing`, under `## Language`, has a code name's form, and no source of this hub's part, `tools/` outside its tests, holds it as an identifier. — fix: Name the item as the code spells it; or, when the word names no code, write it without the code span.",
            "[WORD-002] tools/AGENTS.md:7: `Elsewhere`, under `## Language`, has a code name's form, and no source of this hub's part, `tools/` outside its tests, holds it as an identifier. — fix: Name the item as the code spells it; or, when the word names no code, write it without the code span.",
        ]
    );
}

/// A name that only a test, a comment or a file that is no source holds does not resolve, and a Python source is read like a Rust one.
///
/// Scenario: the hub of `tools` names five code names. One is held only by a file under a `tests` folder; one only by a `tests.rs`; one only by a comment line of a Rust source; one only by a Markdown page; and one by a line of a Python source that is no comment, beside a comment line of that file that holds a sixth name, which the hub names too.
///
/// Expected behavior:
/// - the name that the Python source holds gives nothing;
/// - the five others are each a finding.
#[test]
fn a_name_that_only_a_test_a_comment_or_a_page_holds_does_not_resolve() {
    let lines = printed(
        &hub("`InTests`, `InTestsFile`, `InComment`, `InPage`, `in_python` and `PyComment`"),
        vec![
            ("tools/xtask/tests/verify/a.rs", "struct InTests;\n"),
            ("tools/xtask/src/a/tests.rs", "struct InTestsFile;\n"),
            (
                "tools/xtask/src/b.rs",
                "    // InComment is gone\n/// InComment was here\nfn other() {}\n",
            ),
            ("tools/notes.md", "InPage\n"),
            (
                "tools/scripts/run.py",
                "# PyComment is gone\nin_python = 1\n",
            ),
        ],
    );

    let named: Vec<&str> = lines
        .iter()
        .filter_map(|line| line.split('`').nth(1))
        .collect();
    assert_eq!(
        named,
        ["InTests", "InTestsFile", "InComment", "InPage", "PyComment"]
    );
}

/// A hub with no code name under `## Language`, and a name outside that section, is not judged.
///
/// Scenario: the hub of `tools` names a code name that no source holds in its rules, and under `## Language` only a plain word, a path and a keyword in code spans.
///
/// Expected behavior:
/// - nothing is found.
#[test]
fn a_name_outside_the_section_and_a_plain_word_inside_it_are_not_judged() {
    let lines = printed(
        "The tools.\n\n## Rules\n\n- names `Missing`.\n\n## Language\n\nOwns:\n\n- **stage**: one part of `verify`, under `src/stages/`.\n\nNever says: `mod`.\n",
        Vec::new(),
    );

    assert_eq!(lines, Vec::<String>::new());
}
