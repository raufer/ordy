// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the format, the lints, the types and the boundaries read from
//! their tools' own words.

use super::given::{context, lines};
use crate::stages::python::boundaries::{Broken, broken, unparsed};
use crate::stages::python::{format, lint, types};

/// Each file that ruff would lay out again is one finding, at its first change.
///
/// Scenario: `ruff format --diff` prints two hunks for one file, the first
/// at line 25 after three lines of context, and one hunk for a second file
/// whose first line changes; a removed line of the first file reads like a
/// heading.
///
/// Expected behavior:
/// - the first file has one finding, at line 28, and the second at line 1;
/// - each path is given from the repository's root;
/// - the removed line that reads like a heading opens no third file.
#[test]
fn each_file_that_ruff_would_lay_out_again_is_one_finding_at_its_first_change() {
    let stdout = "--- src/importa/version.py\n+++ src/importa/version.py\n@@ -25,6 +25,8 @@\n \n \n import os\n+\n+\n def planted(value):\n@@ -40,3 +42,3 @@\n a\n--- not a heading\n+b\n--- tests/test_version.py\n+++ tests/test_version.py\n@@ -1,2 +1,2 @@\n-x=1\n+x = 1\n\n1 file would be reformatted\n";

    assert_eq!(
        lines(&format::findings(stdout, &context())),
        [
            "[ruff-format] python/src/importa/version.py:28: The file is not laid out as `ruff format` lays it out. — fix: Run `uv run ruff format` in `python`.",
            "[ruff-format] python/tests/test_version.py:1: The file is not laid out as `ruff format` lays it out. — fix: Run `uv run ruff format` in `python`.",
        ]
    );
    assert_eq!(format::findings("", &context()), []);
}

/// A file that ruff cannot parse is one finding at the line ruff gives.
///
/// Scenario: ruff's standard error names one file twice as failed to parse,
/// at lines 27 and 30, then says how many files it left; a second text holds
/// a line that names no line number.
///
/// Expected behavior:
/// - the file has one finding, at line 27, with ruff's message;
/// - a line with no line number gives no finding.
#[test]
fn a_file_that_ruff_cannot_parse_is_one_finding_at_the_line_ruff_gives() {
    let stderr = "error: Failed to parse src/importa/version.py:27:12: Expected an expression\nerror: Failed to parse src/importa/version.py:30:1: Unexpected indentation\n2 files already formatted\n";

    assert_eq!(
        lines(&format::unparsed(stderr, &context())),
        [
            "[ruff-format] python/src/importa/version.py:27: The file does not parse: Expected an expression. — fix: Correct the code at that line as the message says; `uv run ruff format --diff` in `python` prints the whole of it."
        ]
    );
    assert_eq!(
        format::unparsed("error: Failed to parse the configuration\n", &context()),
        []
    );
}

/// Each diagnostic of ruff is a finding under ruff's own code.
///
/// Scenario: ruff prints three diagnostics as JSON: one with a code and a
/// fix that it names, one with a code and no fix, and one with neither a
/// code nor a row; then it prints text that is no JSON.
///
/// Expected behavior:
/// - each is a finding at its file, from the root, and its row;
/// - the first carries ruff's code and the fix that ruff names, the second
///   its code and the command that explains it, the third the stage's name
///   and line 1;
/// - text that is no JSON holds no finding.
#[test]
fn each_diagnostic_of_ruff_is_a_finding_under_ruff_s_own_code() {
    let stdout = r#"[
      {"code":"F401","filename":"/r/python/src/importa/version.py","location":{"column":8,"row":27},
       "message":"`os` imported but unused","fix":{"applicability":"safe","message":"Remove unused import: `os`"}},
      {"code":"E402","filename":"/r/python/src/importa/version.py","location":{"column":1,"row":28},
       "message":"Module level import not at top of file","fix":null},
      {"code":null,"filename":"/r/python/tests/test_version.py","message":"Expected an expression","fix":null}
    ]"#;

    assert_eq!(
        lines(&lint::findings(stdout, &context())),
        [
            "[F401] python/src/importa/version.py:27: `os` imported but unused. — fix: Remove unused import: `os`.",
            "[E402] python/src/importa/version.py:28: Module level import not at top of file. — fix: Correct the code as the message says; `uv run ruff rule E402` in `python` explains it.",
            "[ruff] python/tests/test_version.py:1: Expected an expression. — fix: Correct the code as the message says.",
        ]
    );
    assert_eq!(lint::findings("All checks passed!\n", &context()), []);
    assert_eq!(lint::findings("", &context()), []);
}

/// Each error and each warning of pyright is a finding under its rule.
///
/// Scenario: pyright prints four diagnostics as JSON: an error with a rule
/// at its line 26, counted from 0, whose message runs over two lines; a
/// warning with no rule; an information; and an error with no range.
///
/// Expected behavior:
/// - the error is a finding at line 27, under its rule, its message on one
///   line;
/// - the warning is a finding under the stage's name;
/// - the information is none;
/// - the error with no range is a finding at line 1.
#[test]
fn each_error_and_each_warning_of_pyright_is_a_finding_under_its_rule() {
    let stdout = r#"{"version":"1.1.414","generalDiagnostics":[
      {"file":"/r/python/src/importa/version.py","severity":"error","message":"Type \"str\" is not assignable to declared type \"int\"\n  \"str\" is not assignable to \"int\"",
       "range":{"start":{"line":26,"character":13},"end":{"line":26,"character":19}},"rule":"reportAssignmentType"},
      {"file":"/r/python/tests/test_version.py","severity":"warning","message":"Code is unreachable",
       "range":{"start":{"line":0,"character":0},"end":{"line":0,"character":1}}},
      {"file":"/r/python/tests/test_version.py","severity":"information","message":"A note",
       "range":{"start":{"line":3,"character":0},"end":{"line":3,"character":1}},"rule":"reportNote"},
      {"file":"/r/python/src/importa/__init__.py","severity":"error","message":"No range","rule":"reportGeneral"}
    ],"summary":{"filesAnalyzed":3,"errorCount":2,"warningCount":1,"informationCount":1,"timeInSec":0.2}}"#;
    let fix = "Correct the code as the message says; `uv run pyright` in `python` prints the whole of it.";

    assert_eq!(
        lines(&types::findings(stdout, &context())),
        [
            format!(
                "[reportAssignmentType] python/src/importa/version.py:27: Type \"str\" is not assignable to declared type \"int\" \"str\" is not assignable to \"int\". — fix: {fix}"
            ),
            format!("[pyright] python/tests/test_version.py:1: Code is unreachable. — fix: {fix}"),
            format!("[reportGeneral] python/src/importa/__init__.py:1: No range. — fix: {fix}"),
        ]
    );
    assert_eq!(types::findings("", &context()), []);
    assert_eq!(types::findings("{\"summary\":{}}", &context()), []);
}

/// What breaks a contract is read from import-linter's report.
///
/// Scenario: the report holds two broken contracts. Under the first, one
/// module reaches another by a chain of two links, the first on lines 3 and
/// 9, and directly, on line 6. Under the second, two modules have no layer.
/// A report whose contracts are all kept is read too.
///
/// Expected behavior:
/// - each chain is one forbidden import, at its first link and that link's
///   first line, under its contract's name and what the contract forbids;
/// - a chain's later link is none of its own;
/// - each module with no layer is named under the second contract;
/// - the kept report holds nothing.
#[test]
fn what_breaks_a_contract_is_read_from_import_linter_s_report() {
    let report = "---------\nContracts\n---------\n\nAnalyzed 4 files, 3 dependencies.\n----------------------------------\n\nLayers BROKEN\nPlaces BROKEN\n\nContracts: 0 kept, 2 broken.\n\n\n----------------\nBroken contracts\n----------------\n\nLayers\n------\n\nimporta.version is not allowed to import importa.planted:\n\n-   importa.version -> importa.middle (l.3, l.9)\n    importa.middle -> importa.planted (l.7)\n\n-   importa.version -> importa.planted (l.6)\n\n\nPlaces\n------\n\nThe following modules are not listed as layers:\n\n- importa.planted\n- importa.middle\n\n(Since this contract is marked as 'exhaustive', every child of every container \nmust be declared as a layer.)\n";
    let import = |to: &str, line: u32| Broken::Import {
        contract: "Layers".to_owned(),
        rule: "importa.version is not allowed to import importa.planted".to_owned(),
        from: "importa.version".to_owned(),
        to: to.to_owned(),
        line,
    };
    let unlisted = |module: &str| Broken::Unlisted {
        contract: "Places".to_owned(),
        module: module.to_owned(),
    };

    assert_eq!(
        broken(report),
        [
            import("importa.middle", 3),
            import("importa.planted", 6),
            unlisted("importa.planted"),
            unlisted("importa.middle"),
        ]
    );
    assert_eq!(
        broken(
            "---------\nContracts\n---------\n\nAnalyzed 2 files, 1 dependencies.\n---------------------------------\n\nLayers KEPT\n\nContracts: 1 kept, 0 broken.\n"
        ),
        []
    );
}

/// A file that stops import-linter because it does not parse is a finding.
///
/// Scenario: import-linter's report says that a file of the package has a
/// syntax error on line 27, with the text of the line; a second report names
/// a file and no line.
///
/// Expected behavior:
/// - the file is one finding at line 27, from the root, with the text;
/// - the report with no line gives none.
#[test]
fn a_file_that_stops_import_linter_because_it_does_not_parse_is_a_finding() {
    let report = "Syntax error in /r/python/src/importa/version.py, line 27: def broken(:\n";

    assert_eq!(
        lines(&unparsed(report, &context())),
        [
            "[import-linter] python/src/importa/version.py:27: The file does not parse, so import-linter read no contract. It stopped at: `def broken(:`. — fix: Correct the code at that line; the stages `ruff` and `pyright` say what is wrong with it."
        ]
    );
    assert_eq!(
        unparsed(
            "Syntax error in /r/python/src/importa/version.py\n",
            &context()
        ),
        []
    );
}
