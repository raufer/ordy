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
//!
//! The file is read whole: its own keys, the keys of each group of an
//! event and the keys of each hook, since a key that this file does not
//! state today may change how a guard runs. The harness's reference says
//! that a hook with `async` runs in the background without blocking, and
//! that the command of a hook with `if` runs only for a tool call that
//! matches its pattern. A key that an object states twice is a failure
//! too: the reader of JSON that these tests use keeps the second of the
//! two and says nothing.

use serde_json::Value;

/// The file, as the repository holds it.
const FILE: &str = include_str!("../../../../../.claude/settings.json");

/// One hook of the table: its event, its group's matcher, its own keys,
/// its command, what it does when it fails, its time limit and its type.
type Row = (
    String,
    String,
    Vec<String>,
    String,
    String,
    Option<u64>,
    String,
);

/// Holds what a text of the table says, read whole.
#[derive(Debug, PartialEq, Eq)]
struct Table {
    /// The keys of the file, and the keys of its `hooks`.
    keys: (Vec<String>, Vec<String>),
    /// Each group of each event: the event and the group's keys.
    groups: Vec<(String, Vec<String>)>,
    /// Each hook, in the order of its event's name and then of the file.
    rows: Vec<Row>,
    /// Each key that an object states a second time.
    twice: Vec<String>,
}

/// The keys of a JSON object, sorted; none for any other value.
fn keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value
        .as_object()
        .map_or_default(|object| object.keys().cloned().collect());
    keys.sort();
    keys
}

/// Returns each key that an object of the JSON `text` states a second
/// time, in the text's order. A key is a string with a colon after it,
/// read as JSON reads it, so that an escape hides no second statement.
fn twice(text: &str) -> Vec<String> {
    let mut open: Vec<Option<Vec<String>>> = Vec::new();
    let mut found = Vec::new();
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '{' => open.push(Some(Vec::new())),
            '[' => open.push(None),
            '}' | ']' => drop(open.pop()),
            '"' => {
                let mut written = String::from('"');
                while let Some(inside) = characters.next() {
                    written.push(inside);
                    match inside {
                        '"' => break,
                        '\\' => written.extend(characters.next()),
                        _ => {}
                    }
                }
                while characters.peek().is_some_and(|next| next.is_whitespace()) {
                    characters.next();
                }
                let key = serde_json::from_str::<String>(&written).unwrap_or(written);
                let stated = open.last_mut().and_then(Option::as_mut);
                match stated.filter(|_| characters.peek() == Some(&':')) {
                    Some(stated) if stated.contains(&key) => found.push(key),
                    Some(stated) => stated.push(key),
                    None => {}
                }
            }
            _ => {}
        }
    }
    found
}

/// Reads `text` as the table, whole. A text that is no JSON reads as a
/// table that holds nothing.
fn read(text: &str) -> Table {
    let table: Value = serde_json::from_str(text).unwrap_or_default();
    let member = |value: &Value, key: &str| value.get(key).cloned().unwrap_or_default();
    let text_of = |value: &Value, key: &str| {
        let member = value.get(key).and_then(Value::as_str);
        member.unwrap_or_default().to_owned()
    };
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let hooks = member(&table, "hooks");
    let mut groups = Vec::new();
    let mut rows = Vec::new();
    for event in keys(&hooks) {
        for group in list(&member(&hooks, &event)) {
            groups.push((event.clone(), keys(&group)));
            for hook in list(&member(&group, "hooks")) {
                rows.push((
                    event.clone(),
                    text_of(&group, "matcher"),
                    keys(&hook),
                    text_of(&hook, "command"),
                    text_of(&hook, "onFailure"),
                    hook.get("timeout").and_then(Value::as_u64),
                    text_of(&hook, "type"),
                ));
            }
        }
    }
    Table {
        keys: (keys(&table), keys(&hooks)),
        groups,
        rows,
        twice: twice(text),
    }
}

/// The table as this file states it: three events, four groups, four
/// hooks, and no key twice.
fn stated() -> Table {
    let names = |keys: &[&str]| keys.iter().map(|key| (*key).to_owned()).collect::<Vec<_>>();
    let group = |event: &str, keys: &[&str]| (event.to_owned(), names(keys));
    let row = |event: &str, matcher: &str, word: &str, on_failure: &str, timeout: u64| {
        let mut keys = names(&["command", "timeout", "type"]);
        if !on_failure.is_empty() {
            keys.insert(1, "onFailure".to_owned());
        }
        (
            event.to_owned(),
            matcher.to_owned(),
            keys,
            format!("\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/hook.sh {word}"),
            on_failure.to_owned(),
            Some(timeout),
            "command".to_owned(),
        )
    };
    Table {
        keys: (
            names(&["env", "hooks"]),
            names(&["PreToolUse", "SessionStart", "Stop"]),
        ),
        groups: vec![
            group("PreToolUse", &["hooks", "matcher"]),
            group("PreToolUse", &["hooks", "matcher"]),
            group("SessionStart", &["hooks"]),
            group("Stop", &["hooks"]),
        ],
        rows: vec![
            row("PreToolUse", "Bash", "shell", "block", 10),
            row("PreToolUse", "Edit|Write|NotebookEdit", "edit", "block", 10),
            row("SessionStart", "", "start", "", 10),
            row("Stop", "", "stop", "", 120),
        ],
        twice: Vec::new(),
    }
}

/// The table names the one shim for four events, by the project's folder,
/// and the file holds one setting beside it.
///
/// Scenario: the committed `.claude/settings.json`, read whole.
///
/// Expected behavior:
/// - its keys are `env` and `hooks`, and the events are `PreToolUse`,
///   `SessionStart` and `Stop`;
/// - the events hold four groups, the two of `PreToolUse` with the keys
///   `hooks` and `matcher` and the other two with `hooks` alone;
/// - the four commands are the shim, by `"$CLAUDE_PROJECT_DIR"`, with
///   `start`, `shell`, `edit` and `stop`;
/// - the two guards are matched to `Bash` and to the three tools that write
///   a file, and each blocks the call when the hook itself fails;
/// - each hook's keys are `command`, `timeout` and `type`, with `onFailure`
///   for the two guards, and no other;
/// - no object of the file states a key twice;
/// - the shim's own limit of 100 s and the 5 s after which it ends a
///   program for good, which it takes where it is started with no others,
///   as these four do not, end together fifteen seconds or more before the
///   harness's limit for a stop, 120 s.
#[test]
fn the_table_names_the_shim_for_four_events_and_nothing_else() {
    let (table, stated) = (read(FILE), stated());

    assert_eq!(table.keys, stated.keys);
    assert_eq!(table.groups, stated.groups);
    assert_eq!(table.rows, stated.rows);
    assert_eq!(table.twice, stated.twice);
    let shim = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.claude/hooks/hook.sh"
    ))
    .expect("the shim is read");
    assert!(shim.contains("\nlimit=${2:-100}\ngrace=${3:-5}\n"));
    let harness = table
        .rows
        .iter()
        .find(|row| row.0 == "Stop")
        .and_then(|row| row.5)
        .expect("the table gives a stop its limit");
    assert!(harness >= 100 + 5 + 15, "{harness}");
}

/// The committed file as JSON, and written on one line.
fn on_one_line() -> (Value, String) {
    let file: Value = serde_json::from_str(FILE).unwrap_or_default();
    let line = file.to_string();
    (file, line)
}

/// `line` with its first `from` changed to `to`, as a text and as JSON;
/// nothing where the change does not take, or leaves no JSON.
fn planted(line: &str, from: &str, to: &str) -> Option<(String, Value)> {
    let text = line.replacen(from, to, 1);
    let value = serde_json::from_str(&text).ok()?;
    (text != line).then_some((text, value))
}

/// A key added or taken out, in a hook, a group, the events or the file,
/// reads as another table.
///
/// Scenario: the committed file written on one line, then changed in one
/// place at a time, thirteen times: a key added to each of the four hooks
/// (`once`, `statusMessage`, `if`, `async`) and one that the harness does
/// not have; a key beside `hooks` in a group that has a matcher and in one
/// that has none; a group with no hook, with a key of its own and with
/// `hooks` alone; a third key of the file and a fourth event; and
/// `onFailure` and `timeout` each taken out of a hook.
///
/// Expected behavior:
/// - the file on one line reads as the stated table;
/// - each of the thirteen changes takes: the text differs from the file's,
///   and is JSON;
/// - each reads as another table than the stated one.
#[test]
fn a_key_added_or_taken_out_reads_as_another_table() {
    let (_, line) = on_one_line();
    let changed = [
        (
            "hook.sh shell\",\"timeout\":10",
            "hook.sh shell\",\"once\":true,\"timeout\":10",
        ),
        (
            "hook.sh edit\",\"timeout\":10",
            "hook.sh edit\",\"statusMessage\":\"Judging\",\"timeout\":10",
        ),
        (
            "hook.sh start\",\"timeout\":10",
            "hook.sh start\",\"if\":\"Bash(ls *)\",\"timeout\":10",
        ),
        (
            "hook.sh stop\",\"timeout\":120",
            "hook.sh stop\",\"async\":true,\"timeout\":120",
        ),
        (
            "hook.sh shell\",\"timeout\":10",
            "hook.sh shell\",\"note\":\"kept\",\"timeout\":10",
        ),
        (
            "{\"matcher\":\"Bash\",",
            "{\"matcher\":\"Bash\",\"if\":\"Bash(ls *)\",",
        ),
        ("\"Stop\":[{", "\"Stop\":[{\"matcher\":\"*\","),
        ("\"Stop\":[", "\"Stop\":[{\"hooks\":[],\"async\":true},"),
        ("\"Stop\":[", "\"Stop\":[{\"hooks\":[]},"),
        ("{\"env\":", "{\"permissions\":{},\"env\":"),
        ("\"hooks\":{", "\"hooks\":{\"PostToolUse\":[],"),
        (
            "hook.sh edit\",\"timeout\":10,\"onFailure\":\"block\"",
            "hook.sh edit\",\"timeout\":10",
        ),
        ("hook.sh stop\",\"timeout\":120", "hook.sh stop\""),
    ];

    assert_eq!(read(&line), stated());
    for (from, to) in changed {
        let (text, _) = planted(&line, from, to).expect("the change takes");
        assert_ne!(read(&text), stated(), "{to}");
    }
}

/// A value changed, of any key that the table states, reads as another
/// table.
///
/// Scenario: the committed file written on one line, then changed in one
/// value at a time, seven times: a guard's matcher widened, and the other's
/// narrowed; a hook's word after the shim changed; `onFailure` set to
/// `continue`; a guard's time limit raised, and the stop's lowered; and a
/// hook's type changed.
///
/// Expected behavior:
/// - each of the seven changes takes: the text differs from the file's, and
///   is JSON;
/// - each reads as another table than the stated one.
#[test]
fn a_value_changed_reads_as_another_table() {
    let (_, line) = on_one_line();
    let changed = [
        ("\"matcher\":\"Bash\"", "\"matcher\":\"Bash|Read\""),
        (
            "\"matcher\":\"Edit|Write|NotebookEdit\"",
            "\"matcher\":\"Edit|Write\"",
        ),
        ("hook.sh edit\"", "hook.sh start\""),
        (
            "hook.sh shell\",\"timeout\":10,\"onFailure\":\"block\"",
            "hook.sh shell\",\"timeout\":10,\"onFailure\":\"continue\"",
        ),
        (
            "hook.sh edit\",\"timeout\":10",
            "hook.sh edit\",\"timeout\":600",
        ),
        (
            "hook.sh stop\",\"timeout\":120",
            "hook.sh stop\",\"timeout\":90",
        ),
        (
            "{\"type\":\"command\",\"command\":\"\\\"$CLAUDE_PROJECT_DIR\\\"/.claude/hooks/hook.sh stop",
            "{\"type\":\"prompt\",\"command\":\"\\\"$CLAUDE_PROJECT_DIR\\\"/.claude/hooks/hook.sh stop",
        ),
    ];

    for (from, to) in changed {
        let (text, _) = planted(&line, from, to).expect("the change takes");
        assert_ne!(read(&text), stated(), "{to}");
    }
}

/// A key stated twice reads as another table, which a reader of JSON alone
/// does not tell from the file.
///
/// Scenario: the committed file written on one line, then given a second
/// statement of one key at a time, the last statement holding the table's
/// own value: `timeout` in a hook, `matcher` in a group, the variable,
/// `command` in a hook, and `env` with its first statement written with an
/// escape.
///
/// Expected behavior:
/// - each of the five changes takes: the text differs from the file's, and
///   is JSON;
/// - each reads as the stated table but for the one key that it names as
///   stated twice;
/// - a reader of JSON alone reads each as the file itself.
#[test]
fn a_key_stated_twice_reads_as_another_table() {
    let (file, line) = on_one_line();
    let twice = [
        (
            "\"timeout\":10,",
            "\"timeout\":10,\"timeout\":10,",
            "timeout",
        ),
        (
            "{\"matcher\":\"Bash\",",
            "{\"matcher\":\"Read\",\"matcher\":\"Bash\",",
            "matcher",
        ),
        (
            "{\"env\":{",
            "{\"env\":{\"CLAUDE_CODE_DISABLE_SHIP\":\"0\",",
            "CLAUDE_CODE_DISABLE_SHIP",
        ),
        (
            "{\"type\":\"command\",",
            "{\"command\":\"true\",\"type\":\"command\",",
            "command",
        ),
        ("{\"env\":", "{\"\\u0065nv\":{},\"env\":", "env"),
    ];

    for (from, to, key) in twice {
        let (text, value) = planted(&line, from, to).expect("the change takes");
        let expected = Table {
            twice: vec![key.to_owned()],
            ..stated()
        };
        assert_eq!(read(&text), expected, "{to}");
        assert_eq!(value, file, "{to}");
    }
}

/// A key is told from a text, and a key of one object is no second
/// statement of another's.
///
/// Scenario: three texts of JSON. An object whose first value holds an
/// escaped quote, and which states `k` twice after it; an object that
/// states `k` once and holds, as a value's text, a quoted `k` with a colon
/// after it; and an object that states `k` once and holds three more
/// objects that each state it once, one as a value and two in a list.
///
/// Expected behavior:
/// - the first names `k` as stated twice;
/// - the second and the third name no key.
#[test]
fn a_key_stated_twice_is_told_from_a_text_and_from_another_objects_key() {
    assert_eq!(twice(r#"{"note": "a \" b", "k": 1, "k": 2}"#), ["k"]);
    assert_eq!(
        twice(r#"{"k": 1, "note": "\"k\": 2"}"#),
        Vec::<String>::new()
    );
    assert_eq!(
        twice(r#"{"k": 1, "in": {"k": 2}, "list": [{"k": 3}, {"k": 4}]}"#),
        Vec::<String>::new()
    );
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
