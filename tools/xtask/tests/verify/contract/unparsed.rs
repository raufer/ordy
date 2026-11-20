// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file that does not parse: the compiler's one finding where a build
//! compiles the file, rustfmt's where no build here does, one line for each
//! of two such files, and still rustfmt's own failure where the file parses.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, exits, run, tool_lines};

/// What clippy and rustdoc printed for a syntax error, a message with no code;
/// rustdoc adds a summary with neither a place nor a code.
const SYNTAX: &str = r#"{"reason":"compiler-message","target":{"src_path":"/r/tools/xtask/src/main.rs"},"message":{"level":"error","code":null,"message":"unknown start of token: \\","spans":[{"file_name":"tools/xtask/src/main.rs","line_start":31,"is_primary":true}],"children":[]}}"#;
const ABORTED: &str = r#"{"reason":"compiler-message","target":{"src_path":"/r/tools/xtask/src/main.rs"},"message":{"level":"error","code":null,"message":"Compilation failed, aborting rustdoc","spans":[],"children":[]}}"#;

/// A syntax error that Clippy and rustdoc both report is one line, under one id.
///
/// Scenario: `verify --fast` runs on a machine where Clippy prints `SYNTAX` twice, and the documentation build prints it once and then `ABORTED`: what the two printed for a syntax error at line 31 of `tools/xtask/src/main.rs`, a message with no code, and rustdoc's summary, with neither a place nor a code.
///
/// Expected behavior:
/// - it exits 1;
/// - standard output is exactly the one line below: `[rustc]` at line 31 of that file, with the fix to run Clippy and read the whole message.
#[test]
fn a_syntax_error_that_clippy_and_rustdoc_both_report_is_one_line_under_one_id() {
    let fake = Fake::clean()
        .answering("cargo clippy", exits(101, &format!("{SYNTAX}\n{SYNTAX}")))
        .answering("cargo doc", exits(101, &format!("{SYNTAX}\n{ABORTED}")));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[rustc] tools/xtask/src/main.rs:31: Unknown start of token: \\. — fix: Run `cargo clippy --workspace --all-targets` to read the whole message, and change the code as it says."
        ]
    );
}

/// What `cargo fmt --check` printed on standard error for a `mod` that does
/// not parse, and what clippy and rustdoc printed for it, cut to the fields
/// that are read; the repository's root is written `/r`.
const UNPARSED_FMT: &str = "error: unknown start of token: \\\n  --> /r/tools/xtask/src/stages/doc.rs:30:39\n   |\n30 |         let tool = Tool::new(\"cargo\", \\&CARGO_INSTALL);\n   |                                       ^\n\nError writing files: failed to resolve mod `doc`: cannot parse /r/tools/xtask/src/stages/doc.rs\n";
const UNPARSED: &str = r#"{"reason":"compiler-message","target":{"src_path":"/r/tools/xtask/src/lib.rs"},"message":{"level":"error","code":null,"message":"unknown start of token: \\","spans":[{"file_name":"tools/xtask/src/stages/doc.rs","line_start":30,"is_primary":true}],"children":[]}}"#;

/// A file that does not parse is the compiler's one finding, and no failed tool.
///
/// Scenario: `verify --fast` runs on a machine where `cargo fmt --check` exits 1 with `UNPARSED_FMT` on standard error, Clippy prints `UNPARSED` twice and the documentation build once: what the three printed for a `mod` that does not parse at line 30 of `tools/xtask/src/stages/doc.rs`.
///
/// Expected behavior:
/// - it exits 1;
/// - standard output is exactly the one line below: `[rustc]` at line 30 of that file;
/// - no tool is reported as failed;
/// - the note of `rustfmt` counts 0 findings and 0 failed tools.
#[test]
fn a_file_that_does_not_parse_is_the_compiler_s_one_finding_and_no_failed_tool() {
    let fake = Fake::clean()
        .answering(
            "cargo fmt",
            Answer::Exits(1, String::new(), UNPARSED_FMT.to_owned()),
        )
        .answering(
            "cargo clippy",
            exits(101, &format!("{UNPARSED}\n{UNPARSED}")),
        )
        .answering("cargo doc", exits(101, UNPARSED));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[rustc] tools/xtask/src/stages/doc.rs:30: Unknown start of token: \\. — fix: Run `cargo clippy --workspace --all-targets` to read the whole message, and change the code as it says."
        ]
    );
    assert_eq!(tool_lines(&run.err), Vec::<&str>::new());
    assert!(run.err.contains(
        &"note: `rustfmt` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).".to_owned()
    ));
}

/// What `cargo fmt --check` printed on standard error for a `mod` that `cfg`
/// leaves out of this machine's build, `#[cfg(windows)] mod win;` in the
/// tool's binary, which does not parse; Clippy printed no message for it.
const UNBUILT_FMT: &str = "error: unknown start of token: \\\n --> /r/tools/xtask/src/win.rs:4:18\n  |\n4 | fn f() { let a = \\&1; }\n  |                  ^\n\nError writing files: failed to resolve mod `win`: cannot parse /r/tools/xtask/src/win.rs\n";
const UNBUILT: &str = "[rustfmt] tools/xtask/src/win.rs:4: The file does not parse: unknown start of token: \\. — fix: Correct the code at that line as the message says; `cargo fmt --all --check` prints the whole of it.";

/// A file that does not parse, and that no build here compiles, is rustfmt's one finding.
///
/// Scenario: `verify --fast` runs on a machine where `cargo fmt --check` exits 1 with `UNBUILT_FMT` on standard error: what it printed for `tools/xtask/src/win.rs`, a `mod` that `cfg` leaves out of this machine's build and that does not parse at line 4. Clippy and the documentation build report nothing.
///
/// Expected behavior:
/// - it exits 1;
/// - standard output is exactly `UNBUILT`: `[rustfmt]` at line 4 of that file, with the parser's message and the fix;
/// - no tool is reported as failed;
/// - the note of `rustfmt` counts 1 finding and 0 failed tools.
#[test]
fn a_file_that_does_not_parse_and_that_no_build_here_compiles_is_rustfmt_s_one_finding() {
    let fake = Fake::clean().answering(
        "cargo fmt",
        Answer::Exits(1, String::new(), UNBUILT_FMT.to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [UNBUILT]);
    assert_eq!(tool_lines(&run.err), Vec::<&str>::new());
    assert!(run.err.contains(
        &"note: `rustfmt` ran in 0.00 s, with 1 finding(s) and 0 failed tool(s).".to_owned()
    ));
}

/// Two files that do not parse, one built here and one not, are one line each.
///
/// Scenario: `verify --fast` runs on a machine where `cargo fmt --check` exits 1 with `UNPARSED_FMT` and then `UNBUILT_FMT` on standard error, and Clippy and the documentation build print `UNPARSED`, which reports the first file alone.
///
/// Expected behavior:
/// - it exits 1;
/// - standard output holds two lines: the compiler's `[rustc]` at line 30 of `tools/xtask/src/stages/doc.rs`, then `UNBUILT`, rustfmt's own at line 4 of `tools/xtask/src/win.rs`;
/// - no tool is reported as failed.
#[test]
fn two_files_that_do_not_parse_one_built_and_one_not_are_one_line_each() {
    let fake = Fake::clean()
        .answering(
            "cargo fmt",
            Answer::Exits(1, String::new(), format!("{UNPARSED_FMT}{UNBUILT_FMT}")),
        )
        .answering(
            "cargo clippy",
            exits(101, &format!("{UNPARSED}\n{UNPARSED}")),
        )
        .answering("cargo doc", exits(101, UNPARSED));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[rustc] tools/xtask/src/stages/doc.rs:30: Unknown start of token: \\. — fix: Run `cargo clippy --workspace --all-targets` to read the whole message, and change the code as it says.",
            UNBUILT,
        ]
    );
    assert_eq!(tool_lines(&run.err), Vec::<&str>::new());
}

/// A formatter that fails, and names no file that does not parse, is still its own failure.
///
/// Scenario: `verify --fast` runs on a machine where `cargo fmt --check` exits 1 and prints its own refusal on standard error, that a crate it was given is no member of the workspace, with no diagnostic of the parser.
///
/// Expected behavior:
/// - it exits 2;
/// - standard error holds one line of a failed tool, which opens ``tool `rustfmt` failed: `cargo fmt` ended with code 1``.
#[test]
fn a_formatter_that_fails_and_names_no_file_that_does_not_parse_is_still_its_failure() {
    let refused = "package `nonexistent` is not a member of the workspace\nThis utility formats all bin and lib files of the current crate using rustfmt.\n";
    let fake = Fake::clean().answering(
        "cargo fmt",
        Answer::Exits(1, String::new(), refused.to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    let lines = tool_lines(&run.err);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("tool `rustfmt` failed: `cargo fmt` ended with code 1"));
}
