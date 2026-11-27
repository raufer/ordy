// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which names a tree holds, what a holder that it does not hold is found
//! as, and which guides the lint asks.

use std::collections::BTreeSet;

use super::given::{MANIFEST, holding, opening, whole};
use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::stages::guides::Scope;
use crate::stages::guides::claims::held::{Names, findings, lints, unmet};
use crate::stages::guides::roster::{Guide, Kind};
use crate::stages::guides::stub::{Stub, context};

/// A crate's file of tests, with one test and, on a line that is a comment, an older one.
const TESTS: (&str, &str) = (
    "crates/formats/src/tests.rs",
    "#[test]\nfn a_line_is_read_whole() {}\n    // fn an_older_test_of_lines() {}\n",
);

/// A file in which a macro is given the name of the test that it makes.
const MADE: (&str, &str) = (
    "tools/model/src/laws/apart.rs",
    "a_test_for_each_fault! {\n    a_reading_is_red_where_a_pair_is_swapped => SwapsMembers;\n}\n",
);

/// The heads of `found`: each finding up to the name that it gives.
fn heads(found: &[crate::finding::Finding]) -> Vec<String> {
    found
        .iter()
        .map(|finding| {
            let line = finding.to_string();
            line.split("` is given")
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

/// How many times `stub` was asked to read the file at `path`.
fn asked(stub: &Stub, path: &str) -> usize {
    stub.asked
        .lock()
        .map_or(0, |asked| asked.iter().filter(|read| *read == path).count())
}

/// A context like [`context`], whose change is the one path `path`, modified.
fn changing(path: &str) -> Context {
    Context {
        change: Change::Known {
            base: "main".to_owned(),
            from: "0123456789ab".to_owned(),
            paths: vec![Changed {
                path: path.to_owned(),
                deleted: false,
            }],
        },
        ..context()
    }
}

/// A name resolves when a line of code of a Rust or Python file outside `upstream/` holds it as a whole identifier, and a lint when the workspace's table names it.
///
/// Scenario: a tree holds a Rust file of tests with a test and, on a line that is a comment, an older one; a file in which a macro is given a test's name; a Python test with a comment that names another; a stub; a test of a copy under `upstream/`; a text file that holds a function; and the root manifest. Its names are read, and eleven names are asked of them whole.
///
/// Expected behavior:
/// - the Rust test, the test that the macro is given, the Python test and the stub's function are held, and so is the lint of the manifest;
/// - the two names that only a comment holds, the test of the copy under `upstream/` and the function of the text file are not held;
/// - a name that only opens an identifier, and one that an identifier only opens, are not held.
#[test]
fn a_name_resolves_when_a_line_of_code_holds_it_whole_and_a_lint_when_the_table_names_it() {
    let (tree, stub) = holding(&[
        ("Cargo.toml", MANIFEST),
        TESTS,
        MADE,
        (
            "python/tests/test_version.py",
            "def test_the_version_is_stated():\n    pass\n# def test_an_older_version():\n",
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
    let held = [
        "a_line_is_read_whole",
        "a_reading_is_red_where_a_pair_is_swapped",
        "test_the_version_is_stated",
        "a_stub_states_it",
        "unwrap_used",
    ];
    let lacking = [
        "an_older_test_of_lines",
        "test_an_older_version",
        "test_only_a_copy_holds",
        "a_text_file_holds",
        "a_line_is_read",
        "a_line_is_read_whole_and_more",
    ];

    let asked: Vec<_> = held
        .iter()
        .chain(&lacking)
        .map(|name| whole(1, name))
        .collect();

    let names = Names::read(&tree, &context(), &stub, &asked.iter().collect::<Vec<_>>());

    for held in held {
        assert!(names.holds(&whole(1, held)), "{held}");
    }
    for lacking in lacking {
        assert!(!names.holds(&whole(1, lacking)), "{lacking}");
    }
}

/// The lints of the workspace are the keys of each table of `[workspace.lints]` in the root manifest.
///
/// Scenario: a manifest whose workspace names a lint of the compiler, and a group and a lint of Clippy; a manifest with a crate's own `[lints]` and no workspace's; a text that is no TOML; and a manifest whose `lints` is no table.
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

/// An opening resolves when an identifier of the code opens with it, and never by a lint or by an identifier that only holds it further on.
///
/// Scenario: names with the identifiers `a_line_is_read_whole` and `a_zebra_crosses`, and the lint `unwrap_used`, are asked for five openings: `a_line_is_`, the first identifier whole, `a_page_is_`, which sorts between the two identifiers, `unwrap_`, and `line_is_`.
///
/// Expected behavior:
/// - `a_line_is_` and the whole identifier are held;
/// - `a_page_is_`, which no identifier opens with, `unwrap_`, which the lint alone opens with, and `line_is_`, which stands inside an identifier, are not.
#[test]
fn an_opening_resolves_when_an_identifier_opens_with_it_and_never_by_a_lint() {
    let names = Names {
        words: BTreeSet::from([
            "a_line_is_read_whole".to_owned(),
            "a_zebra_crosses".to_owned(),
        ]),
        lints: BTreeSet::from(["unwrap_used".to_owned()]),
    };

    assert!(names.holds(&opening(1, "a_line_is_")));
    assert!(names.holds(&opening(1, "a_line_is_read_whole")));
    assert!(!names.holds(&opening(1, "a_page_is_")));
    assert!(!names.holds(&opening(1, "unwrap_")));
    assert!(!names.holds(&opening(1, "line_is_")));
}

/// A holder that the tree does not hold is a finding at its line, worded for a whole name or for an opening, with the ways to write any other holder.
///
/// Scenario: names with one identifier and one lint are asked for a test and a lint that they hold, a test that they lack at line 5, and an opening that no identifier has at line 7.
///
/// Expected behavior:
/// - the two that are held give nothing;
/// - the test that they lack is one `GUIDE-001` finding at line 5, which names it, where a name is sought and where a lint is;
/// - the opening is one at line 7, which says that no identifier opens with it;
/// - each fix says how a test, a function or a lint is named, the three ways to write any other holder, and what to say where nothing holds the rule.
#[test]
fn a_holder_that_the_tree_does_not_hold_is_a_finding_at_its_line() {
    let names = Names {
        words: BTreeSet::from(["a_line_is_read_whole".to_owned()]),
        lints: BTreeSet::from(["unwrap_used".to_owned()]),
    };
    let asked = [
        whole(3, "a_line_is_read_whole"),
        whole(4, "unwrap_used"),
        whole(5, "a_line_is_read_in_part"),
        opening(7, "a_page_is_"),
    ];
    let fix = " — fix: Name the test, the function or the lint as its source spells it. Write any other holder so that the line says what it is: after its kind, as in the key `…` or the compiler's `…`; with its tool, as `clippy::…`; or before `of` and its file, as a key of a settings file. Where nothing holds the rule, say so in words.";

    let found: Vec<String> = unmet("crates/formats/AGENTS.md", &asked, &names)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            format!(
                "[GUIDE-001] crates/formats/AGENTS.md:5: `a_line_is_read_in_part` is given as what holds a rule, and nothing of that name is there: no line of code in a Rust or Python file of the repository, outside `upstream/`, holds `a_line_is_read_in_part`, and `[workspace.lints]` of the root `Cargo.toml` names no such lint.{fix}"
            ),
            format!(
                "[GUIDE-001] crates/formats/AGENTS.md:7: `a_page_is_` is given as the opening of the names that hold a rule, and no identifier in a line of code in a Rust or Python file of the repository, outside `upstream/`, opens with it.{fix}"
            ),
        ]
    );
}

/// The lint asks each guide for its holders, reads the tree's code once, and not at all for guides that name no holder.
///
/// Scenario: a tree holds the root manifest and a crate's file of tests; two hubs each name, after `held by`, the test of that file and a test that no file defines, and a skill's reference names another that no file defines. Then the two hubs name the same tests in rules that do not say the words, and there is no reference.
///
/// Expected behavior:
/// - the first tree gives three findings, one for each name that no file defines, at its guide and line, the hubs before the reference;
/// - for it the file of tests was read once;
/// - the second tree gives none, and the file of tests was not read.
#[test]
fn the_lint_asks_each_guide_and_reads_the_tree_s_code_once_or_not_at_all() {
    let files = [("Cargo.toml", MANIFEST), TESTS];
    let hubs = |rule: &str| {
        let (mut tree, stub) = holding(&files);
        for folder in ["crates/formats", "tools"] {
            tree.hubs.insert(
                folder.to_owned(),
                format!("A part.\n\n## Rules\n\n- **A rule.** {rule}\n"),
            );
        }
        (tree, stub)
    };
    let reference = Guide {
        path: ".agents/skills/probe/references/a.md".to_owned(),
        kind: Kind::Reference,
        text: "# A reference\n\nHeld by `a_test_that_a_reference_names`.\n".to_owned(),
    };

    let (tree, stub) = hubs("Held by `a_line_is_read_whole` and `a_line_is_read_in_part`.");
    let found = findings(&tree, &Scope::All, &[reference], &context(), &stub);
    let (plain, unasked) = hubs("As `a_line_is_read_whole` and `a_line_is_read_in_part` show.");
    let none = findings(&plain, &Scope::All, &[], &context(), &unasked);

    assert_eq!(
        heads(&found),
        [
            "[GUIDE-001] crates/formats/AGENTS.md:5: `a_line_is_read_in_part",
            "[GUIDE-001] tools/AGENTS.md:5: `a_line_is_read_in_part",
            "[GUIDE-001] .agents/skills/probe/references/a.md:3: `a_test_that_a_reference_names",
        ]
    );
    assert_eq!(asked(&stub, TESTS.0), 1);
    assert_eq!(none, Vec::new());
    assert_eq!(asked(&unasked, TESTS.0), 0);
}

/// A change to a Rust or Python file asks every hub, and any other change the hubs in scope alone.
///
/// Scenario: the hub of `crates/formats` names after `held by` a test that no file defines, and the scope covers `tools` alone. The change is in turn a Rust file, a Python file and a stub under `tools`; then the hub of `tools`, and a manifest; then the changed set is unknown.
///
/// Expected behavior:
/// - for each of the three sources the hub of `crates/formats` is one finding;
/// - for the hub of `tools`, for the manifest, and with the changed set unknown, it is none, since the scope does not cover it.
#[test]
fn a_change_to_a_rust_or_python_file_asks_every_hub_and_any_other_the_hubs_in_scope() {
    let (mut tree, stub) = holding(&[("Cargo.toml", MANIFEST), TESTS]);
    tree.hubs.insert(
        "crates/formats".to_owned(),
        "A part.\n\n## Rules\n\n- **A rule.** Held by `a_line_is_read_in_part`.\n".to_owned(),
    );
    let scope = Scope::Owners(BTreeSet::from(["tools".to_owned()]));
    let found = |context: &Context| heads(&findings(&tree, &scope, &[], context, &stub));

    for source in ["tools/probe.rs", "tools/probe.py", "tools/probe.pyi"] {
        assert_eq!(
            found(&changing(source)),
            ["[GUIDE-001] crates/formats/AGENTS.md:5: `a_line_is_read_in_part"],
            "{source}"
        );
    }
    for other in ["tools/AGENTS.md", "tools/probe/Cargo.toml"] {
        assert_eq!(found(&changing(other)), Vec::<String>::new(), "{other}");
    }
    assert_eq!(found(&context()), Vec::<String>::new());
}

/// Seven rules that are true give nothing, and four that name what no code holds are each a finding.
///
/// Scenario: a tree holds a crate's test, a second test that no rule names whole, a file in which a macro is given the name of a test, and a root manifest whose workspace names the lint `iter_over_hash_type`. Its one hub states eleven rules. Seven are true: a key before `of` and its file; a lint id, then a key after "which reads the key"; the lint, and a key in the next sentence; a lock held by a caller, and a setting that says how long; a lint with its tool, and one after "the compiler's"; the test that the macro is given; and the opening of the second test's name. Four are not: a name that no code holds; the test that is there and, joined by `and`, a second name that no code holds; the lint with its last two letters swapped; and an opening that no name has.
///
/// Expected behavior:
/// - the seven true rules, lines 5 to 11, give no finding;
/// - each of the four others gives one, at lines 12 to 15, for the name that no code holds.
#[test]
fn seven_rules_that_are_true_give_nothing_and_four_that_name_what_no_code_holds_are_found() {
    let manifest =
        "[workspace]\nmembers = []\n\n[workspace.lints.clippy]\niter_over_hash_type = \"deny\"\n";
    let more = (
        "crates/formats/src/more.rs",
        "#[test]\nfn the_width_is_kept_whole() {}\n",
    );
    let (mut tree, stub) = holding(&[("Cargo.toml", manifest), TESTS, MADE, more]);
    tree.hubs.insert(
        "crates/formats".to_owned(),
        "A part.\n\n## Rules\n\n- **A key.** Held by `xfail_strict` of `pyproject.toml`.\n- **An id.** Held by `MAP-002`, which reads the key `may_depend_on`.\n- **A lint.** Held by `iter_over_hash_type`. The key `format_version` is read first.\n- **A lock.** The lock is held by the first caller, and `lock_wait` says how long.\n- **Two lints.** Held by `clippy::needless_pass_by_value`, and by the compiler's `dead_code`.\n- **A macro's test.** Held by `a_reading_is_red_where_a_pair_is_swapped`.\n- **Names.** Held by the tests whose names open with `the_width_is_`.\n- **Gone.** Held by `a_name_that_no_code_holds`.\n- **Half gone.** Held by `a_line_is_read_whole` and `a_second_name_that_no_code_holds`.\n- **Misspelt.** Held by `iter_over_hash_tyep`, which refuses a hash container iterated.\n- **No such names.** Held by the tests whose names open with `a_page_is_`.\n".to_owned(),
    );

    let found = findings(&tree, &Scope::All, &[], &context(), &stub);

    assert_eq!(
        heads(&found),
        [
            "[GUIDE-001] crates/formats/AGENTS.md:12: `a_name_that_no_code_holds",
            "[GUIDE-001] crates/formats/AGENTS.md:13: `a_second_name_that_no_code_holds",
            "[GUIDE-001] crates/formats/AGENTS.md:14: `iter_over_hash_tyep",
            "[GUIDE-001] crates/formats/AGENTS.md:15: `a_page_is_",
        ]
    );
}
