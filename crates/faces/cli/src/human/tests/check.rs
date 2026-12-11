// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a check in the native reading: the base and the configuration, the profile's lines, each new breach with its cause, each rule's counts, and the exit's word.

use formats::{Outcome, Output};
use serde_json::{Map, Value, json};

use crate::render;

/// The page of the check, whose example result is rendered.
const PAGE: &str = include_str!("../../../../../../docs/spec/check.md");

/// Returns the result of the page's example of a check's result.
fn example() -> Value {
    let line = PAGE
        .lines()
        .find(|line| line.starts_with(r#"{"format_version":1,"ok":true,"command":"ordy check""#))
        .unwrap();
    serde_json::from_str::<Value>(line).unwrap()["result"].clone()
}

/// A check's record is rendered as a few lines, the exit's word last before the commands that may follow, and `--exit-zero` turns that word.
///
/// Scenario: the page's example result, a new cycle at import, is rendered with no argument, and again with `exit_zero`; and the result is rendered once more with its profile counting two cycles at import.
///
/// Expected behavior:
/// - the first is exactly the text below it: the base and its merge base, the profile's two lines, the breach with each hop of its cause marked and its fix, each rule's counts and the undecided imports, and `refused`;
/// - the second ends with `passed`;
/// - the third says `2 cycles at import`, each counted word in its plural.
#[test]
fn a_check_s_record_is_rendered_as_a_few_lines_and_its_exit_s_word() {
    let rendered = |args: Map<String, Value>, cycles: u64| {
        let mut result = example();
        result["profile"]["cycles"]["count"] = json!(cycles);
        let outcome = Outcome::Result { args, result };
        render(&Output::new("ordy check", outcome, Vec::new()))
    };
    let mut zero = Map::new();
    zero.insert("exit_zero".to_owned(), json!(true));

    let (plain, passed) = (rendered(Map::new(), 1), rendered(zero, 1));
    let two = rendered(Map::new(), 2);

    assert_eq!(
        plain,
        "\
checked the working tree over 5e1f9b2c0d4a against origin/main, the remote's default branch, at 9a0b1c2d3e4f, with no configuration
  3 source files, 0 test files; 1 cycle at import, the largest of 2; 0 statements writing 0 missing imports
  not read whole: 0 files not admitted, 0 files capped; 0 environments left out
BROKEN ordy/no-cycle-at-import: shop/vouchers.py and shop/wallet.py now load each other at import.
  shop/vouchers.py:1 imports shop/wallet.py (at import, import statement)  (added by the change)
  shop/wallet.py:1 imports shop/vouchers.py (at import, import statement)
  fix: Move what both files need into a module that imports neither, or import it where it is used.
  ordy/no-cycle-at-import: 1 new, 0 owed, 0 paid
  ordy/no-missing-import: 0 new, 0 owed, 0 paid
    0 missing imports left undecided: 0 installed, 0 caught, 0 looked up in a module, 0 by a file with no module name
refused: a held rule has a new certain breach, or was not judged
"
    );
    assert!(passed.ends_with("passed\n"));
    assert!(
        two.contains("; 2 cycles at import, the largest of 2;"),
        "{two}"
    );
}

/// A new possible breach is rendered with its verdict, its chain and its fix, and the check passes: only a certain one, or a rule not judged, refuses the change (5.1 of `docs/spec/check.md`).
///
/// Scenario: the page's example result, its one new breach made possible, the second hop of its chain possible, and the cycle rule possibly broken with one new possible breach and no certain one, and the record saying that the run refuses nothing, is rendered with no argument.
///
/// Expected behavior:
/// - the breach stands as `POSSIBLY BROKEN`, with its message, its possible hop marked and its fix;
/// - the rule counts it as new;
/// - the exit's word is `passed`.
#[test]
fn a_new_possible_breach_is_rendered_whole_and_the_check_passes() {
    let mut result = example();
    result["refuses"] = json!(false);
    result["rules"]["rules"][0]["verdict"] = json!("possibly_broken");
    result["rules"]["rules"][0]["new"] = json!({ "certain": 0, "possible": 1 });
    result["findings"]["findings"][0]["verdict"] = json!("possibly_broken");
    result["findings"]["findings"][0]["chain"][1]["edge"] = json!("possible");
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };

    let rendered = render(&Output::new("ordy check", outcome, Vec::new()));

    assert!(
        rendered.contains(
            "\
POSSIBLY BROKEN ordy/no-cycle-at-import: shop/vouchers.py and shop/wallet.py now load each other at import.
  shop/vouchers.py:1 imports shop/wallet.py (at import, import statement)  (added by the change)
  shop/wallet.py:1 imports shop/vouchers.py (at import, import statement, possible)
  fix: Move what both files need into a module that imports neither, or import it where it is used.
  ordy/no-cycle-at-import: 1 new, 0 owed, 0 paid
"
        ),
        "{rendered}"
    );
    assert!(rendered.ends_with("passed\n"), "{rendered}");
}

/// A hop whose edge keeps no line is rendered by its file alone, beside one that keeps its line.
///
/// Scenario: the page's example result, whose finding has a hop at `shop/vouchers.py:1` and one at `shop/wallet.py:1`, is rendered with the first hop's edge one of the mechanism `conftest` that keeps no line, its span with none either, and no argument.
///
/// Expected behavior:
/// - the first hop's line opens with `shop/vouchers.py imports`, with no `:` and no number after the file;
/// - the second's opens with `shop/wallet.py:1 imports`.
#[test]
fn a_hop_that_keeps_no_line_is_rendered_by_its_file_alone() {
    let mut result = example();
    let finding = &mut result["findings"]["findings"][0];
    finding["span"].as_object_mut().unwrap().remove("line");
    finding["chain"][0].as_object_mut().unwrap().remove("line");
    finding["chain"][0]["mechanism"] = json!("conftest");
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };

    let rendered = render(&Output::new("ordy check", outcome, Vec::new()));

    assert!(
        rendered.contains(
            "
  shop/vouchers.py imports shop/wallet.py (at import, conftest)  (added by the change)
  shop/wallet.py:1 imports shop/vouchers.py (at import, import statement)
"
        ),
        "{rendered}"
    );
}

/// The fix that the program says of a possible breach of a missing name at an ignored path.
const FIX: &str = "Commit the file that the name names, which the repository's ignore rules leave out of its history, or import a module that exists.";

/// A new possible breach of a missing name at an ignored path is rendered with the path and the rule that ignores it, before its fix, and the check passes.
///
/// Scenario: the page's example result, its one new breach made a possible breach of `ordy/no-missing-import` by `shop/__init__.py`'s one possible hop into `missing:shop.version`, whose file would stand at `shop/version.py`, which line 1 of `shop/.gitignore` ignores, with the program's fix for such a breach, and the record saying that the run refuses nothing, is rendered with no argument.
///
/// Expected behavior:
/// - the breach stands as `POSSIBLY BROKEN`, its hop possible, then `ignored: shop/version.py by shop/.gitignore:1`, then its fix;
/// - the exit's word is `passed`.
#[test]
fn a_possible_breach_at_an_ignored_path_names_the_path_and_the_rule() {
    let mut result = example();
    result["refuses"] = json!(false);
    result["rules"]["rules"][0]["verdict"] = json!("kept");
    result["rules"]["rules"][0]["new"] = json!({ "certain": 0, "possible": 0 });
    result["rules"]["rules"][1]["verdict"] = json!("possibly_broken");
    result["rules"]["rules"][1]["new"] = json!({ "certain": 0, "possible": 1 });
    let finding = &mut result["findings"]["findings"][0];
    finding["code"] = json!("ordy/no-missing-import");
    finding["verdict"] = json!("possibly_broken");
    finding["message"] =
        json!("shop/__init__.py imports shop.version, which names nothing in the codebase.");
    finding["chain"] = json!([{
        "file": "shop/__init__.py",
        "line": 1,
        "imports": "missing:shop.version",
        "edge": "possible",
        "when": "at import",
        "mechanism": "import statement"
    }]);
    finding["cause"] = json!([0]);
    finding["ignored_path"] =
        json!({ "path": "shop/version.py", "file": "shop/.gitignore", "line": 1 });
    finding["fix"] = json!(FIX);
    let outcome = Outcome::Result {
        args: Map::new(),
        result,
    };

    let rendered = render(&Output::new("ordy check", outcome, Vec::new()));

    let expected = format!(
        "\
POSSIBLY BROKEN ordy/no-missing-import: shop/__init__.py imports shop.version, which names nothing in the codebase.
  shop/__init__.py:1 imports missing:shop.version (at import, import statement, possible)  (added by the change)
  ignored: shop/version.py by shop/.gitignore:1
  fix: {FIX}
"
    );
    assert!(rendered.contains(&expected), "{rendered}");
    assert!(rendered.ends_with("passed\n"), "{rendered}");
}

/// The new breaches that a record counts and does not name are told in one line, how many and of which rules, after those that it names.
///
/// Scenario: the page's example result, whose one new breach is named, is rendered with its cycle rule counting 7140 new breaches; then with its missing rule counting 2 too, none named; and then with its rules counted 25, of which it names two, and 10 new breaches of the others.
///
/// Expected behavior:
/// - the first says, after the breach's fix and before the rules' counts, that there are 7139 more, of the cycle rule;
/// - the second says 7141, with each rule's own;
/// - the third says 7151, the last 10 of rules not named;
/// - the result with every breach named, as the page gives it, says nothing of more.
#[test]
fn the_breaches_that_a_record_does_not_name_are_told_by_how_many_and_of_which_rules() {
    let rendered = |cycles: u64, missing: u64, others: u64| {
        let mut result = example();
        let rules = &mut result["rules"];
        rules["rules"][0]["new"] = json!({ "certain": cycles, "possible": 0 });
        if missing > 0 {
            rules["rules"][1]["verdict"] = json!("broken");
            rules["rules"][1]["new"] = json!({ "certain": missing, "possible": 0 });
        }
        if others > 0 {
            rules["total"] = json!(25);
            rules["truncated"] = json!(true);
        }
        let total = cycles + missing + others;
        result["findings"]["total"] = json!(total);
        result["findings"]["truncated"] = json!(total > 1);
        let args = Map::new();
        let outcome = Outcome::Result { args, result };
        render(&Output::new("ordy check", outcome, Vec::new()))
    };

    let (one, two, more) = (
        rendered(7140, 0, 0),
        rendered(7140, 2, 0),
        rendered(7140, 2, 10),
    );

    let between = "or import it where it is used.
and 7139 more new breaches, counted and not named: 7139 of ordy/no-cycle-at-import
  ordy/no-cycle-at-import: 7140 new, 0 owed, 0 paid
";
    assert!(one.contains(between), "{one}");
    let each = "7139 of ordy/no-cycle-at-import, 2 of ordy/no-missing-import";
    let both = format!("and 7141 more new breaches, counted and not named: {each}\n");
    assert!(two.contains(&both), "{two}");
    let rest = format!(
        "and 7151 more new breaches, counted and not named: {each}, 10 of rules not named here\n"
    );
    assert!(more.contains(&rest), "{more}");
    assert!(!rendered(1, 0, 0).contains("counted and not named"));
}
