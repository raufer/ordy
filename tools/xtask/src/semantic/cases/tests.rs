// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Case, Cases, Expect, Planted, parse};

/// Two cases under a comment: one on line 2, of a unit, and one on line 8,
/// of a whole file.
const TWO: &str = "# The cases.\n[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"crates/a/src/lib.rs::tests.one\"\nexpect = \"fire\"\nwhy = \"the list names an outcome that nothing asserts\"\n\n[[case]]\nrule = \"LAYER-API\"\ntarget = \"crates/faces/cli/src/answer/run.rs\"\nexpect = \"quiet\"\nwhy = \"the face only adapts\"\n";

/// A case is read with its rule, its target, what it expects and its line.
///
/// Scenario: a file holds two cases: one on line 2, of a unit, that must
/// fire, and one on line 8, of a whole file, that must stay quiet.
///
/// Expected behavior:
/// - nothing is at fault, and no text is planted;
/// - the first case is of `TEST-005.outcomes`, of the unit `tests.one` in
///   `crates/a/src/lib.rs`, expects a fire, and is on line 2;
/// - the second is of `LAYER-API`, of the whole file, expects quiet, and is
///   on line 8;
/// - each target prints as the file stated it.
#[test]
fn a_case_is_read_with_its_rule_its_target_and_what_it_expects() {
    let read = parse(TWO);

    assert_eq!((read.faults.len(), read.planted.len()), (0, 0));
    assert_eq!(
        read.cases,
        [
            Case {
                rule: "TEST-005.outcomes".to_owned(),
                path: "crates/a/src/lib.rs".to_owned(),
                unit: Some("tests.one".to_owned()),
                expect: Expect::Fire,
                why: "the list names an outcome that nothing asserts".to_owned(),
                line: 2,
            },
            Case {
                rule: "LAYER-API".to_owned(),
                path: "crates/faces/cli/src/answer/run.rs".to_owned(),
                unit: None,
                expect: Expect::Quiet,
                why: "the face only adapts".to_owned(),
                line: 8,
            },
        ]
    );
    assert_eq!(read.cases[0].target(), "crates/a/src/lib.rs::tests.one");
    assert_eq!(read.cases[1].target(), "crates/faces/cli/src/answer/run.rs");
}

/// A planted text is read with its path and its text.
///
/// Scenario: a file holds one planted text, whose `text` is a literal of
/// two lines, and one case whose target is a unit at the planted path.
///
/// Expected behavior:
/// - nothing is at fault;
/// - the planted text has its path, its two lines as written, and the
///   line of its item, 1;
/// - the case's path is the planted path.
#[test]
fn a_planted_text_is_read_with_its_path_and_its_text() {
    let read = parse(
        "[[planted]]\npath = \"planted/one.py\"\ntext = '''\ndef test_one() -> None:\n    assert True\n'''\n\n[[case]]\nrule = \"R-1\"\ntarget = \"planted/one.py::test_one\"\nexpect = \"fire\"\nwhy = \"w\"\n",
    );

    assert_eq!(read.faults, []);
    assert_eq!(
        read.planted,
        [Planted {
            path: "planted/one.py".to_owned(),
            text: "def test_one() -> None:\n    assert True\n".to_owned(),
            line: 1,
        }]
    );
    assert_eq!(read.cases[0].path, "planted/one.py");
}

/// An item of another form is a finding at its line, and is not read.
///
/// Scenario: the members are eight files, each with one fault: a case with
/// an unknown key, a case with no `why`, a case on line 2 whose `expect` is
/// neither word, a case whose `rule` is a number, a list of another name, a
/// planted text on line 3 with no `text`, a planted text with an unknown
/// key, and text that is no TOML; and an empty file beside them.
///
/// Expected behavior:
/// - each of the eight gives no case and no planted text;
/// - each gives one finding of `semantic`, with the message below for it,
///   at the line of the item, or of the list, or line 1 for the file that
///   is no TOML;
/// - the empty file gives nothing at all.
#[test]
fn an_item_of_another_form_is_a_finding_at_its_line() {
    let head = "[[case]]\nrule = \"R-1\"\ntarget = \"a.rs\"\nexpect = \"fire\"\n";
    let members = [
        (
            format!("{head}why = \"w\"\nnote = \"n\"\n"),
            1,
            "A case has a key `note`, which the tool does not read.",
        ),
        (head.to_owned(), 1, "A case states no `why` as a string."),
        (
            "\n[[case]]\nrule = \"R-1\"\ntarget = \"a.rs\"\nexpect = \"loud\"\nwhy = \"w\"\n"
                .to_owned(),
            2,
            "A case states `expect` as `loud`, which is neither `fire` nor `quiet`.",
        ),
        (
            "[[case]]\nrule = 1\ntarget = \"a.rs\"\nexpect = \"fire\"\nwhy = \"w\"\n".to_owned(),
            1,
            "A case states no `rule` as a string.",
        ),
        (
            "[[cases]]\nrule = \"R-1\"\n".to_owned(),
            1,
            "The file holds `cases`, which is neither a list of cases nor a list of planted texts.",
        ),
        (
            "\n\n[[planted]]\npath = \"a.rs\"\n".to_owned(),
            3,
            "A planted text states no `text` as a string.",
        ),
        (
            "[[planted]]\npath = \"a.rs\"\ntext = \"t\"\nkind = \"rust\"\n".to_owned(),
            1,
            "A planted text has a key `kind`, which the tool does not read.",
        ),
        (
            "[[case\n".to_owned(),
            1,
            "The file of the cases is not TOML that can be read.",
        ),
    ];
    for (text, line, message) in members {
        let read = parse(&text);

        assert_eq!((read.cases.len(), read.planted.len()), (0, 0), "{text}");
        let found: Vec<(&str, u32, &str)> = read
            .faults
            .iter()
            .map(|fault| (fault.lint.as_str(), fault.line, fault.message.as_str()))
            .collect();
        assert_eq!(found, [("semantic", line, message)], "{text}");
    }
    assert_eq!(parse(""), Cases::default());
}

/// A planted path and a case's target are held to the tree.
///
/// Scenario: the members are sixteen paths that no view may hold: one from
/// the machine's root, one from a drive, three that climb out with `..`,
/// one of them written with `\`, two with a part `.git`, one of them in
/// capitals, two under `.perch/`, one of them in capitals, perch's
/// settings in two spellings, git's attributes at the root and in a folder
/// in two spellings, and one with an empty part. Each
/// is stated once, in single quotes, as the `path` of a planted text on
/// line 1, and once as the file of a case's target on line 1, a sound item
/// of the same kind after it.
///
/// Expected behavior:
/// - each planted text gives one finding at line 1, which names the path,
///   and is not kept: the sound one alone is;
/// - each case gives one finding at line 1, which names the path, and is
///   not kept: the sound one alone is.
#[test]
fn a_planted_path_and_a_case_s_target_are_held_to_the_tree() {
    let held = "which is not a path inside the tree, outside `.git/` and `.perch/`, and no `perch.yaml` or `.gitattributes`.";
    for path in [
        "/r/outside.rs",
        "C:/outside.rs",
        "../outside.rs",
        "crates/../../outside.rs",
        "..\\outside.rs",
        ".git/config",
        "crates/a/.GIT/hooks/pre-commit",
        ".perch/rules/more.yaml",
        ".PERCH/rules/more.yaml",
        "perch.yaml",
        "PERCH.yaml",
        ".gitattributes",
        "crates/.gitattributes",
        "crates/.GitAttributes",
        "crates//lib.rs",
        "crates/a/",
    ] {
        let planted = parse(&format!(
            "[[planted]]\npath = '{path}'\ntext = \"t\"\n\n[[planted]]\npath = \"planted/one.rs\"\ntext = \"t\"\n"
        ));
        let cased = parse(&format!(
            "[[case]]\nrule = \"R-1\"\ntarget = '{path}::unit'\nexpect = \"fire\"\nwhy = \"w\"\n\n[[case]]\nrule = \"R-1\"\ntarget = \"a.rs::unit\"\nexpect = \"fire\"\nwhy = \"w\"\n"
        ));

        let found = |read: &Cases| -> Vec<(u32, String)> {
            let faults = read.faults.iter();
            faults
                .map(|fault| (fault.line, fault.message.clone()))
                .collect()
        };
        assert_eq!(
            found(&planted),
            [(
                1,
                format!("A planted text states `path` as `{path}`, {held}")
            )],
            "{path}"
        );
        let kept: Vec<&str> = planted
            .planted
            .iter()
            .map(|one| one.path.as_str())
            .collect();
        assert_eq!(kept, ["planted/one.rs"], "{path}");
        assert_eq!(
            found(&cased),
            [(
                1,
                format!("A case states the file of its `target` as `{path}`, {held}")
            )],
            "{path}"
        );
        let kept: Vec<&str> = cased.cases.iter().map(|case| case.path.as_str()).collect();
        assert_eq!(kept, ["a.rs"], "{path}");
    }
}
