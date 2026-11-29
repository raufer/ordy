// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file that a rule covers is read, or the run says that it could not
//! be: a file that perch would leave out is a failed tool, and a link or a
//! file that is not text is a finding of the command's own.

use std::path::PathBuf;

use xtask::finding::Exit;

use crate::fake::{Fake, exits, tool_lines};
use crate::semantic::far::{ENDPOINT, Far, HEAD, PATH, RULE, RULES, ran, report};

/// A rule of whole files over every path, with a floor of 70.
const WHOLE: &str = "- name: LAYER-API\n  each: file\n  min: 70\n  gate: true\n  ensure: A face adapts and never decides.\n";

/// The machine whose change edits the one file at `path`, which reads
/// [`HEAD`], under the rule file `rules`.
fn editing(path: &str, rules: &str) -> Fake {
    Fake::clean()
        .with_var("PERCH_BASE_URL", ENDPOINT)
        .in_git(&format!("M\0{path}\0"), "")
        .with_file(RULES, rules)
        .with_file(&format!("/r/{path}"), HEAD)
}

/// A test under a folder that perch skips is a failed tool, which names
/// the folder.
///
/// Scenario: a change edits `crates/a/src/build/gen.rs`, a Rust file two
/// folders under `crates/a` whose last folder is `build`, one of the names
/// under which perch reads no method and no test; the stand-in rule, of
/// tests, covers it.
///
/// Expected behavior:
/// - the exit is 2, and nothing is printed on standard output;
/// - the one failure is of `perch`, names the file, the folder `build` and
///   the rule, and says to give the rule an `except` or to move the file;
/// - no scan is started, and perch is not installed.
#[test]
fn a_test_under_a_folder_that_perch_skips_is_a_failed_tool_which_names_the_folder() {
    let far = Far::on(editing("crates/a/src/build/gen.rs", RULE));

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.out.len()), (Exit::ToolFailed, 0));
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `perch` failed: The file `crates/a/src/build/gen.rs` lies under a folder named `build`, where perch reads no method and no test, so it cannot be put to `TEST-005.outcomes`. — fix: Give each rule that covers `crates/a/src/build/gen.rs` an `except` that spares it, or move the file."
        ]
    );
    assert_eq!(far.scans(), 0);
    assert_eq!(far.installs(), Vec::<PathBuf>::new());
}

/// A rule of whole files is put to a file under a folder that perch skips.
///
/// Scenario: a change edits `crates/a/src/build/gen.rs`, under a rule of
/// whole files that covers every path; the scan answers the file quiet.
///
/// Expected behavior:
/// - one scan is started, of that file, and the exit is 0;
/// - the view of the scan holds git's attributes, which declare each of
///   its files neither generated nor vendored, so that perch reads the
///   file where it lies.
#[test]
fn a_rule_of_whole_files_is_put_to_a_file_under_a_folder_that_perch_skips() {
    let far = Far::on(editing("crates/a/src/build/gen.rs", WHOLE));

    let run = ran("semantic", &far);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(far.fake.lines(" scan crates/a/src/build/gen.rs ").len(), 1);
    assert_eq!(far.scans(), 1);
    assert_eq!(
        far.wrote(".gitattributes").as_deref(),
        Some("* -linguist-generated -linguist-vendored\n")
    );
}

/// A rule of whole files that read nothing of its file is a failed tool.
///
/// Scenario: a change edits one file under a rule of whole files, and the
/// report of its scan says that perch read 0 units under the rule.
///
/// Expected behavior:
/// - the exit is 2, and nothing is printed on standard output;
/// - the one failure is of `perch`, and names the rule and the file.
#[test]
fn a_rule_of_whole_files_that_read_nothing_of_its_file_is_a_failed_tool() {
    let far = Far::on(editing(PATH, WHOLE)).scanning(
        "The head.",
        exits(0, &report(PATH, &[("LAYER-API", 0, &[])])),
    );

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.out.len()), (Exit::ToolFailed, 0));
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `perch` failed: The rule `LAYER-API`, a rule of whole files, read nothing of `crates/a/src/lib.rs`: perch left the file out. — fix: Give the rule an `except` that spares `crates/a/src/lib.rs`, and report what perch left out."
        ]
    );
}

/// A file that perch would read as its own settings, or as a pattern, is
/// a failed tool.
///
/// Scenario: the members are three paths that a change edits, each under a
/// rule of whole files that covers every path, in a tree whose root
/// `perch.yaml` holds settings that read as YAML and state no rule:
/// `perch.yaml` itself, which perch reads as its settings; `docs/.gitattributes`, which perch
/// reads as attributes of that folder; and `crates/a/src/a[1].rs`, whose
/// brackets perch reads as a set of characters.
///
/// Expected behavior:
/// - each exits 2 with one failure of `perch`, which names the path;
/// - the first two say that perch reads the file as its own settings, and
///   the third names the character `[`;
/// - none starts a scan.
#[test]
fn a_file_that_perch_would_read_as_its_own_or_as_a_pattern_is_a_failed_tool() {
    let own = "is one that perch reads as its own settings in a view, so no rule can be put to it.";
    let members = [
        ("perch.yaml", own),
        ("docs/.gitattributes", own),
        (
            "crates/a/src/a[1].rs",
            "holds `[`, which perch reads as part of a pattern, so no rule can be shown the file by its path.",
        ),
    ];
    for (path, why) in members {
        let settings = "scan_types: [lint]\n";
        let far = Far::on(editing(path, WHOLE).with_file("/r/perch.yaml", settings));

        let run = ran("semantic", &far);

        let failed = tool_lines(&run.err);
        assert_eq!(run.exit, Exit::ToolFailed, "{path}");
        assert_eq!(failed.len(), 1, "{path}: {failed:?}");
        assert!(
            failed[0].starts_with("tool `perch` failed: The ")
                && failed[0].contains(&format!("`{path}` {why}")),
            "{path}: {}",
            failed[0]
        );
        assert_eq!(far.scans(), 0, "{path}");
    }
}

/// A covered file that is a link is a finding, and is never read through.
///
/// Scenario: a change edits one file that the stand-in rule covers, and
/// the file is a symbolic link on the machine. The members are the two
/// modes.
///
/// Expected behavior:
/// - each prints one finding of `semantic` at the file, that it is a link
///   and cannot be put to the rule, and exits 1;
/// - no scan is started, and the tool writes nothing: no view holds what
///   the link leads to.
#[test]
fn a_covered_file_that_is_a_link_is_a_finding_and_is_never_read_through() {
    for mode in ["report", "enforce"] {
        let far = Far::on(
            editing(PATH, RULE)
                .with_var("ORDY_SEMANTIC", mode)
                .linking(&format!("/r/{PATH}")),
        );

        let run = ran("semantic", &far);

        assert_eq!(
            run.out,
            [
                "[semantic] crates/a/src/lib.rs:1: The file is a link, and a link is never read through, so it cannot be put to `TEST-005.outcomes`. — fix: Give each of those rules an `except` that spares the file, or keep a file there."
            ],
            "{mode}"
        );
        assert_eq!(run.exit, Exit::Findings, "{mode}");
        assert_eq!(far.scans(), 0, "{mode}");
        assert_eq!(far.paths(), Vec::<PathBuf>::new(), "{mode}");
    }
}

/// A rule's document that is a link, or lies under one, is a finding.
///
/// Scenario: the members are three rules over a change's one file, each
/// with the path that is a link on the machine: one sends `docs/guide.md`,
/// which is a link; one sends `docs/guide.md`, a file under `docs`, which
/// is a link; and one sends the nearest `AGENTS.md`, and the one at
/// `crates/` is a link. Each document reads, were the link followed. The
/// run enforces.
///
/// Expected behavior:
/// - each prints one finding of `semantic` at the line of the rule's
///   `context`, line 4, which names the document and says that it is a
///   link, or lies under one;
/// - each exits 1, and none starts a scan.
#[test]
fn a_rule_s_document_that_is_a_link_or_lies_under_one_is_a_finding() {
    let named = RULE.replace("  each: test\n", "  each: test\n  context: docs/guide.md\n");
    let nearest = RULE.replace("  each: test\n", "  each: test\n  context: AGENTS.md\n");
    let members = [
        (&named, "/r/docs/guide.md", "docs/guide.md"),
        (&named, "/r/docs", "docs/guide.md"),
        (&nearest, "/r/crates/AGENTS.md", "crates/AGENTS.md"),
    ];
    for (rules, link, document) in members {
        let far = Far::on(
            editing(PATH, rules)
                .with_var("ORDY_SEMANTIC", "enforce")
                .with_file("/r/docs/guide.md", "A guide.\n")
                .with_file("/r/crates/AGENTS.md", "The crates.\n")
                .linking(link),
        );

        let run = ran("semantic", &far);

        assert_eq!(
            run.out,
            [format!(
                "[semantic] .perch/rules/tests.yaml:4: The rule `TEST-005.outcomes` sends the document `{document}` with each unit, and it is a link, or lies under one, and a link is never read through. — fix: Set the rule's `context` to a path from the root that is a file of the tree, or to a file's name."
            )],
            "{link}"
        );
        assert_eq!(run.exit, Exit::Findings, "{link}");
        assert_eq!(far.scans(), 0, "{link}");
    }
}

/// A covered file that is not text is a finding at the file.
///
/// Scenario: a change edits one path that the stand-in rule covers, which
/// git lists as tracked, and the machine cannot read the file there as
/// text. The run enforces.
///
/// Expected behavior:
/// - one finding of `semantic` is printed at the file, that it cannot be
///   read as UTF-8 text and cannot be put to the rule;
/// - the exit is 1, and no scan is started.
#[test]
fn a_covered_file_that_is_not_text_is_a_finding_at_the_file() {
    let far = Far::on(
        Fake::clean()
            .with_var("PERCH_BASE_URL", ENDPOINT)
            .with_var("ORDY_SEMANTIC", "enforce")
            .in_git(&format!("M\0{PATH}\0"), "")
            .answering("git ls-files -z --cached", exits(0, &format!("{PATH}\0")))
            .with_file(RULES, RULE),
    );

    let run = ran("semantic", &far);

    assert_eq!(
        run.out,
        [
            "[semantic] crates/a/src/lib.rs:1: The file cannot be read as UTF-8 text, so it cannot be put to `TEST-005.outcomes`. — fix: Give each of those rules an `except` that spares the file, or write the file as UTF-8 text."
        ]
    );
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(far.scans(), 0);
}

/// A rule is not put to its own document.
///
/// Scenario: the members are two rules of whole files over every path,
/// each with the one file that a change edits: one sends `docs/guide.md`,
/// a path from the root, and the change edits that file; the other sends
/// the nearest `NOTES.md`, and the change edits the one at the root, which
/// stands above every file of the tree.
///
/// Expected behavior:
/// - each exits 0, and prints nothing on standard output;
/// - neither starts a scan: perch reads nothing of a rule's document under
///   that rule.
#[test]
fn a_rule_is_not_put_to_its_own_document() {
    let members = [("docs/guide.md", "docs/guide.md"), ("NOTES.md", "NOTES.md")];
    for (context, path) in members {
        let rule = WHOLE.replace(
            "  each: file\n",
            &format!("  each: file\n  context: {context}\n"),
        );
        let far = Far::on(editing(path, &rule));

        let run = ran("semantic", &far);

        assert_eq!((run.exit, run.out.len()), (Exit::Clean, 0), "{path}");
        assert_eq!(far.scans(), 0, "{path}");
    }
}
