// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a guide names as holding a rule: which spans are read, which names
//! the tree holds, and what a name that it does not hold is found as.

use pulldown_cmark::Options;

use super::{Names, defined, lints, named, unmet};
use crate::stages::guides::Scope;
use crate::stages::guides::claims::findings;
use crate::stages::guides::stub::{Stub, context};
use crate::stages::guides::tree::Tree;

/// A root manifest whose workspace names one lint of the compiler and one of Clippy.
const MANIFEST: &str = "[workspace]\nmembers = []\n\n[workspace.lints.rust]\nmissing_docs = \"deny\"\n\n[workspace.lints.clippy]\npedantic = { level = \"deny\", priority = -1 }\nunwrap_used = \"deny\"\n";

/// The names that `text` gives as holding a rule, each with its line.
fn read(text: &str) -> Vec<(u32, String)> {
    named(text, Options::empty())
}

/// A name with its line, as [`read`] gives it.
fn at(line: u32, name: &str) -> (u32, String) {
    (line, name.to_owned())
}

/// The tree and the machine of a repository that holds `files`, each by its path from the top.
fn holding(files: &[(&'static str, &'static str)]) -> (Tree, Stub) {
    let tree = Tree {
        entries: files.iter().map(|(path, _)| (*path).to_owned()).collect(),
        ..Tree::default()
    };
    let stub = Stub {
        files: files.to_vec(),
        ..Stub::default()
    };
    (tree, stub)
}

/// A name is read after the words `held by`, on their line, when it is one identifier in small letters with a `_`.
///
/// Scenario: a rule of one line names a key before the words; after them a test, a test with `()`, a path, a lint id, a type, a constant, a word with no `_`, a name with `::`, a name that opens with a digit and a name that ends with `_`.
///
/// Expected behavior:
/// - the test, the test without its `()` and the name that ends with `_` are read, each at line 3;
/// - the key before the words and each span of another form are not.
#[test]
fn a_name_is_read_after_the_words_on_their_line_when_it_has_a_function_s_form() {
    let text = "A part.\n\n- **A key, `format_version`, is read plain,** so that one rule reads it. Held by `a_key_is_read_plain`, by `a_key_given_twice_is_refused()`, in `src/read/tests.rs`, by MAP-001, `Reader`, `KEYS_READ`, `pytest`, `formats::read_plain`, `2_keys` and the tests that open with `a_key_is_`.\n";

    assert_eq!(
        read(text),
        [
            at(3, "a_key_is_read_plain"),
            at(3, "a_key_given_twice_is_refused"),
            at(3, "a_key_is_"),
        ]
    );
}

/// The words are read in either case and as words of their own, and a name stands on their line.
///
/// Scenario: a paragraph says `held by` in small letters in the middle of a sentence, and a second says `Held By`; a third says `upheld by`, and a fourth `held bygone`; a fifth of two lines, which is no table, says the words on its first line and names a test on each line; a sixth names a test and says the words after it.
///
/// Expected behavior:
/// - the names after the words in small letters and in capitals are read;
/// - `upheld by` and `held bygone` are not the words, and their names are not read;
/// - of the paragraph of two lines the name on the words' own line is read, and the one on the next line is not;
/// - a name before the words is not read.
#[test]
fn the_words_are_read_in_either_case_as_words_of_their_own_and_a_name_stands_on_their_line() {
    let text = "For a row, held by `a_row_has_a_case`.\n\nHeld By `a_row_names_its_hub`.\n\nA ruling upheld by `a_court_of_two`.\n\nA rule held bygone by `a_time_long_past`.\n\nHeld by `a_first_line_holds`, and\nby `a_second_line_holds`.\n\nThe test `a_name_stands_before` is what this is held by.\n";

    assert_eq!(
        read(text),
        [
            at(1, "a_row_has_a_case"),
            at(3, "a_row_names_its_hub"),
            at(9, "a_first_line_holds"),
        ]
    );
}

/// The cells of the column that the words head are read, and no cell of another column.
///
/// Scenario: a table of two columns whose second is headed `Held by`: a row names a key in its first cell and a test in its second; a row says the words in its second cell before a test; a row names a test in its first cell alone. Then a table of four columns whose last is headed `held by`, in small letters, with a test in its third cell and one in its last.
///
/// Expected behavior:
/// - of the first table, the test of the first row's second cell is read at line 3, and the key of its first cell is not;
/// - the test after the words in the second row is read once, at line 4;
/// - the test in the first cell of the third row is not read;
/// - of the second table, the test of the last cell is read at line 9, and the one of the third cell is not.
#[test]
fn the_cells_of_the_column_that_the_words_head_are_read_and_no_other_column_s() {
    let text = "| Rule | Held by |\n|---|---|\n| A key, `format_version`, is plain | `a_cell_names_a_test` |\n| Another | `OUT-003`, held by `a_cell_says_the_words` |\n| `a_first_cell_names_one` shows it | nothing yet |\n\n| Rule | In Rust | Exemplar | held by |\n|---|---|---|:--|\n| A rule | a form | `an_exemplar_is_shown` | `a_last_cell_names_a_test` |\n";

    assert_eq!(
        read(text),
        [
            at(3, "a_cell_names_a_test"),
            at(4, "a_cell_says_the_words"),
            at(9, "a_last_cell_names_a_test"),
        ]
    );
}

/// A block is a table by its second line, the words head a column only when a heading's cell is the words alone, and nothing of a code block or of front matter is read.
///
/// Scenario: two lines with `|` and no rule under the first; three lines whose second holds `|` and spaces alone; a table whose heading's cell says `What it is held by`; a table of three columns with a test in the cell after the words' column; then a fenced code block, and a skill's index whose front matter says the words, each naming a test after them.
///
/// Expected behavior:
/// - the lines with no rule, and those with a second line of `|` alone, are no table, and their names are not read;
/// - the heading that says more than the words heads no column;
/// - a name in the column after the words' is not read;
/// - nothing of the code block or of the front matter is read.
#[test]
fn a_table_is_known_by_its_rule_and_its_heading_and_a_code_block_and_front_matter_are_not_read() {
    let lines = "| Rule | Held by |\n| A row | `a_line_under_no_rule` |\n";
    let wordy = "| Rule | What it is held by |\n|---|---|\n| A row | `a_cell_under_more_words` |\n";
    let bars = "| Rule | Held by |\n|   |   |\n| A row | `a_line_under_a_row_of_bars` |\n";
    let third = "| Rule | Held by | Exemplar |\n|---|---|---|\n| A row | nothing yet | `a_cell_of_the_third_column` |\n";
    let code = "```text\nHeld by `a_block_of_code`.\n```\n";
    let index = "---\nname: probe\ndescription: \"Held by `a_front_matter_line`. Use when probing.\"\n---\n\n# Probe\n";

    assert_eq!(read(lines), Vec::new());
    assert_eq!(read(wordy), Vec::new());
    assert_eq!(read(bars), Vec::new());
    assert_eq!(read(third), Vec::new());
    assert_eq!(read(code), Vec::new());
    assert_eq!(
        named(index, Options::ENABLE_YAML_STYLE_METADATA_BLOCKS),
        Vec::new()
    );
}

/// A function is what follows `fn` or `def` as a word of its own.
///
/// Scenario: a Rust text holds a test, a public function, a constant function with a generic, a function pointer's type, a word that ends with `fn`, and a function named in a comment; a Python text holds a test, a method, a word that opens with `def` and one that ends with it.
///
/// Expected behavior:
/// - the Rust text defines the test, the two functions and the one in the comment, in the text's order, and nothing for the pointer's type or the word;
/// - the Python text defines the test and the method, and nothing for the two words.
#[test]
fn a_function_is_what_follows_fn_or_def_as_a_word_of_its_own() {
    let rust = "#[test]\nfn a_test_holds() {}\npub fn run(x: u8) {}\npub(crate) const fn the_width<T>() -> u8 { 0 }\ntype Call = fn(u8) -> u8;\nlet often = \"dfn x\";\n// fn an_old_name() {}\n";
    let python = "def test_the_package_states_its_version():\n    pass\n\nclass Probe:\n    async def a_method(self):\n        undefined = define (1)\n        self.undef (2)\n";

    assert_eq!(
        defined(rust, "fn"),
        ["a_test_holds", "run", "the_width", "an_old_name"]
    );
    assert_eq!(
        defined(python, "def"),
        ["test_the_package_states_its_version", "a_method"]
    );
}

/// The lints of the workspace are the keys of each table of `[workspace.lints]` in the root manifest.
///
/// Scenario: a manifest whose workspace names a lint of the compiler and a group and a lint of Clippy; a manifest with a crate's own `[lints]` and no workspace's; a text that is no TOML; and a manifest whose `lints` is no table.
///
/// Expected behavior:
/// - the first names the three, sorted;
/// - each of the others names none.
#[test]
fn the_lints_of_the_workspace_are_the_keys_of_each_table_of_workspace_lints() {
    let named: Vec<String> = lints(MANIFEST).into_iter().collect();

    assert_eq!(named, ["missing_docs", "pedantic", "unwrap_used"]);
    assert!(
        lints("[package]\nname = \"a\"\n\n[lints.clippy]\nunwrap_used = \"deny\"\n").is_empty()
    );
    assert!(lints("[workspace").is_empty());
    assert!(lints("[workspace]\nlints = 1\n").is_empty());
}

/// The names of a tree are the functions of its Rust and Python files outside `upstream/`, and the lints of its root manifest.
///
/// Scenario: a tree holds a Rust test file of a crate, a law of a tool, a test and a stub of the Python member, a test of a copy under `upstream/`, a text file that holds a function, a folder named for a crate's file, and the root manifest; its names are read, and nine names are asked of them.
///
/// Expected behavior:
/// - the Rust test, the law, the Python test and the stub's function are held, and so is the lint of the manifest;
/// - the test of the copy under `upstream/`, the function of the text file, a name that only opens a function's name, and a name that the tree lacks are not held;
/// - a name that ends with `_` is held when a function's name opens with it, and not when only a lint's does.
#[test]
fn the_names_of_a_tree_are_its_functions_outside_upstream_and_its_workspace_s_lints() {
    let (mut tree, stub) = holding(&[
        ("Cargo.toml", MANIFEST),
        (
            "crates/formats/src/tests.rs",
            "#[test]\nfn a_line_is_read_whole() {}\n",
        ),
        (
            "tools/model/src/laws.rs",
            "pub fn no_answer_depends_on_order() {}\n",
        ),
        (
            "python/tests/test_version.py",
            "def test_the_version_is_stated():\n    pass\n",
        ),
        (
            "python/src/ordy/__init__.pyi",
            "def a_stub_states_it() -> None: ...\n",
        ),
        (
            "upstream/grimp/tests/test_a.py",
            "def test_only_a_copy_holds():\n    pass\n",
        ),
        ("docs/notes.txt", "fn a_text_file_holds() {}\n"),
    ]);
    tree.entries.insert("crates/formats/src".to_owned());

    let names = Names::read(&tree, &context(), &stub);

    for held in [
        "a_line_is_read_whole",
        "no_answer_depends_on_order",
        "test_the_version_is_stated",
        "a_stub_states_it",
        "unwrap_used",
        "a_line_is_",
    ] {
        assert!(names.holds(held), "{held}");
    }
    for lacking in [
        "test_only_a_copy_holds",
        "a_text_file_holds",
        "a_line_is_read",
        "a_line_is_read_in_part",
        "unwrap_",
    ] {
        assert!(!names.holds(lacking), "{lacking}");
    }
}

/// A name that the tree does not hold is a finding at its line, and an opening that no function's name has is one of its own wording.
///
/// Scenario: the names of a tree with one test and one lint are asked for a test that it holds, a lint that it holds, a test that it lacks at line 5, and an opening that no function's name has at line 7.
///
/// Expected behavior:
/// - the two that are held give nothing;
/// - the test that it lacks is one `GUIDE-001` finding at line 5, which names it, where a function is sought and where a lint is;
/// - the opening is one at line 7, which says that no function's name opens with it.
#[test]
fn a_name_that_the_tree_does_not_hold_is_a_finding_at_its_line() {
    let names = Names {
        functions: ["a_line_is_read_whole".to_owned()].into(),
        lints: ["unwrap_used".to_owned()].into(),
    };
    let asked = [
        at(3, "a_line_is_read_whole"),
        at(4, "unwrap_used"),
        at(5, "a_line_is_read_in_part"),
        at(7, "a_page_is_"),
    ];

    let found: Vec<String> = unmet("crates/formats/AGENTS.md", &asked, &names)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            "[GUIDE-001] crates/formats/AGENTS.md:5: `a_line_is_read_in_part` is named after `held by`, and nothing of that name is there: no Rust or Python file of the repository, outside `upstream/`, defines a function `a_line_is_read_in_part`, and `[workspace.lints]` of the root `Cargo.toml` names no such lint. — fix: Name the test, the function or the lint as its source spells it; where nothing holds the rule, say so in words.",
            "[GUIDE-001] crates/formats/AGENTS.md:7: `a_page_is_` is given after `held by` as the opening of names, and no function's name opens with it in a Rust or Python file of the repository, outside `upstream/`. — fix: Name the test, the function or the lint as its source spells it; where nothing holds the rule, say so in words.",
        ]
    );
}

/// The lint judges the names that a hub gives after `held by`, and no name of a hub that says no such words.
///
/// Scenario: a tree holds the root manifest and a crate's test file; a hub in scope names after `held by` a test of that file, a lint of the manifest and a test that no file defines. Then the hub names the test that no file defines in a rule that does not say the words, in a tree whose two files cannot be read.
///
/// Expected behavior:
/// - the first hub gives one finding, for the test that no file defines, at its line 5;
/// - the second gives none.
#[test]
fn the_lint_judges_a_hub_s_names_after_the_words() {
    let files = [
        ("Cargo.toml", MANIFEST),
        (
            "crates/formats/src/tests.rs",
            "#[test]\nfn a_line_is_read_whole() {}\n",
        ),
    ];
    let (mut tree, stub) = holding(&files);
    tree.hubs.insert(
        "crates/formats".to_owned(),
        "A part.\n\n## Rules\n\n- **A rule.** Held by `a_line_is_read_whole`, `unwrap_used` and `a_line_is_read_in_part`.\n".to_owned(),
    );

    let found: Vec<String> = findings(&tree, &Scope::All, &[], &context(), &stub)
        .iter()
        .map(|finding| {
            finding
                .to_string()
                .split(": `")
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();

    assert_eq!(found, ["[GUIDE-001] crates/formats/AGENTS.md:5"]);

    let (mut plain, _) = holding(&files);
    plain.hubs.insert(
        "crates/formats".to_owned(),
        "A part.\n\n## Rules\n\n- **A rule,** as `a_line_is_read_in_part` shows.\n".to_owned(),
    );
    let unreadable = Stub {
        files: files.to_vec(),
        unreadable: vec!["crates/formats/src/tests.rs", "Cargo.toml"],
        ..Stub::default()
    };
    assert_eq!(
        findings(&plain, &Scope::All, &[], &context(), &unreadable),
        Vec::new()
    );
}
