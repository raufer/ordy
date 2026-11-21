// SPDX-License-Identifier: MIT OR Apache-2.0
//! The canary of the job `scan`, as the table of the workflow's steps holds
//! its script: the configuration that the step writes for the scanner, the
//! four things that the canary is, with what each of the two scans must
//! find of them, and the proof on every run that the canary covers a cut.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use super::scan::{CANARY, LAST, SCAN, TAKE, script};

/// What a script writes the scanner's configuration with.
const WRITES: &str = r#"> "$RUNNER_TEMP/scan/rules.toml""#;

/// The scanner's configuration, as the canary's step writes it, whole.
const CONFIGURATION: &str = r#"[extend]
useDefault = true

[[rules]]
id = "private-key-opening-line"
description = "The line that opens a private key in the PEM form."
regex = '''(?i)-----BEGIN[ A-Z0-9_-]{0,100}PRIVATE KEY(?: BLOCK)?-----'''
keywords = ["-----begin"]
"#;

/// The scanner's configuration is its own rules and one rule more, the
/// line that opens a private key, and it allows no pattern.
///
/// Scenario: the lines of the canary's script that write the scanner's
/// configuration, between the line that opens the file and the line that
/// closes it, are held whole and parsed as TOML.
///
/// Expected behavior:
/// - one line of the job's scripts writes the file, in the canary's script,
///   and what it writes is exactly the text of the constant above;
/// - the configuration holds two keys and no other: `extend`, a table with
///   one key, `useDefault`, which is true, so the scanner's own rules stand
///   with none switched off; and `rules`, a list of one rule;
/// - that rule states an id, a description, a pattern and its keywords, and
///   nothing else: no path, no entropy and no list of what to pass over.
///   Its pattern is the opening part of the scanner's own pattern for a
///   key, on one line: `BEGIN`, what names the kind, and `PRIVATE KEY`,
///   between the runs of hyphens;
/// - no pattern is allowed and no path is passed over. A class of lines
///   that fires falsely would be allowed here, by a pattern of the line's
///   own form with its reason, and this test would hold that list; today
///   the list is empty.
#[test]
fn the_scanner_s_configuration_is_its_own_rules_and_the_rule_of_a_key_s_opening_line() {
    let written = script(CANARY)
        .split_once(&format!("cat {WRITES} <<'RULES'\n"))
        .and_then(|(_, after)| after.split_once("RULES\n"))
        .map_or("", |(text, _)| text);
    let document = DeTable::parse(written).expect("the configuration is TOML");
    let keys = |table: &DeTable<'_>| -> Vec<String> {
        let mut keys: Vec<String> = table.keys().map(|key| key.get_ref().to_string()).collect();
        keys.sort();
        keys
    };
    let top = document.get_ref();

    assert_eq!(written, CONFIGURATION);
    for (name, times) in [(TAKE, 0), (CANARY, 1), (SCAN, 0), (LAST, 0)] {
        assert_eq!(script(name).matches(WRITES).count(), times, "{name}");
    }
    assert_eq!(keys(top), ["extend", "rules"]);
    let Some(DeValue::Table(extend)) = top.get("extend").map(Spanned::get_ref) else {
        panic!("`extend` is a table");
    };
    assert_eq!(keys(extend), ["useDefault"]);
    assert!(matches!(
        extend.get("useDefault").map(Spanned::get_ref),
        Some(DeValue::Boolean(true))
    ));
    let Some(DeValue::Array(rules)) = top.get("rules").map(Spanned::get_ref) else {
        panic!("`rules` is a list");
    };
    let [rule] = &rules[..] else {
        panic!("`rules` holds one rule");
    };
    let DeValue::Table(rule) = rule.get_ref() else {
        panic!("a rule is a table");
    };
    assert_eq!(keys(rule), ["description", "id", "keywords", "regex"]);
    assert!(matches!(
        rule.get("id").map(Spanned::get_ref),
        Some(DeValue::String(id)) if id == "private-key-opening-line"
    ));
}

/// The canary is a token in a file that git calls binary, a key whose
/// opening line stands ten lines above the body that its commit adds, a run
/// of token lines across byte 125,000 of its stream, and a long key at the
/// stream's end.
///
/// Scenario: the lines of the canary's script that make its repository, and
/// the lines that judge what the two scans found.
///
/// Expected behavior:
/// - they are exactly the lines below. A first commit holds the opening
///   line, ten lines, a placeholder and the closing line of one key, and
///   the opening line, a placeholder and the closing line of another, in a
///   repository whose attributes call the token's file binary. The commit
///   that is scanned puts a body where the first placeholder stood, adds
///   the token, adds a file of 1,819 rows and then 200 lines that each hold
///   the token, and puts a body of 90 lines where the second placeholder
///   stood. So a stream that prints three lines around a change, or prints
///   no file that git calls binary, misses one of them; the plain scan
///   misses the token of the line across the end of its first piece; and
///   the scan with the empty lines misses the long key, which reaches it in
///   pieces;
/// - the keys' two marks and the token are each put together from pieces,
///   so that neither stands whole in the script: the configuration's
///   pattern names the words of a mark, and is no mark;
/// - the step is red unless the scan with the empty lines ended 7 and its
///   report names three rules, and no other, the scanner's own for the
///   token and for a key and the configuration's for a key's opening line,
///   with the token 201 times;
/// - and it is red unless the plain scan ended 7 and its report holds the
///   scanner's own rule for a key twice: both keys, whole.
#[test]
fn the_canary_is_a_token_in_a_binary_file_two_keys_and_a_run_of_tokens_across_a_piece_s_end() {
    let canary = script(CANARY);
    let made = canary
        .split_once("cd \"$RUNNER_TEMP/scan/canary\"\n")
        .and_then(|(_, after)| after.split_once("git log "))
        .map_or("", |(made, _)| made);
    let judged = canary
        .split_once("found=$(")
        .and_then(|(_, after)| after.split_once("tokens=$("))
        .map_or("", |(judged, _)| judged);

    assert_eq!(
        made,
        r#"opening="$(printf '%s%s%s' '-----BEGIN ' 'PRIVATE' ' KEY-----')"
closing="$(printf '%s%s%s' '-----END ' 'PRIVATE' ' KEY-----')"
printf 'token.txt binary\n' > .gitattributes
{ echo "$opening"; seq 1 10; echo 'a placeholder'; echo "$closing"; } > key.txt
{ echo "$opening"; echo 'a placeholder'; echo "$closing"; } > under.txt
git add .gitattributes key.txt under.txt
git -c user.name=canary -c user.email=canary@example.invalid commit --quiet --message base
{ echo "$opening"; seq 1 10; printf 'a made-up body %064d\n' 0; echo "$closing"; } > key.txt
printf '%s%s\n' 'ghp_' 'x7Kq2mVn9Rt4Lw8Zb3Yc6Jd1Hf5Ga0Se2Pu9' > token.txt
seq -f 'row %04.0f of the canary, which holds nothing that a scanner finds' 1 1819 > rows.txt
for _ in $(seq 1 200); do
  printf '%s%s\n' 'ghp_' 'x7Kq2mVn9Rt4Lw8Zb3Yc6Jd1Hf5Ga0Se2Pu9'
done >> rows.txt
{ echo "$opening"; seq -f 'a made-up body %064.0f' 1 90; echo "$closing"; } > under.txt
git add key.txt rows.txt token.txt under.txt
git -c user.name=canary -c user.email=canary@example.invalid commit --quiet --message canary
"#
    );
    assert_eq!(
        judged,
        r#"jq -r '([.[].RuleID] | unique | join(" ")) + ", the token " + ([.[] | select(.RuleID == "github-pat")] | length | tostring) + " times"' "$RUNNER_TEMP/scan/canary.json" || true)
if [ "$ended" != 7 ] || [ "$found" != "github-pat private-key private-key-opening-line, the token 201 times" ]; then
  echo "::error title=scan::handed the canary's stream with the empty lines, the scanner ended $ended and reported '$found'; finding it is 7 with three rules, github-pat for the token, private-key for the key whose opening line stands ten lines above its body, and private-key-opening-line for a key's opening line, and the token 201 times, once in a file that git calls binary and once on each of the 200 lines that lie across byte 125,000 of the stream: a clean scan would say nothing"
  exit 1
fi
keys=$(jq -r '[.[] | select(.RuleID == "private-key")] | length' "$RUNNER_TEMP/scan/canary.plain.json" || true)
if [ "$ended_plain" != 7 ] || [ "$keys" != 2 ]; then
  echo "::error title=scan::handed the canary's stream plain, the scanner ended $ended_plain and reported its rule private-key $keys times; finding it is 7 with that rule twice, for the key whose opening line stands ten lines above its body and for the key of 92 lines at the stream's end, which the stream with the empty lines reaches the scanner in pieces too short to hold: a clean scan would say nothing"
  exit 1
fi
"#
    );
    for mark in ["BEGIN", "END"] {
        let whole = [mark, "PRIVATE", "KEY-----"].join(" ");
        assert_eq!(canary.matches(&whole).count(), 0, "{mark}");
    }
    assert_eq!(canary.matches(&["ghp", "x7Kq"].join("_")).count(), 0);
}

/// The canary proves on every run that it covers a cut: the plain scan must
/// find the token fewer times than the scan with the empty lines does.
///
/// Scenario: the lines of the canary's script, and of the script of the
/// job's last step, from the two counts of the token to the script's end.
///
/// Expected behavior:
/// - in the canary's script they are exactly the first text below: the
///   count of the token in the report of each scan; the step red unless the
///   plain scan's count is the lesser, with a sentence that says that the
///   canary's run of token lines no longer lies across the end of one of
///   the scanner's pieces, and both counts; and else one line that prints
///   both counts;
/// - in the last step's script they are exactly the second: the same, over
///   the two reports of the scanner that the change brings, and the
///   sentence says that the canary covers none of that scanner's cuts and
///   that the change moves the canary's run.
#[test]
fn the_canary_is_red_unless_the_plain_scan_finds_the_token_fewer_times_than_the_other() {
    let from = |script: &'static str| script.split_once("tokens=$(").map_or("", |(_, rest)| rest);

    assert_eq!(
        from(script(CANARY)),
        r#"jq -r '[.[] | select(.RuleID == "github-pat")] | length' "$RUNNER_TEMP/scan/canary.json" || true)
tokens_plain=$(jq -r '[.[] | select(.RuleID == "github-pat")] | length' "$RUNNER_TEMP/scan/canary.plain.json" || true)
if ! [ "$tokens_plain" -lt "$tokens" ]; then
  echo "::error title=scan::the canary's run of token lines no longer lies across the end of one of the scanner's pieces: handed the stream with the empty lines the scanner found the token $tokens times, and handed it plain $tokens_plain times, where it must find it fewer times. A canary that the plain scan finds whole does not tell a stream handed with the empty lines from one handed plain. Move the run, by the number of rows above it, until the plain scan loses a token of it"
  exit 1
fi
echo "The canary's run of token lines lies across the end of one of the scanner's pieces: handed the stream with the empty lines the scanner found the token $tokens times, and handed it plain $tokens_plain times."
"#
    );
    assert_eq!(
        from(script(LAST)),
        r#"jq -r '[.[] | select(.RuleID == "github-pat")] | length' "$RUNNER_TEMP/scan/brought/canary.json" || true)
tokens_plain=$(jq -r '[.[] | select(.RuleID == "github-pat")] | length' "$RUNNER_TEMP/scan/brought/canary.plain.json" || true)
if ! [ "$tokens_plain" -lt "$tokens" ]; then
  echo "::error title=scan::the canary's run of token lines does not lie across the end of one of the pieces of the scanner that the change brings: handed the stream with the empty lines that scanner found the token $tokens times, and handed it plain $tokens_plain times, where it must find it fewer times. The canary covers none of that scanner's cuts, so on main it would not tell a stream handed with the empty lines from one handed plain. Move the canary's run in this same change, by the number of rows above it, until that scanner's plain scan loses a token of it"
  exit 1
fi
echo "The canary's run of token lines lies across the end of one of the pieces of the scanner that the change brings: handed the stream with the empty lines it found the token $tokens times, and handed it plain $tokens_plain times."
"#
    );
}
