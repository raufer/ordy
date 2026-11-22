// SPDX-License-Identifier: MIT OR Apache-2.0
//! The policy's own path: the command line that names `deny.toml`; a
//! `deny.toml` that the root lacks while a policy sits at another place, one
//! that is not TOML and one that is a folder, each one finding; one that the
//! system does not let cargo-deny read, a failed tool, since git carries no
//! such state; and what the stage says of a policy of TOML that is not of
//! the policy's shape, where cargo-deny gives a diagnostic no message. Each
//! recorded case under `cases/deny/` is read and replayed as the map's cases
//! are. The tree's own policy is read once: the licences that it allows are
//! held to a written list.

use std::path::PathBuf;

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, heads, run, tool_lines};
use crate::map::{manifest as recorded, planted, replayed};

/// What cargo-deny 0.21.0 printed for a `deny.toml` of mode 000, which the
/// system did not let it read; the path it printed written from `/r`.
const WITHOUT_PERMISSION: &str = concat!(
    r#"{"fields":{"level":"ERROR","message":"failed to read config from /r/deny.toml: Permission denied (os error 13)","timestamp":"2026-11-20T18:01:22.731267Z"},"type":"log"}"#,
    "\n"
);

/// The stage gives cargo-deny the policy by its path.
///
/// Scenario: `verify --fast` runs on the clean machine, where every tool finds nothing.
///
/// Expected behavior:
/// - the run is clean;
/// - cargo-deny is started once, as exactly `cargo deny --offline --format json --config deny.toml check licenses bans sources`: the path stands before `check`, where cargo-deny takes it;
/// - it is started in `/r`, the repository's root, which the path is read from.
#[test]
fn the_stage_gives_cargo_deny_the_policy_by_its_path() {
    let fake = Fake::clean();

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("cargo deny"),
        ["cargo deny --offline --format json --config deny.toml check licenses bans sources"]
    );
    assert_eq!(fake.folders("cargo deny"), [PathBuf::from("/r")]);
}

/// A `deny.toml` that the root lacks is the one finding, and a policy at another place does not judge.
///
/// Scenario: the members are the two places, beside `deny.toml`, where cargo-deny given no path reads a policy: `.cargo/deny.toml` and `.deny.toml`, each a stand-in workspace of its own. In each, `fold` depends on `unicode-ident`, which carries `Unicode-3.0`, a licence that the tree's policy does not allow; the root holds no `deny.toml`, and the policy at the other place allows `Unicode-3.0`. Given `deny.toml` by its path, cargo-deny logged that the path names no file, and refused every crate by its own defaults.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `[deny]` finding at line 1 of `deny.toml`;
/// - that line is exactly the line below, whose fix restores the file;
/// - the case holds its policy at the member's place, and no `deny.toml`;
/// - that policy allows `Unicode-3.0`;
/// - cargo-deny refused `unicode-ident` all the same, by its defaults, which the run does not print beside the finding.
#[test]
fn a_missing_deny_toml_is_one_finding_and_a_policy_at_another_place_does_not_judge() {
    for (place, case) in [
        (
            ".cargo/deny.toml",
            include_str!("../cases/deny/deny-policy-in-cargo.txt"),
        ),
        (
            ".deny.toml",
            include_str!("../cases/deny/deny-policy-dotted.txt"),
        ),
    ] {
        let (run, printed) = replayed(case);

        assert_eq!(run.out, printed, "{place}");
        assert_eq!(run.exit, Exit::Findings, "{place}");
        assert_eq!(heads(&run.out), ["[deny] deny.toml:1"], "{place}");
        assert_eq!(
            printed,
            [
                "[deny] deny.toml:1: The repository's root holds no `deny.toml`, the one file that the stage `deny` gives cargo-deny as the policy, so cargo-deny judged every crate by its own defaults, and the workspace's policy held nothing. — fix: Restore `deny.toml` at the repository's root. The stage gives cargo-deny that path alone, so a policy under another name, such as `.deny.toml` or `.cargo/deny.toml`, is never read."
            ],
            "{place}"
        );
        assert!(case.contains(&format!("=== {place}\n")), "{place}");
        assert!(!case.contains("=== deny.toml\n"), "{place}");
        assert!(case.contains("\n    \"Unicode-3.0\",\n"), "{place}");
        assert!(
            case.contains(
                r#"{"fields":{"code":"rejected","graphs":[{"Krate":{"name":"unicode-ident","#
            ),
            "{place}"
        );
    }
}

/// A policy that is not TOML is one finding at the line where it stops being TOML, and no failed tool.
///
/// Scenario: in a stand-in workspace, `deny.toml` opens the table `[sources` and never closes the bracket; cargo-deny printed one line of its log, no diagnostic, and exited 1.
///
/// Expected behavior:
/// - the recorded policy holds the line `[sources`;
/// - `verify --fast` prints what the real run printed, and exits with findings;
/// - its one line is exactly the line below, at the line of `[sources`, with cargo-deny's reason and the fix that restores the file: it names the policy from the root;
/// - no tool is reported as failed;
/// - cargo-deny's own line names the policy by the path it was given, `/r/deny.toml`.
#[test]
fn a_policy_that_is_not_toml_is_one_finding_at_its_line_and_no_failed_tool() {
    let case = include_str!("../cases/deny/deny-broken-policy.txt");
    let unclosed = recorded(case, "deny.toml")
        .iter()
        .position(|line| *line == "[sources")
        .map(|before| before + 1)
        .expect("the recorded policy opens `[sources`");
    let (fake, printed) = planted(case);

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[deny] deny.toml:{unclosed}: `deny.toml` cannot be read as the policy, so cargo-deny judged nothing by it: expected a right bracket, found a newline. — fix: Restore `deny.toml` at the repository's root as a file of TOML that states the policy."
        )]
    );
    assert_eq!(tool_lines(&run.err), Vec::<&str>::new());
    assert!(case.contains("failed to parse config from '/r/deny.toml'"));
}

/// A `deny.toml` that is a folder is one finding, at its first line.
///
/// Scenario: in a stand-in workspace, `deny.toml` is a folder that holds the policy as `deny.toml/policy.toml`; cargo-deny printed one line of its log, that it failed to read the path, with the system's reason, and exited 1.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `[deny]` finding at line 1 of `deny.toml`;
/// - that line is exactly the line below, with the system's reason, "Is a directory (os error 21)";
/// - the case holds the policy inside the folder;
/// - cargo-deny's own line says that it failed to read `/r/deny.toml`.
#[test]
fn a_deny_toml_that_is_a_folder_is_one_finding_at_its_first_line() {
    let case = include_str!("../cases/deny/deny-policy-folder.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[deny] deny.toml:1"]);
    assert_eq!(
        printed,
        [
            "[deny] deny.toml:1: `deny.toml` cannot be read as the policy, so cargo-deny judged nothing by it: Is a directory (os error 21). — fix: Restore `deny.toml` at the repository's root as a file of TOML that states the policy."
        ]
    );
    assert!(case.contains("=== deny.toml/policy.toml\n"));
    assert!(case.contains("failed to read config from /r/deny.toml: "));
}

/// A `deny.toml` that the system does not let cargo-deny read is a failed tool, with the system's words.
///
/// Scenario: on the clean machine, cargo-deny answers what it printed for a `deny.toml` of mode 000, one line of its log that ends with the system's reason, and exits 1.
///
/// Expected behavior:
/// - `verify --fast` exits 2, the exit of a failed tool;
/// - it prints no finding;
/// - its one failed tool is cargo-deny, in exactly the line below: its exit, what it printed, which holds the system's "Permission denied (os error 13)", and the command to run alone.
#[test]
fn a_deny_toml_without_permission_is_a_failed_tool_with_the_system_s_words() {
    let fake = Fake::clean().answering(
        "cargo deny --offline",
        Answer::Exits(1, String::new(), WITHOUT_PERMISSION.to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&run.err),
        [
            r#"tool `cargo-deny` failed: `cargo deny` ended with code 1 and reported no finding. It printed: {"fields":{"level":"ERROR","message":"failed to read config from /r/deny.toml: Permission denied (os error 13)","timestamp":"2026-11-20T18:01:22.731267Z"},"type":"log"}. — fix: Run `cargo deny --offline --format json --config deny.toml check licenses bans sources` alone to read the whole of its output, and correct what stops it."#
        ]
    );
}

/// A value of the wrong type in the policy is a finding at its line, said by cargo-deny's code and its label.
///
/// Scenario: in a stand-in workspace, `deny.toml` sets `unknown-git = 3`, a number where the policy takes a level. cargo-deny printed one diagnostic at that line under its code `wanted`, with an empty message and the label `expected LintLevel`, then one line of its log, and exited 1.
///
/// Expected behavior:
/// - the recorded policy holds the line `unknown-git = 3`;
/// - the run prints what the real run printed, and exits with findings;
/// - one `[wanted]` finding at that line of `deny.toml`;
/// - that line is exactly the line below: where cargo-deny gave no message it names cargo-deny's code, then the label, and its fix gives the command that the stage runs, with the policy's path;
/// - cargo-deny's own diagnostic carries an empty message.
#[test]
fn a_value_of_the_wrong_type_is_a_finding_at_its_line_said_by_cargo_deny_s_code_and_label() {
    let case = include_str!("../cases/deny/deny-policy-wrong-type.txt");
    let mistyped = recorded(case, "deny.toml")
        .iter()
        .position(|line| *line == "unknown-git = 3")
        .map(|before| before + 1)
        .expect("the recorded policy sets `unknown-git = 3`");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), [format!("[wanted] deny.toml:{mistyped}")]);
    assert_eq!(
        printed,
        [format!(
            "[wanted] deny.toml:{mistyped}: `deny.toml` is not met: cargo-deny reports `wanted`: `3` (expected LintLevel). — fix: Run `cargo deny --offline --config deny.toml check licenses bans sources` to read its whole report, and follow its advice."
        )]
    );
    assert!(case.contains(r#""message":"","severity":"error"},"type":"diagnostic"}"#));
}

/// A diagnostic with neither a code nor a message is said by its label alone.
///
/// Scenario: no such line was met in a real run. The answer here is written by hand in the shape of the recorded ones: an error with an empty `code` and an empty `message`, about no crate, with the label "expected a table" at `sources` on line 5 of the policy.
///
/// Expected behavior:
/// - `verify --fast` exits with findings;
/// - its one line is exactly the line below: the stage's id, line 5 of `deny.toml`, and the label alone after "is not met".
#[test]
fn a_diagnostic_with_neither_code_nor_message_is_said_by_its_label_alone() {
    let printed = concat!(
        r#"{"fields":{"code":"","labels":[{"column":1,"line":5,"message":"expected a table","span":"sources"}],"message":"","severity":"error"},"type":"diagnostic"}"#,
        "\n"
    );
    let fake = Fake::clean().answering(
        "cargo deny --offline",
        Answer::Exits(1, String::new(), printed.to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[deny] deny.toml:5: `deny.toml` is not met: `sources` (expected a table). — fix: Run `cargo deny --offline --config deny.toml check licenses bans sources` to read its whole report, and follow its advice."
        ]
    );
}

/// The licences that the committed policy allows are the eight written
/// here, and it allows none for one crate alone.
///
/// Scenario: the tree's own `deny.toml`, as committed, is parsed as TOML.
///
/// Expected behavior:
/// - `allow` under `[licenses]` is exactly the list below, in the file's
///   order, so that allowing a licence is an edit of this test too, which a
///   reader of the change sees;
/// - `[licenses]` holds no `exceptions`, the other way of allowing one.
#[test]
fn the_licences_that_the_committed_policy_allows_are_the_eight_written_here() {
    use toml::Spanned;
    use toml::de::{DeTable, DeValue};

    let policy = include_str!("../../../../../deny.toml");
    let document = DeTable::parse(policy).expect("the policy is TOML");
    let Some(DeValue::Table(licences)) = document.get_ref().get("licenses").map(Spanned::get_ref)
    else {
        panic!("the policy holds `[licenses]`");
    };
    let Some(DeValue::Array(listed)) = licences.get("allow").map(Spanned::get_ref) else {
        panic!("`[licenses]` holds the list `allow`");
    };
    let allowed: Vec<String> = listed
        .iter()
        .filter_map(|licence| {
            if let DeValue::String(licence) = licence.get_ref() {
                Some(licence.to_string())
            } else {
                None
            }
        })
        .collect();

    assert_eq!(
        allowed.len(),
        listed.len(),
        "each entry is a licence's name"
    );
    assert_eq!(
        allowed,
        [
            "Apache-2.0",
            "MIT",
            "Unlicense",
            "Zlib",
            "BSD-3-Clause",
            "Unicode-3.0",
            "Apache-2.0 WITH LLVM-exception",
            "Unicode-DFS-2016",
        ]
    );
    assert!(licences.get("exceptions").is_none());
}
