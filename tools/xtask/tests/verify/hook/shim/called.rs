// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a shell call the shim reads to decide: the call's command, as
//! the input spells it, and the input whole where it cannot tell the
//! command from the rest.

use xtask::hook::shell::judged;

use crate::hook::shim::{Scratch, beside};

/// A call of the `Bash` tool as the harness gives it to the hook, with
/// `fields` as the text of its `tool_input`.
fn call_with(fields: &str) -> String {
    format!(
        r#"{{"session_id":"abc123","cwd":"/r","permission_mode":"default","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{{{fields}}},"tool_use_id":"toolu_01ABC123"}}"#
    )
}

/// `text` as a string of JSON, with its quotes.
fn quoted(text: &str) -> String {
    serde_json::json!(text).to_string()
}

/// Gives each of `inputs` to the shim, with a stand-in for the tool that
/// records its start and answers nothing; returns, for each, whether the
/// run exited 0 and whether the stand-in was started. One folder serves
/// every input, each with a record of its own, and the inputs run beside
/// each other.
fn started_for(name: &str, inputs: &[String]) -> std::io::Result<Vec<(bool, bool)>> {
    let scratch = Scratch::new(name)?;
    scratch.tool("exit 0")?;
    let path = scratch.stand_ins();
    let numbered: Vec<(usize, &String)> = inputs.iter().enumerate().collect();
    let run = |(at, input): (usize, &String)| -> std::io::Result<(bool, bool)> {
        let record = format!("-{at}");
        let vars = [("HOOK_TEST_RECORD", record.as_str())];
        let ran = scratch.run("shell", input, &path, &vars)?;
        Ok((ran.code == Some(0), scratch.recorded(&record)))
    };
    beside(numbered, &run).into_iter().collect()
}

/// A description that reads as a refused command starts no program.
///
/// Scenario: eight calls whose command the tool's own test does not judge,
/// and whose description it does: a forced push, a run of every test and
/// the hooks' key as the description, after the command and before it; the
/// call written over several lines; other keys after the two; a
/// description that quotes a key `command` with a forced push as its value;
/// one that ends in a backslash; and a command that holds quotes and an
/// escaped backslash itself.
///
/// Expected behavior:
/// - the tool's own test judges each of the four descriptions written
///   plainly, and none of the commands;
/// - each run exits 0, and the stand-in for the tool was not started.
#[test]
fn a_description_that_reads_as_a_refused_command_starts_no_program() {
    let descriptions = [
        "git push --force",
        "cargo test",
        "git config core.hooksPath /dev/null",
        "git push -f \\",
    ];
    let commands = ["ls -la", "git status", "ls", "echo \"a\\\\\" 'b'"];
    assert!(descriptions.iter().all(|line| judged(line)));
    assert!(!commands.iter().any(|line| judged(line)));
    let inputs = [
        call_with(r#""command":"ls -la","description":"git push --force""#),
        call_with(r#""description":"git push --force","command":"ls -la""#),
        call_with(r#""command":"git status","description":"cargo test""#),
        call_with("\n    \"command\": \"ls -la\",\n    \"description\": \"git push --force\"\n  "),
        call_with(
            r#""command":"git status","description":"git config core.hooksPath /dev/null","timeout":120000,"run_in_background":false"#,
        ),
        call_with(&format!(
            r#""command":"ls","description":{}"#,
            quoted(r#"run "command": "git push -f""#)
        )),
        call_with(&format!(
            r#""description":{},"command":"ls""#,
            quoted("git push -f \\")
        )),
        call_with(&format!(
            r#""command":{},"description":"git push --force""#,
            quoted("echo \"a\\\\\" 'b'")
        )),
    ];

    let started = started_for("described", &inputs).expect("the shim runs");

    assert_eq!(started, [(true, false); 8]);
}

/// A command that the tool judges reaches the program wherever its key
/// stands in the call.
///
/// Scenario: six calls whose command the tool's own test judges: after its
/// description; with blanks, a tab and a line feed around its colon; after
/// a description that ends in a backslash; after one that holds quotes;
/// with quotes and an escaped quote before its deciding words; and with an
/// escaped backslash before the quote that closes it.
///
/// Expected behavior:
/// - the tool's own test judges each of the four commands;
/// - each run exits 0, and the stand-in for the tool was started.
#[test]
fn a_command_that_the_tool_judges_reaches_the_program_wherever_its_key_stands() {
    let commands = [
        "git push --force",
        "cargo test",
        "echo \"x\\\"; git push -f",
        "cargo t; echo a\\",
    ];
    assert!(commands.iter().all(|line| judged(line)));
    let inputs = [
        call_with(r#""description":"List the files","command":"git push --force""#),
        call_with("\"command\" \t:\n \"git push --force\" , \"description\" : \"Push\""),
        call_with(&format!(
            r#""description":{},"command":"git push --force""#,
            quoted("ends in a backslash \\")
        )),
        call_with(&format!(
            r#""description":{},"command":"cargo test""#,
            quoted(r#"a "quoted" word"#)
        )),
        call_with(&format!(
            r#""command":{},"description":"Push""#,
            quoted("echo \"x\\\"; git push -f")
        )),
        call_with(&format!(
            r#""command":{},"description":"Run the tests""#,
            quoted("cargo t; echo a\\")
        )),
    ];

    let started = started_for("keyed", &inputs).expect("the shim runs");

    assert_eq!(started, [(true, true); 6]);
}

/// Where the shim cannot tell the command from the rest of the input, it
/// reads the input whole.
///
/// Scenario: ten calls that a reader of JSON reads otherwise than their
/// first key `command` says, or that give no one string as the command,
/// each with a forced push somewhere in it: two keys `command`, the push
/// as the second and as the first; two harmless keys `command` and the push
/// as the description; a key written with an escape, which a reader takes
/// for `command`, after the plain key and before it; a key that holds an
/// escaped quote before the word; a key `command` outside `tool_input` and
/// one inside; a `command` that is a list, and one that is an object; and
/// an input that ends after the key, before any value.
///
/// Expected behavior:
/// - each run exits 0, and the stand-in for the tool was started.
#[test]
fn where_the_command_cannot_be_told_the_input_is_read_whole() {
    let inputs = [
        call_with(r#""command":"ls","command":"git push -f""#),
        call_with(r#""command":"git push -f","command":"ls""#),
        call_with(r#""command":"ls","command":"ls -la","description":"git push -f""#),
        call_with(r#""command":"ls","\u0063ommand":"git push -f""#),
        call_with(r#""\u0063ommand":"git push -f","command":"ls""#),
        call_with(r#""x\"command":"git push -f","command":"ls""#),
        format!(
            r#"{{"command":"ls","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{}}}"#,
            r#"{"command":"git push -f"}"#
        ),
        call_with(r#""command":["ls", "git push -f"]"#),
        call_with(r#""command":{"line":"git push -f"},"description":"ls""#),
        r#"{"tool_input":{"description":"git push -f","command":"#.to_owned(),
    ];

    let started = started_for("untold", &inputs).expect("the shim runs");

    assert_eq!(started, [(true, true); 10]);
}
