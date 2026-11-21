// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table that tells Claude Code which hook to call when:
//! `.claude/settings.json`, as the repository holds it.

use serde_json::Value;

/// The table names the one shim for four events, by the project's folder,
/// and holds no other setting.
///
/// Scenario: the committed `.claude/settings.json`, read as JSON.
///
/// Expected behavior:
/// - its one key is `hooks`, and the events are `PreToolUse`,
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

    assert_eq!(keys(&table), ["hooks"]);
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
