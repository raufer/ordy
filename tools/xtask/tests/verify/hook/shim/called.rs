// SPDX-License-Identifier: MIT OR Apache-2.0
//! What of a shell call the shim reads to decide: the command of
//! `tool_input`, as the input spells it; and that a call in which it finds
//! no one command, or whose command holds an escape that it does not read,
//! starts the program.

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
/// Scenario: nine calls whose command the tool's own test does not judge,
/// and whose description it does: a forced push, a run of every test and
/// the hooks' key as the description, after the command and before it; the
/// call written over several lines; other keys after the two; a
/// description that quotes a key `command` with a forced push as its value;
/// one that ends in a backslash; a command that holds quotes and an escaped
/// backslash itself; and a command of three lines that holds each escape of
/// JSON for a blank, and an escaped solidus.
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
    let commands = [
        "ls -la",
        "git status",
        "ls",
        "echo \"a\\\\\" 'b'",
        "ls /tmp\n\tcat a.txt\r\nprintf x\u{8}\u{c}",
    ];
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
        call_with(
            r#""command":"ls \/tmp\n\tcat a.txt\r\nprintf x\b\f","description":"git push --force""#,
        ),
    ];

    let started = started_for("described", &inputs).expect("the shim runs");

    assert_eq!(started, [(true, false); 9]);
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

/// A call in which the shim finds no one command starts the program, which
/// decides, whatever the call holds.
///
/// Scenario: 33 calls with no word in them that the tool judges, each a
/// shape in which a reader of JSON finds no one string as the command of
/// `tool_input`, or finds none at all: two keys `command`; a key written
/// with an escape beside the plain one; the key at the top and none in
/// `tool_input`; the key in an object of `tool_input` and none in it; a
/// number, a list, an object, `null` and `true` as its value; the input cut
/// inside the key, after it, after its colon, inside its value and after
/// its value; two `tool_input`; a `tool_input` that is no object; text
/// after the input's end; a byte order mark before it; between two
/// strings, a doubled colon, a doubled comma, a comma before the closing
/// brace, a letter of no word of JSON, and a blank alone; a `tool_input`
/// one level down and none at the top, with its `command` inside it and
/// with a `command` beside it; a `command` one level down beside
/// `tool_input`; a second `tool_input` that holds no command; 70 brackets
/// between two strings; and, after the input's end, a brace closed and one
/// opened, an object, and a string; an escape that JSON does not have;
/// and a key that is `command` but for an escaped backslash inside it.
///
/// Expected behavior:
/// - the tool's own test judges none of the 33 inputs, read whole;
/// - each run exits 0, and the stand-in for the tool was started.
#[test]
fn a_call_in_which_the_shim_finds_no_one_command_starts_the_program() {
    let cut = |at: &str| {
        let whole = call_with(r#""command":"ls -la","description":"List the files""#);
        let end = whole.find(at).expect("the input holds the place") + at.len();
        whole.get(..end).unwrap_or_default().to_owned()
    };
    let inputs = [
        call_with(r#""command":"ls","command":"ls -la""#),
        call_with(r#""command":"ls","\u0063ommand":"ls -la""#),
        format!(
            r#"{{"command":"ls","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{}}}"#,
            r#"{"cmd":"ls -la"}"#
        ),
        call_with(r#""options":{"command":"ls"},"description":"List the files""#),
        call_with(r#""command":5,"description":"List the files""#),
        call_with(r#""command":["ls","-la"]"#),
        call_with(r#""command":{"line":"ls"},"description":"List the files""#),
        call_with(r#""command":null"#),
        call_with(r#""command":true"#),
        cut(r#""tool_input":{"comm"#),
        cut(r#""tool_input":{"command""#),
        cut(r#""tool_input":{"command":"#),
        cut(r#""tool_input":{"command":"ls"#),
        cut(r#""tool_input":{"command":"ls -la""#),
        r#"{"tool_input":{"command":"ls"},"tool_input":{"command":"ls -la"}}"#.to_owned(),
        r#"{"tool_input":"ls","options":{"command":"ls -la"}}"#.to_owned(),
        format!("{} and more", call_with(r#""command":"ls""#)),
        format!("\u{feff}{}", call_with(r#""command":"ls""#)),
        call_with(r#""command":"ls","description"::"List the files""#),
        call_with(r#""command":"ls",,"description":"List the files""#),
        call_with(r#""command":"ls","description":"List the files","#),
        call_with(r#""command":"ls","description":x"List the files""#),
        call_with(r#""command":"ls" "description":"List the files""#),
        r#"{"hook_event_name":"PreToolUse","options":{"tool_input":{"command":"ls"}}}"#.to_owned(),
        r#"{"hook_event_name":"PreToolUse","options":{"tool_input":{"x":"y"},"command":"ls"}}"#
            .to_owned(),
        r#"{"options":{"command":"ls"},"tool_input":{"description":"List the files"}}"#.to_owned(),
        r#"{"tool_input":{"command":"ls"},"tool_input":{"description":"List the files"}}"#
            .to_owned(),
        format!(
            r#"{{"tool_input":{{"command":"ls"}},"depth":{}{}}}"#,
            "[".repeat(70),
            "]".repeat(70)
        ),
        format!("{}}}{{", call_with(r#""command":"ls""#)),
        format!("{}{{}}", call_with(r#""command":"ls""#)),
        format!("{}\"x", call_with(r#""command":"ls""#)),
        call_with(r#""command":"ls \x41","description":"List the files""#),
        call_with(r#""comm\\and":"ls","description":"List the files""#),
    ];
    assert!(!inputs.iter().any(|input| judged(input)));

    let started = started_for("untold", &inputs).expect("the shim runs");

    assert_eq!(started, [(true, true); 33]);
}

/// A command that holds `\u` starts the program, since the shim does not
/// work out the character that the escape stands for.
///
/// Scenario: four refused commands with one character written as an
/// escape: the `s` of `push`, the `g` of `git`, the dash of `-n`, and two
/// quotes inside `push`; two commands that the tool does not judge, one
/// with an accented letter as an escape and one with a control character
/// as a serializer writes it; and two controls with no escape of a
/// character: a command whose own text holds a backslash and a `u`, and
/// the accented letter written as itself.
///
/// Expected behavior:
/// - a reader of JSON reads each of the first four as a command that the
///   tool's own test judges, and each of the other four as one that it does
///   not;
/// - each run exits 0;
/// - the stand-in for the tool was started for each of the six that hold
///   the escape, and for neither control.
#[test]
fn a_command_that_holds_an_escape_of_a_character_starts_the_program() {
    let inputs = [
        call_with(r#""command":"git pu\u0073h --force","description":"Push""#),
        call_with(r#""command":"\u0067it push --force","description":"Push""#),
        call_with(r#""command":"git commit \u002dn -m x","description":"Commit""#),
        call_with(r#""command":"git pu\u0022\u0022sh --force","description":"Push""#),
        call_with(r#""command":"ls caf\u00e9","description":"List""#),
        call_with(r#""command":"printf 'a\u0001b'","description":"Print""#),
        call_with(r#""command":"printf '\\u00e9'","description":"Print""#),
        call_with(r#""command":"ls café","description":"List""#),
    ];
    let read: Vec<bool> = inputs
        .iter()
        .map(|input| {
            let call: serde_json::Value = serde_json::from_str(input).expect("the input is JSON");
            judged(call["tool_input"]["command"].as_str().unwrap_or_default())
        })
        .collect();
    assert_eq!(read, [true, true, true, true, false, false, false, false]);

    let started = started_for("escaped", &inputs).expect("the shim runs");

    let mut expected = [(true, true); 8];
    expected[6] = (true, false);
    expected[7] = (true, false);
    assert_eq!(started, expected);
}

/// With the program missing, a call that the shim does not read is refused,
/// and the refusal says why it was not read.
///
/// Scenario: with the program missing and no `cargo` on `PATH`: a command
/// that the tool does not judge and that holds `\u`; and a call with two
/// keys `command`, neither judged.
///
/// Expected behavior:
/// - each run exits 2 and prints nothing on standard output;
/// - the first refusal says that the command holds `\u`, an escape that the
///   script does not read, and to write the character itself or to put the
///   command in a file;
/// - the second says that the script finds no one command in the call's
///   input.
#[test]
fn with_the_program_missing_a_call_that_the_shim_does_not_read_says_why() {
    let scratch = Scratch::new("unread-missing").expect("the scratch folder is made");
    let refused = |why: &str| {
        format!(
            "The guard could not start, so it refuses this line and does not pass it unjudged: the repository's tool is not built for this checkout. Its build could not be started: `cargo` is not on `PATH`. {why}\n"
        )
    };

    let escaped = scratch
        .run(
            "shell",
            &call_with(r#""command":"ls caf\u00e9","description":"List""#),
            &scratch.stand_ins(),
            &[],
        )
        .expect("the shim runs");
    let untold = scratch
        .run(
            "shell",
            &call_with(r#""command":"ls","command":"ls -la""#),
            &scratch.stand_ins(),
            &[],
        )
        .expect("the shim runs");

    assert_eq!((escaped.code, escaped.out.as_str()), (Some(2), ""));
    assert_eq!(
        escaped.err,
        refused(
            "This call's command holds `\\u`, an escape that the script does not read, so the call is handed to the program unread, and it is refused while the program is missing. Write the character itself, or put the command in a file and run that."
        )
    );
    assert_eq!((untold.code, untold.out.as_str()), (Some(2), ""));
    assert_eq!(
        untold.err,
        refused(
            "The script finds no one command in this call's input, so the call is handed to the program unread, and it is refused while the program is missing."
        )
    );
}
