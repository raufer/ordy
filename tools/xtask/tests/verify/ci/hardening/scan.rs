// SPDX-License-Identifier: MIT OR Apache-2.0
//! The scripts of the job `scan`, as the tables of the workflow's steps and
//! scripts hold them: where the scanner comes from, what it is given as its
//! configuration, the one form in which the canary and the change reach it,
//! with each changed file whole, what the canary is, and who may say that a
//! match is no finding. The job's last step, which holds a scanner that the
//! change brings to the same canary, is in `scan_brought.rs`. The scripts
//! are held whole by `../workflow.rs`; these tests say what those lines are
//! for.

use toml::Spanned;
use toml::de::{DeTable, DeValue};
use xtask::ci::scanned::STREAM;
use xtask::ci::scanned::long::LIMIT;

use crate::ci::table::STEPS;

/// The four steps of the job that hold a script, by name.
pub(super) const TAKE: &str = "Take the scanner from the base's table";
pub(super) const CANARY: &str = "Hold the scanner to its canary";
pub(super) const SCAN: &str = "Scan the commits that the run judges";
pub(super) const LAST: &str = "Hold a scanner that the change brings to the same canary";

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

/// The scanner, as each of the two scripts starts it: by its whole path, in
/// the folder that holds that one program.
const SCANNER: &str = r#""$RUNNER_TEMP/scan/bin/gitleaks""#;

/// The context that both streams are asked with.
const WHOLE: &str = "--unified=2147483647";

/// The script of the step `name` of the job `scan`, as the table of the
/// workflow's steps holds it; empty where the job holds no such step.
pub(super) fn script(name: &str) -> &'static str {
    STEPS
        .iter()
        .find(|step| step.job == "scan" && step.name == name)
        .and_then(|step| step.run)
        .unwrap_or_default()
}

/// The lines of a script from the first that opens with `first` to the
/// first after it that ends the scanner's command, each without the white
/// space and the `\` that join them.
pub(super) fn lines<'s>(script: &'s str, first: &str) -> Vec<&'s str> {
    let mut taken = Vec::new();
    for line in script
        .lines()
        .map(|line| line.trim().trim_end_matches('\\').trim_end())
        .skip_while(|line| !line.starts_with(first))
    {
        taken.push(line);
        if line.ends_with("|| ended=$?") {
            break;
        }
    }
    taken
}

/// The scanner is the base's: the job installs it from the table of the
/// commit that the scan starts from, and nothing else of any table.
///
/// Scenario: the steps of the job `scan`, by name, as the table of the
/// workflow's steps holds them, and the script of the step that takes the
/// scanner.
///
/// Expected behavior:
/// - the job holds five steps: the checkout, the step that takes the
///   scanner, the canary's, the scan's, and the last, which holds a scanner
///   that the change brings. It installs no toolchain in the change's
///   checkout, and runs no loop over a table's rows;
/// - no script of the job adds a folder to the path, and the two that
///   start the scanner name the program once, by its whole path, in the
///   folder that holds that one program, where the first step puts it: no
///   line of either opens with the program's bare name;
/// - the first step checks the commit to start from, adds its worktree,
///   moves into it, installs its toolchain there, and only then asks cargo
///   for a table: each of the lines below stands once in the script, in
///   that order, down to the row kept for the last step, and the archive
///   held to the row's SHA-256 before it is unpacked and the program
///   installed;
/// - the script moves once, into the base's worktree, asks cargo in one
///   place, and reads one row of a table, the scanner's.
#[test]
fn the_scanner_is_the_base_s_and_nothing_else_of_a_table_is_installed() {
    let named: Vec<&str> = STEPS
        .iter()
        .filter(|step| step.job == "scan")
        .map(|step| step.name)
        .collect();
    let (take, canary, scan) = (script(TAKE), script(CANARY), script(SCAN));
    let last = script(LAST);
    let order = [
        r#"if ! git rev-parse --verify --quiet --end-of-options "$from^{commit}" > /dev/null; then"#,
        r#"git worktree add --quiet --detach "$RUNNER_TEMP/scan/base" "$from""#,
        r#"cd "$RUNNER_TEMP/scan/base""#,
        "rustup toolchain install",
        r#"cargo metadata --no-deps --format-version 1 --locked "$@" \"#,
        "found=$(row)",
        r#"echo "$found" > "$RUNNER_TEMP/scan/row""#,
        r#"echo "$sha256  $archive" | sha256sum --check --strict --quiet"#,
        r#"tar.gz) tar -xzf "$archive" -C "$RUNNER_TEMP/scan/unpacked" ;;"#,
        r#"install -m 0755 "$program" "$RUNNER_TEMP/scan/bin/gitleaks""#,
    ];
    let places: Vec<Option<usize>> = order.iter().map(|line| take.find(line)).collect();

    assert_eq!(
        named,
        [
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            TAKE,
            CANARY,
            SCAN,
            LAST,
        ]
    );
    for script in [take, canary, scan, last] {
        assert_eq!(script.matches("GITHUB_PATH").count(), 0);
    }
    for script in [canary, scan] {
        assert_eq!(script.matches("/gitleaks").count(), 1);
        assert_eq!(script.matches(&format!("{SCANNER} stdin ")).count(), 1);
        assert!(
            script
                .lines()
                .all(|line| !line.trim_start().starts_with("gitleaks"))
        );
        assert_eq!(script.matches("rustup").count(), 0);
    }
    for line in order {
        assert_eq!(take.matches(line).count(), 1, "{line}");
    }
    assert!(places.iter().all(Option::is_some), "{places:?}");
    assert!(places.is_sorted(), "{places:?}");
    assert_eq!(take.matches("\ncd ").count(), 1);
    assert_eq!(take.matches("cargo ").count(), 1);
    assert_eq!(take.matches(".metadata.archives").count(), 1);
    assert_eq!(
        take.matches(".metadata.archives.gitleaks // empty").count(),
        1
    );
}

/// The change's own row is read for one reason, and the run says so.
///
/// Scenario: the lines of the step that takes the scanner between the
/// reading of the base's table and the line that keeps the row that was
/// found.
///
/// Expected behavior:
/// - they are exactly the lines below: only where the base's table gave no
///   row for the scanner is the table of the change read, with the base's
///   toolchain, from the base's worktree; the run then says, as a warning
///   beside itself and in its summary, that the scanner is the one that the
///   change's own row names, and that this is so only until the change that
///   brings the scanner is on `main`; and where neither table holds a row,
///   the step is red, and says that and no warning;
/// - the change's checkout is named once in the first three scripts, in
///   that branch, and once in the last step, which reads the change's row
///   to compare it with the row that was taken.
#[test]
fn the_change_s_own_row_is_read_only_where_the_base_holds_none_and_the_run_says_so() {
    let (take, canary, scan) = (script(TAKE), script(CANARY), script(SCAN));
    let between = take
        .split_once("found=$(row)\n")
        .and_then(|(_, after)| after.split_once("echo \"$found\" > \"$RUNNER_TEMP/scan/row\"\n"))
        .map_or("", |(between, _)| between);
    let named = |script: &str| script.matches("GITHUB_WORKSPACE").count();

    assert_eq!(
        between,
        r#"if [ -z "$found" ]; then
  found=$(row --manifest-path "$GITHUB_WORKSPACE/Cargo.toml")
  if [ -z "$found" ]; then
    echo "::error title=scan::neither the table of archives of the base nor the change's holds a row for the scanner, so nothing was scanned"
    exit 1
  fi
  said="The table of archives of the base holds no row for the scanner, so the scanner is the one that the row of the change's own table names. This is so only until the change that brings the scanner is on main."
  echo "::warning title=scan::$said"
  echo "$said" >> "$GITHUB_STEP_SUMMARY"
fi
"#
    );
    assert_eq!((named(take), named(canary), named(scan)), (1, 0, 0));
    assert_eq!(named(script(LAST)), 1);
}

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

/// The canary and the change reach the scanner in one form, with each
/// changed file whole and an empty line after each line.
///
/// Scenario: in the canary's script and in the scan's, the lines from the
/// one that writes git's stream to a file to the end of the scanner's
/// command, and the check that follows it.
///
/// Expected behavior:
/// - each stream is `git log` with exactly the words of the tool's own
///   list, in order, and then what to read, the canary's one commit and the
///   change's range, written to a file outside the checkout: a failure of
///   git ends the step before the scanner starts;
/// - both lines carry the same context, 2147483647 lines, once each, and it
///   is a word of the tool's list too: with it git prints each file that a
///   commit changes whole;
/// - each script then writes what the scanner is handed, the stream with
///   an empty line after each of its lines (`sed G`, byte by byte), and is
///   red unless that file holds the stream's bytes and one more for each of
///   its lines;
/// - each then moves to the empty folder outside the checkout, and starts
///   the scanner there by its whole path, with that file on its standard
///   input and what it says kept in a file;
/// - the scanner's command is the same in both, word for word, but for the
///   names of its report, of what it is handed and of what it says: the
///   configuration by its path, the empty folder as where a list of
///   findings to pass over would be, no comment honoured, nothing printed
///   of what is found, and 7 as the end that finding gives;
/// - after it, each script prints what the scanner said, and is red unless
///   the scanner said that it read as many bytes as it was handed.
#[test]
fn the_canary_and_the_change_reach_the_scanner_in_one_form_with_each_file_whole() {
    let asked = STREAM.join(" ");
    let (canary, scan) = (script(CANARY), script(SCAN));
    let handed = |stream: &str, handed: &str, whose: &str| {
        vec![
            format!(
                r#"LC_ALL=C sed G "$RUNNER_TEMP/scan/{stream}" > "$RUNNER_TEMP/scan/{handed}""#
            ),
            format!(r#"size=$(( $(wc -c < "$RUNNER_TEMP/scan/{handed}") ))"#),
            format!(
                r#"if [ "$size" != "$(( $(wc -c < "$RUNNER_TEMP/scan/{stream}") + $(wc -l < "$RUNNER_TEMP/scan/{stream}") ))" ]; then"#
            ),
            format!(
                r#"echo "::error title=scan::{whose} was not handed whole: with an empty line after each of its lines it does not hold $size bytes""#
            ),
            "exit 1".to_owned(),
            "fi".to_owned(),
        ]
    };
    let command = |report: &str, handed: &str, said: &str| {
        vec![
            r#"cd "$RUNNER_TEMP/scan/none""#.to_owned(),
            "ended=0".to_owned(),
            format!(r#"{SCANNER} stdin --config "$RUNNER_TEMP/scan/rules.toml""#),
            r#"--gitleaks-ignore-path "$RUNNER_TEMP/scan/none" --ignore-gitleaks-allow"#.to_owned(),
            "--no-banner --no-color --redact --exit-code 7".to_owned(),
            format!(r#"--report-format json --report-path "$RUNNER_TEMP/scan/{report}""#),
            format!(r#"< "$RUNNER_TEMP/scan/{handed}" 2> "$RUNNER_TEMP/scan/{said}" || ended=$?"#),
        ]
    };
    let read = |said: &str| {
        format!(
            "cat \"$RUNNER_TEMP/scan/{said}\"\nif ! grep -q \"scanned ~$size bytes \" \"$RUNNER_TEMP/scan/{said}\"; then\n"
        )
    };

    assert_eq!(asked.split(' ').filter(|word| *word == WHOLE).count(), 1);
    for script in [canary, scan] {
        assert_eq!(script.matches("git log ").count(), 1);
        assert_eq!(script.matches("--unified").count(), 1);
        assert_eq!(script.matches(WHOLE).count(), 1);
        assert_eq!(script.matches("sed ").count(), 1);
    }
    let mut expected = vec![format!(
        r#"git {asked} HEAD~1..HEAD > "$RUNNER_TEMP/scan/canary.stream""#
    )];
    expected.extend(handed(
        "canary.stream",
        "canary.handed",
        "the canary's stream",
    ));
    expected.extend(command("canary.json", "canary.handed", "canary.said"));
    assert_eq!(lines(canary, "git log "), expected);
    let mut expected = vec![format!(
        r#"git {asked} "$from..$CHANGE" > "$RUNNER_TEMP/scan/stream""#
    )];
    expected.extend(handed("stream", "stream.handed", "the stream"));
    expected.extend(command("found.json", "stream.handed", "said"));
    assert_eq!(lines(scan, "git log "), expected);
    assert_eq!(canary.matches(&read("canary.said")).count(), 1);
    assert_eq!(scan.matches(&read("said")).count(), 1);
}

/// The canary is a token in a file that git calls binary, a key whose
/// opening line stands ten lines above the body that its commit adds, and
/// a run of token lines across byte 125,000 of its stream.
///
/// Scenario: the lines of the canary's script that make its repository, and
/// the lines that judge what the scanner found.
///
/// Expected behavior:
/// - they are exactly the lines below. A first commit holds the key's
///   opening line, ten lines, a placeholder and the closing line, in a
///   repository whose attributes call the token's file binary; the commit
///   that is scanned puts a body where the placeholder stood, adds the
///   token, and adds a file of 1,819 rows and then 200 lines that each
///   hold the token: so a stream that prints three lines around a change,
///   or prints no file that git calls binary, or reaches the scanner with
///   a line across the end of one of its pieces, misses one of the three;
/// - the key's two marks and the token are each put together from pieces,
///   so that neither stands whole in the script: the configuration's
///   pattern names the words of a mark, and is no mark;
/// - the step is red unless the scanner ended 7 and its report names three
///   rules, and no other, the scanner's own for the token and for the key
///   and the configuration's for the key's opening line, with the token 201
///   times: once for the file that git calls binary, and once for each
///   line of the run.
#[test]
fn the_canary_is_a_token_in_a_binary_file_a_key_far_below_its_opening_line_and_a_run_of_tokens() {
    let canary = script(CANARY);
    let made = canary
        .split_once("cd \"$RUNNER_TEMP/scan/canary\"\n")
        .and_then(|(_, after)| after.split_once("git log "))
        .map_or("", |(made, _)| made);
    let judged = canary
        .split_once("found=$(")
        .map_or("", |(_, judged)| judged);

    assert_eq!(
        made,
        r#"opening="$(printf '%s%s%s' '-----BEGIN ' 'PRIVATE' ' KEY-----')"
closing="$(printf '%s%s%s' '-----END ' 'PRIVATE' ' KEY-----')"
printf 'token.txt binary\n' > .gitattributes
{ echo "$opening"; seq 1 10; echo 'a placeholder'; echo "$closing"; } > key.txt
git add .gitattributes key.txt
git -c user.name=canary -c user.email=canary@example.invalid commit --quiet --message base
{ echo "$opening"; seq 1 10; printf 'a made-up body %064d\n' 0; echo "$closing"; } > key.txt
printf '%s%s\n' 'ghp_' 'x7Kq2mVn9Rt4Lw8Zb3Yc6Jd1Hf5Ga0Se2Pu9' > token.txt
seq -f 'row %04.0f of the canary, which holds nothing that a scanner finds' 1 1819 > rows.txt
for _ in $(seq 1 200); do
  printf '%s%s\n' 'ghp_' 'x7Kq2mVn9Rt4Lw8Zb3Yc6Jd1Hf5Ga0Se2Pu9'
done >> rows.txt
git add key.txt rows.txt token.txt
git -c user.name=canary -c user.email=canary@example.invalid commit --quiet --message canary
"#
    );
    assert_eq!(
        judged,
        r#"jq -r '([.[].RuleID] | unique | join(" ")) + ", the token " + ([.[] | select(.RuleID == "github-pat")] | length | tostring) + " times"' "$RUNNER_TEMP/scan/canary.json" || true)
if [ "$ended" != 7 ] || [ "$found" != "github-pat private-key private-key-opening-line, the token 201 times" ]; then
  echo "::error title=scan::the scanner ended $ended on the canary and reported '$found'; finding it is 7 with three rules, github-pat for the token, private-key for the key whose opening line stands ten lines above its body, and private-key-opening-line for that line, and the token 201 times, once in a file that git calls binary and once on each of the 200 lines that lie across byte 125,000 of the stream: a clean scan would say nothing"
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

/// The scanner's exit decides, and only the tool of the base may say that
/// a match is no finding, and which files hold a line that the scanner
/// cannot be relied on in.
///
/// Scenario: the lines of the scan's script after the check that the
/// scanner read every byte that it was handed: what the step does with the
/// scanner's end.
///
/// Expected behavior:
/// - they are exactly the lines below. An end of the scanner that is
///   neither clean nor a match is red. The step copies the stream with
///   every byte that is no printable ASCII, tab or line break made a `?`,
///   and counts the lines of the copy that hold more than 25,000 bytes.
///   Where the scanner found a match, or the copy holds such a line, it
///   moves to the worktree of the commit that the scan starts from, which
///   the first step added and whose toolchain it installed; builds that
///   commit's tool there, into a build folder of its own, and is red with
///   a sentence where the build fails; then asks that tool, with the copy
///   and the run's summary, and with the report only where the scanner
///   found a match, and is red with a sentence unless it ends clean;
/// - the number that the step counts long lines by is the tool's own
///   limit;
/// - the script starts the change's own tool nowhere: no `cargo xtask`, no
///   `cargo run`, and `cargo` once, for the base's build, after the one
///   move to the base's worktree.
#[test]
fn the_scanner_s_exit_decides_and_only_the_tool_of_the_base_may_say_that_a_match_is_no_finding() {
    let scan = script(SCAN);
    let after = scan
        .split_once("a stream that is cut short is not scanned\"\n  exit 1\nfi\n")
        .map_or("", |(_, after)| after);

    assert_eq!(
        after,
        r#"if [ "$ended" != 0 ] && [ "$ended" != 7 ]; then
  echo "::error title=scan::the scan ended $ended, which is neither clean nor a match: the scanner failed, so nothing was scanned"
  exit 1
fi
LC_ALL=C tr -c '\11\12\40-\176' '?' < "$RUNNER_TEMP/scan/stream" > "$RUNNER_TEMP/scan/stream.txt"
long=$(LC_ALL=C awk 'length($0) > 25000 { count++ } END { print count + 0 }' "$RUNNER_TEMP/scan/stream.txt")
if [ "$ended" = 7 ] || [ "$long" != 0 ]; then
  asked=(--stream "$RUNNER_TEMP/scan/stream.txt" --summary "$GITHUB_STEP_SUMMARY")
  if [ "$ended" = 7 ]; then
    asked+=(--report "$RUNNER_TEMP/scan/found.json")
  fi
  cd "$RUNNER_TEMP/scan/base"
  if ! cargo build --locked --quiet --package xtask --target-dir "$RUNNER_TEMP/scan/base-target"; then
    echo "::error title=scan::the tool of the base did not build on the runner, and only that tool may say that the change adds no match that the scanner found, and which files hold a line longer than 25,000 bytes: the scanner ended $ended, where 7 is a match, and the stream holds $long such line(s), so the run is red"
    exit 1
  fi
  if ! "$RUNNER_TEMP/scan/base-target/debug/xtask" scanned "${asked[@]}"; then
    echo "::error title=scan::the tool of the base did not end clean, so the run is red: the scanner ended $ended, where 7 is a match, and the stream holds $long line(s) longer than 25,000 bytes; what that tool said is above, and a base whose tool knows no command scanned says so there"
    exit 1
  fi
fi
"#
    );
    assert_eq!(scan.matches(&format!("length($0) > {LIMIT} ")).count(), 1);
    assert_eq!(scan.matches("cargo xtask").count(), 0);
    assert_eq!(scan.matches("cargo run").count(), 0);
    assert_eq!(scan.matches("cargo ").count(), 1);
    assert_eq!(script(CANARY).matches("cargo").count(), 0);
}
