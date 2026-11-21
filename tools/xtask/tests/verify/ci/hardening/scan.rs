// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two scripts of the job `scan`, as the table of the workflow's scripts
//! holds them: what the scanner is given as its configuration, the one form
//! in which the canary and the change reach it, and who may say that a
//! match is no finding. The scripts are held whole by `../workflow.rs`;
//! these tests say what those lines are for.

use toml::Spanned;
use toml::de::{DeTable, DeValue};
use xtask::ci::scanned::STREAM;

use crate::ci::scripts::{HOLD_THE_SCANNER_TO_ITS_CANARY, SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES};

/// The file that the canary's step writes the scanner's configuration to.
const RULES: &str = r#" > "$RUNNER_TEMP/scan/rules.toml""#;

/// The lines of a script from `first` to the first line after it that ends
/// the scanner's command, each without the white space and the `\` that
/// join them.
fn lines<'s>(script: &'s str, first: &str) -> Vec<&'s str> {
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

/// The scanner's configuration is its own rules, and allows no pattern.
///
/// Scenario: the one line of the job's two scripts that writes the
/// scanner's configuration, in the step of the canary, is read as the shell
/// reads it and parsed as TOML.
///
/// Expected behavior:
/// - one line of the two scripts writes the file, and the other script
///   writes none;
/// - the configuration holds one table, `extend`, with one key,
///   `useDefault`, which is true: the scanner's own rules, with no rule
///   switched off, no pattern allowed and no path passed over. A class of
///   lines that fires falsely would be allowed here, by a pattern of the
///   line's own form with its reason, and this test would hold that list;
///   today the list is empty.
#[test]
fn the_scanner_s_configuration_is_its_own_rules_and_allows_no_pattern() {
    let written: Vec<&str> = HOLD_THE_SCANNER_TO_ITS_CANARY
        .lines()
        .filter(|line| line.ends_with(RULES))
        .collect();
    let text = written
        .first()
        .and_then(|line| line.strip_prefix("printf '"))
        .and_then(|line| line.strip_suffix(RULES))
        .and_then(|line| line.strip_suffix('\''))
        .map_or_default(|text| text.replace("\\n", "\n"));
    let document = DeTable::parse(&text).expect("the configuration is TOML");
    let keys = |table: &DeTable<'_>| -> Vec<String> {
        table.keys().map(|key| key.get_ref().to_string()).collect()
    };
    let top = document.get_ref();

    assert_eq!(written.len(), 1);
    assert!(
        SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES
            .lines()
            .all(|line| !line.ends_with(RULES))
    );
    assert_eq!(keys(top), ["extend"]);
    let Some(DeValue::Table(extend)) = top.get("extend").map(Spanned::get_ref) else {
        panic!("`extend` is a table");
    };
    assert_eq!(keys(extend), ["useDefault"]);
    assert!(matches!(
        extend.get("useDefault").map(Spanned::get_ref),
        Some(DeValue::Boolean(true))
    ));
}

/// The canary and the change reach the scanner in one form.
///
/// Scenario: in each of the two scripts, the line that writes git's stream
/// to a file, and the lines from the move to the empty folder to the end of
/// the scanner's command.
///
/// Expected behavior:
/// - each stream is `git log` with exactly the words of the tool's own
///   list, in order, and then what to read, the canary's one commit and the
///   change's range, written to a file outside the checkout: a failure of
///   git ends the step before the scanner starts;
/// - each script then moves to the empty folder outside the checkout, and
///   starts `gitleaks stdin` there with that file on its standard input;
/// - the scanner's command is the same in both, word for word, but for the
///   two words that tell the scan where to write its report: the
///   configuration by its path, the empty folder as where a list of
///   findings to pass over would be, no comment honoured, nothing printed
///   of what is found, and 7 as the end that finding gives.
#[test]
fn the_canary_and_the_change_reach_the_scanner_in_one_form() {
    let asked = STREAM.join(" ");
    let canary = lines(HOLD_THE_SCANNER_TO_ITS_CANARY, "git log ");
    let change = lines(SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES, "git log ");
    let scanner = [
        r#"cd "$RUNNER_TEMP/scan/none""#,
        "ended=0",
        r#"gitleaks stdin --config "$RUNNER_TEMP/scan/rules.toml""#,
        r#"--gitleaks-ignore-path "$RUNNER_TEMP/scan/none" --ignore-gitleaks-allow"#,
    ];

    assert_eq!(
        canary,
        [
            format!(r#"git {asked} HEAD > "$RUNNER_TEMP/scan/canary.stream""#).as_str(),
            scanner[0],
            scanner[1],
            scanner[2],
            scanner[3],
            r#"--no-banner --no-color --redact --exit-code 7 < "$RUNNER_TEMP/scan/canary.stream" || ended=$?"#,
        ]
    );
    assert_eq!(
        change,
        [
            format!(r#"git {asked} "$from..$CHANGE" > "$RUNNER_TEMP/scan/stream""#).as_str(),
            scanner[0],
            scanner[1],
            scanner[2],
            scanner[3],
            "--no-banner --no-color --redact --exit-code 7",
            r#"--report-format json --report-path "$RUNNER_TEMP/scan/found.json" < "$RUNNER_TEMP/scan/stream" || ended=$?"#,
        ]
    );
    for script in [
        HOLD_THE_SCANNER_TO_ITS_CANARY,
        SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES,
    ] {
        assert_eq!(script.matches("git log ").count(), 1);
        assert_eq!(script.matches("gitleaks ").count(), 1);
    }
}

/// The scanner's exit decides, and only the tool of the base may say that
/// a match is no finding.
///
/// Scenario: the lines of the scan's script after the scanner's command:
/// what the step does with the scanner's end.
///
/// Expected behavior:
/// - they are exactly the lines below. Where the scanner found a match, the
///   step copies the stream with every byte that is no printable ASCII, tab
///   or line break made a `?`; adds a worktree of the commit that the scan
///   starts from; installs that commit's toolchain and builds its tool
///   there, into a build folder of its own, and is red with a sentence
///   where either fails; then asks that tool, with the copy, the report and
///   the run's summary, and is red with a sentence unless it ends clean.
///   Any other end of the scanner but a clean one is red;
/// - the script starts the change's own tool nowhere: no `cargo xtask`, no
///   `cargo run`, and `cargo` once, for the base's build.
#[test]
fn the_scanner_s_exit_decides_and_only_the_tool_of_the_base_may_say_that_a_match_is_no_finding() {
    let script = SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES;
    let after = script
        .split_once("|| ended=$?\n")
        .map_or("", |(_, after)| after);

    assert_eq!(
        after,
        r#"if [ "$ended" = 7 ]; then
  LC_ALL=C tr -c '\11\12\40-\176' '?' < "$RUNNER_TEMP/scan/stream" > "$RUNNER_TEMP/scan/stream.txt"
  git -C "$checkout" worktree add --quiet --detach "$RUNNER_TEMP/scan/base" "$from"
  cd "$RUNNER_TEMP/scan/base"
  if ! rustup toolchain install \
    || ! cargo build --locked --quiet --package xtask --target-dir "$RUNNER_TEMP/scan/base-target"; then
    echo "::error title=scan::the scanner found a match, and only the tool of the base may say that the change does not add it; that tool did not build on the runner, so the match stands"
    exit 1
  fi
  if ! "$RUNNER_TEMP/scan/base-target/debug/xtask" scanned --stream "$RUNNER_TEMP/scan/stream.txt" \
    --report "$RUNNER_TEMP/scan/found.json" --summary "$GITHUB_STEP_SUMMARY"; then
    echo "::error title=scan::the scanner found a match, and the tool of the base did not say that the change adds none of it, so the match stands: what that tool said is above, and a base whose tool knows no command scanned says so there"
    exit 1
  fi
elif [ "$ended" != 0 ]; then
  echo "::error title=scan::the scan ended $ended, which is neither clean nor a match: the scanner failed, so nothing was scanned"
  exit 1
fi
"#
    );
    assert_eq!(script.matches("cargo xtask").count(), 0);
    assert_eq!(script.matches("cargo run").count(), 0);
    assert_eq!(script.matches("cargo ").count(), 1);
    assert_eq!(HOLD_THE_SCANNER_TO_ITS_CANARY.matches("cargo").count(), 0);
}
