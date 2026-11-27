// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table that tells Claude Code which hook to call when, and the one
//! variable that it starts a session with: `.claude/settings.json`, as the
//! repository holds it.
//!
//! The variable is the harness's own, `CLAUDE_CODE_DISABLE_SHIP`. Set to
//! `1`, it turns the harness's own commands `/ship` and `/steward` off,
//! from Claude Code 2.1.331 on: typed while the variable applies, either
//! says that it is turned off, and nothing of the harness's starts. Those
//! commands know no rule of this repository, which is why the file turns
//! them off. It turns off no more than that: with the variable applying,
//! the harness no longer keeps the two names, so a command that a person
//! has under one of them, in their own folder, loads and starts.
//!
//! What stands between the file and its effect, which the file cannot
//! give:
//!
//! - **Where the session starts.** The harness reads this file from the
//!   folder that a session is started in. A session started at the top of
//!   a checkout reads it; one started in a folder below the top reads
//!   neither the variable nor the table of hooks.
//! - **Trust.** Most values of a project's `env` apply only where the
//!   folder, or one above it, is trusted, or the session runs in `-p`
//!   mode; the values that the harness classes as safe apply at startup
//!   from every file. No page of the harness says which class this
//!   variable is in, and nothing here rests on either.
//! - **A person's own settings.** A user's own file gives way to this
//!   one; `.claude/settings.local.json`, a file given with `--settings`
//!   and managed settings win over it, and may set the variable otherwise.
//! - **The harness's version.** One older than 2.1.331 does not know the
//!   variable.
//!
//! A session that is running when the file arrives takes a value of `env`
//! that is added or changed when the file is saved, and from then on
//! refuses the command as turned off; a variable that is taken out waits
//! for the next session.

use serde_json::Value;

/// The table names the one shim for four events, by the project's folder,
/// and the file holds one setting beside it.
///
/// Scenario: the committed `.claude/settings.json`, read as JSON.
///
/// Expected behavior:
/// - its keys are `env` and `hooks`, and the events are `PreToolUse`,
///   `SessionStart` and `Stop`;
/// - the four commands are the shim, by `"$CLAUDE_PROJECT_DIR"`, with
///   `start`, `shell`, `edit` and `stop`;
/// - the two guards are matched to `Bash` and to the three tools that write
///   a file, and each blocks the call when the hook itself fails;
/// - the shim's own limit of 100 s and the 5 s after which it ends a
///   program for good, which it takes where it is started with no others,
///   as these four do not, end together fifteen seconds or more before the
///   harness's limit for a stop, 120 s.
#[test]
fn the_table_names_the_shim_for_four_events_and_nothing_else() {
    let table: Value = serde_json::from_str(include_str!("../../../../../.claude/settings.json"))
        .expect("the table is JSON");
    let keys = |value: &Value| -> Vec<String> {
        let mut keys: Vec<String> = value
            .as_object()
            .map_or_default(|object| object.keys().cloned().collect());
        keys.sort();
        keys
    };
    let hooks = &table["hooks"];
    let mut rows = Vec::new();
    for event in keys(hooks) {
        for group in hooks[&event].as_array().into_iter().flatten() {
            for hook in group["hooks"].as_array().into_iter().flatten() {
                rows.push((
                    event.clone(),
                    group["matcher"].as_str().unwrap_or_default().to_owned(),
                    hook["command"].as_str().unwrap_or_default().to_owned(),
                    hook["onFailure"].as_str().unwrap_or_default().to_owned(),
                    hook["timeout"].as_u64(),
                    hook["type"].as_str().unwrap_or_default().to_owned(),
                ));
            }
        }
    }
    let row = |event: &str, matcher: &str, word: &str, on_failure: &str, timeout: u64| {
        (
            event.to_owned(),
            matcher.to_owned(),
            format!("\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/hook.sh {word}"),
            on_failure.to_owned(),
            Some(timeout),
            "command".to_owned(),
        )
    };

    assert_eq!(keys(&table), ["env", "hooks"]);
    assert_eq!(keys(hooks), ["PreToolUse", "SessionStart", "Stop"]);
    assert_eq!(
        rows,
        [
            row("PreToolUse", "Bash", "shell", "block", 10),
            row("PreToolUse", "Edit|Write|NotebookEdit", "edit", "block", 10),
            row("SessionStart", "", "start", "", 10),
            row("Stop", "", "stop", "", 120),
        ]
    );
    let shim = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.claude/hooks/hook.sh"
    ))
    .expect("the shim is read");
    assert!(shim.contains("\nlimit=${2:-100}\ngrace=${3:-5}\n"));
    let harness = rows
        .iter()
        .find(|row| row.0 == "Stop")
        .and_then(|row| row.4)
        .expect("the table gives a stop its limit");
    assert!(harness >= 100 + 5 + 15, "{harness}");
}

/// The file turns the harness's own command to ship off, and sets no other
/// variable.
///
/// Scenario: the committed `.claude/settings.json`, read as JSON.
///
/// Expected behavior:
/// - `env` is one variable, `CLAUDE_CODE_DISABLE_SHIP`, set to the text `1`.
#[test]
fn the_file_turns_the_harness_s_own_command_to_ship_off_and_sets_no_other_variable() {
    let table: Value = serde_json::from_str(include_str!("../../../../../.claude/settings.json"))
        .expect("the table is JSON");

    assert_eq!(
        table["env"],
        serde_json::json!({ "CLAUDE_CODE_DISABLE_SHIP": "1" })
    );
}
