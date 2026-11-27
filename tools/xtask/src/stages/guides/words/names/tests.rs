// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which code span under `## Language` `WORD-002` reads as a code name, and
//! where such a name resolves.

use std::collections::BTreeSet;

use super::{code_name, comment_of, findings, holds, identifiers, underscored};
use crate::stages::guides::Scope;
use crate::stages::guides::stub::{Stub, context};
use crate::stages::guides::tree::Tree;

/// What every finding of the lint gives as its fix.
const FIX: &str = "Name the item as the code spells it; or, when the word names no code, write it without the code span.";

/// The lines that `WORD-002` prints, under `scope`, for a tree that holds
/// each hub of `hubs`, by its folder, and `files` beside them.
fn judged(
    hubs: &[(&str, &str)],
    files: Vec<(&'static str, &'static str)>,
    scope: &Scope,
) -> Vec<String> {
    let mut tree = Tree::default();
    for (folder, hub) in hubs {
        tree.hubs.insert((*folder).to_owned(), (*hub).to_owned());
    }
    tree.entries = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    let stub = Stub {
        files,
        ..Stub::default()
    };
    findings(&tree, scope, &context(), &stub)
        .iter()
        .map(ToString::to_string)
        .collect()
}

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

/// A name is judged by the statement it stands in: the part's own under `Owns`, any part's under `Reads from` and `Translates at`, and not at all under `Never says` and `Synonyms to avoid`.
///
/// Scenario: the hub of `tools` names seven code names under `## Language`. Under `Owns`, one that only a source under `crates` holds. Under `Reads from`, one that a source under `crates` holds and one that no file holds. Under `Translates at`, one that a source under `crates` holds and one that only a file of tests there holds. Under `Never says` and under `Synonyms to avoid`, one each that no file holds.
///
/// Expected behavior:
/// - the name under `Owns` is a finding of the part's own sources, at line 7;
/// - the names that a source under `crates` holds give nothing under `Reads from` and `Translates at`, and the two that no source of the repository holds are each a finding that says so, at lines 9 and 11;
/// - the names under `Never says` and `Synonyms to avoid` give nothing.
#[test]
fn a_name_is_judged_by_the_statement_it_stands_in() {
    let hub = "The tools.\n\n## Language\n\nOwns:\n\n- **stage**: a `StageElsewhere`.\n\nReads from below: `ReadHeld` and `ReadMissing`.\n\nTranslates at: `TranslatedHeld` and `TranslatedInTests`.\n\nNever says: `NeverSaid`.\n\nSynonyms to avoid: `SynonymAvoided`.\n";

    let lines = judged(
        &[("tools", hub)],
        vec![
            (
                "crates/formats/src/lib.rs",
                "pub struct StageElsewhere;\npub struct ReadHeld;\npub struct TranslatedHeld;\n",
            ),
            ("crates/formats/tests/it.rs", "struct TranslatedInTests;\n"),
        ],
        &Scope::All,
    );

    let elsewhere = "under `## Language`, has a code name's form, stands where the hub names another part's code, and no source of the repository, outside its tests, holds it as an identifier.";
    assert_eq!(
        lines,
        [
            format!(
                "[WORD-002] tools/AGENTS.md:7: `StageElsewhere`, under `## Language`, has a code name's form, and no source of this hub's part, `tools/` outside its tests, holds it as an identifier. — fix: {FIX}"
            ),
            format!("[WORD-002] tools/AGENTS.md:9: `ReadMissing`, {elsewhere} — fix: {FIX}"),
            format!("[WORD-002] tools/AGENTS.md:11: `TranslatedInTests`, {elsewhere} — fix: {FIX}"),
        ]
    );
}

/// A part's sources are the files under its folder, and never those of a folder whose name only opens with the part's.
///
/// Scenario: the hub of `crates/a` owns a word whose item names a code name, which only a source of `crates/ab` holds.
///
/// Expected behavior:
/// - the name is a finding: `crates/ab/` is no part of `crates/a/`.
#[test]
fn a_part_s_sources_are_under_its_folder_and_not_under_one_that_opens_with_its_name() {
    let owner = hub("`OnlyInAb`");

    let lines = judged(
        &[("crates/a", owner.as_str())],
        vec![("crates/ab/src/lib.rs", "pub struct OnlyInAb;\n")],
        &Scope::All,
    );

    assert_eq!(
        lines,
        [format!(
            "[WORD-002] crates/a/AGENTS.md:7: `OnlyInAb`, under `## Language`, has a code name's form, and no source of this hub's part, `crates/a/` outside its tests, holds it as an identifier. — fix: {FIX}"
        )]
    );
}

/// Only the hubs that the change judges are held: a name of a hub out of scope gives nothing.
///
/// Scenario: the hubs of `tools` and of `docs` each name a code name that no file holds; the change judges the root and `tools`.
///
/// Expected behavior:
/// - one finding, at the hub of `tools`;
/// - the hub of `docs`, out of scope, gives none.
#[test]
fn only_the_hubs_that_the_change_judges_are_held() {
    let scope = Scope::Owners(BTreeSet::from([String::new(), "tools".to_owned()]));
    let (here, there) = (hub("`MissingHere`"), hub("`MissingThere`"));

    let lines = judged(
        &[("tools", here.as_str()), ("docs", there.as_str())],
        Vec::new(),
        &scope,
    );

    let places: Vec<&str> = lines
        .iter()
        .filter_map(|line| line.split(": ").next())
        .collect();
    assert_eq!(places, ["[WORD-002] tools/AGENTS.md:7"]);
}

/// A name that only a file that git ignores holds does not resolve: the tree is what git holds.
///
/// Scenario: the hub of `python` reads a code name from another part, which one file holds: a module of a virtual environment under `python/.venv`. The tree is read first in a repository where git names that folder as ignored, then on a machine where git names no repository.
///
/// Expected behavior:
/// - where git ignores the folder, the name is a finding at the hub's line 7;
/// - where git names no repository, the file is of the tree and the name resolves.
#[test]
fn a_name_that_only_an_ignored_file_holds_does_not_resolve() {
    let files = vec![
        (
            "crates/map.toml",
            include_str!("../../../../../../../crates/map.toml"),
        ),
        (
            "python/AGENTS.md",
            "The member.\n\n## Language\n\nOwns: no word.\n\nReads from the package: `VenvOnlyName`.\n",
        ),
        ("python/.venv/lib/pkg/mod.py", "VenvOnlyName = 1\n"),
    ];
    let printed = |git: Vec<(&'static str, &'static str)>| {
        let machine = Stub {
            files: files.clone(),
            git,
            ..Stub::default()
        };
        let tree = Tree::read(&context(), &machine).unwrap_or_else(|failed| panic!("{failed}"));
        findings(&tree, &Scope::All, &context(), &machine)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
    };

    let ignored = printed(vec![
        ("git rev-parse --show-toplevel", "/r\n"),
        (
            "git -c core.ignoreCase=false ls-files -z --others --ignored --exclude-standard --directory",
            "python/.venv/\0",
        ),
    ]);
    let unasked = printed(Vec::new());

    assert_eq!(
        ignored,
        [format!(
            "[WORD-002] python/AGENTS.md:7: `VenvOnlyName`, under `## Language`, has a code name's form, stands where the hub names another part's code, and no source of the repository, outside its tests, holds it as an identifier. — fix: {FIX}"
        )]
    );
    assert_eq!(unasked, Vec::<String>::new());
}

/// The identifiers of a text are its runs of ASCII letters, digits and `_`, and those that hold a `_` are found each once, in order.
///
/// Scenario: a text whose first and last words hold a `_`, with between them a word of several `_`, a word with none, a number, a word that opens with `_` and one that ends with it, a lone `_`, and a word against a letter past ASCII; and an empty text.
///
/// Expected behavior:
/// - the identifiers are each run, in order, a run of digits among them, and the letter past ASCII parts two;
/// - the identifiers with a `_` are those of them that hold one, each once and in the same order, the first and the last of the text among them;
/// - an empty text gives none of either.
#[test]
fn the_identifiers_of_a_text_are_its_runs_and_those_with_an_underscore_are_found_once_each() {
    let text = "a_b(c_d_e, word 42 _open shut_ _ é_f) g_h";

    let all: Vec<&str> = identifiers(text).collect();
    let marked: Vec<&str> = underscored(text).collect();

    assert_eq!(
        all,
        [
            "a_b", "c_d_e", "word", "42", "_open", "shut_", "_", "_f", "g_h"
        ]
    );
    assert_eq!(marked, ["a_b", "c_d_e", "_open", "shut_", "_", "_f", "g_h"]);
    assert_eq!(identifiers("").count(), 0);
    assert_eq!(underscored("").count(), 0);
}

/// A file is a source by its ending, and its ending says what opens a comment line.
///
/// Scenario: a Rust file, a Python file, a stub, and four files that are none: a manifest, a text, a file with no ending, and a folder.
///
/// Expected behavior:
/// - the Rust file's comment opens with `//`, and the Python file's and the stub's with `#`;
/// - the four others are no source.
#[test]
fn a_file_is_a_source_by_its_ending_which_says_what_opens_a_comment_line() {
    assert_eq!(comment_of("crates/formats/src/lib.rs"), Some("//"));
    assert_eq!(comment_of("python/tests/test_a.py"), Some("#"));
    assert_eq!(comment_of("python/src/ordy/__init__.pyi"), Some("#"));
    for other in [
        "Cargo.toml",
        "docs/notes.txt",
        "LICENSE",
        "crates/formats/src/",
    ] {
        assert_eq!(comment_of(other), None, "{other}");
    }
}
