// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two scripts of the job `scan`, as the table of the workflow's scripts
//! holds them: what the scanner is given as its configuration, and the one
//! form in which the canary and the change reach it. The scripts are held
//! whole by `../workflow.rs`; these tests say what those lines are for.

use toml::Spanned;
use toml::de::{DeTable, DeValue};
use xtask::ci::scanned::STREAM;

use crate::ci::scripts::{HOLD_THE_SCANNER_TO_ITS_CANARY, SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES};

/// The file that the canary's step writes the scanner's configuration to.
const RULES: &str = r#" > "$RUNNER_TEMP/scan/rules.toml""#;

/// The lines of a script from the one that starts git's stream to the end
/// of the scanner's command, each without the white space and the `\` that
/// join them: the pipeline that the scanner reads.
fn pipeline(script: &str) -> Vec<&str> {
    script
        .lines()
        .map(|line| line.trim().trim_end_matches('\\').trim_end())
        .skip_while(|line| !line.starts_with("git -C "))
        .take_while(|line| !line.starts_with("if ") && !line.starts_with("cd "))
        .collect()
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

/// The canary and the change reach the scanner in one form, which is the
/// form that the tool asks git for again.
///
/// Scenario: the pipeline of each of the two scripts: the line that starts
/// git's stream, and the lines of the scanner's command.
///
/// Expected behavior:
/// - each stream is `git -C <a repository> log` with exactly the words of
///   the tool's own list, in order, and then what to read: the canary's one
///   commit, and the change's range;
/// - each is piped into `gitleaks stdin`, and before it each script moves
///   to the empty folder outside the checkout;
/// - the scanner's command is the same in both, word for word, but for the
///   two words that tell the scan where to write its report: the
///   configuration by its path, the empty folder as where a list of
///   findings to pass over would be, no comment honoured, nothing printed
///   of what is found, and 7 as the end that finding gives.
#[test]
fn the_canary_and_the_change_reach_the_scanner_in_one_form() {
    let canary = pipeline(HOLD_THE_SCANNER_TO_ITS_CANARY);
    let change = pipeline(SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES);
    let asked = STREAM.join(" ");

    assert_eq!(
        canary.first().copied(),
        Some(format!(r#"git -C "$RUNNER_TEMP/scan/canary" {asked} HEAD"#).as_str())
    );
    assert_eq!(
        change.first().copied(),
        Some(format!(r#"git -C "$checkout" {asked} "$from..$CHANGE""#).as_str())
    );
    for script in [
        HOLD_THE_SCANNER_TO_ITS_CANARY,
        SCAN_THE_COMMITS_THAT_THE_RUN_JUDGES,
    ] {
        assert_eq!(
            script
                .matches("cd \"$RUNNER_TEMP/scan/none\"\nended=0\ngit -C ")
                .count(),
            1
        );
    }
    let scanner = [
        r#"| gitleaks stdin --config "$RUNNER_TEMP/scan/rules.toml""#,
        r#"--gitleaks-ignore-path "$RUNNER_TEMP/scan/none" --ignore-gitleaks-allow"#,
    ];
    assert_eq!(
        canary[1..],
        [
            scanner[0],
            scanner[1],
            "--no-banner --no-color --redact --exit-code 7 || ended=$?"
        ]
    );
    assert_eq!(
        change[1..],
        [
            scanner[0],
            scanner[1],
            "--no-banner --no-color --redact --exit-code 7",
            r#"--report-format json --report-path "$RUNNER_TEMP/scan/found.json" || ended=$?"#
        ]
    );
}
