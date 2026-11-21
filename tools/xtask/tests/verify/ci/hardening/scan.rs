// SPDX-License-Identifier: MIT OR Apache-2.0
//! The scripts of the job `scan`, as the tables of the workflow's steps and
//! scripts hold them: where the scanner comes from, the one form in which
//! the canary and the change reach it, twice, with each changed file whole,
//! and who may say that a match is no finding. What the scanner is given as
//! its configuration and what the canary is are in `scan_canary.rs`, and
//! the job's last step, which holds a scanner that the change brings to the
//! same canary, in `scan_brought.rs`. The scripts are held whole by
//! `../workflow.rs`; these tests say what those lines are for.

use xtask::ci::scanned::STREAM;
use xtask::ci::scanned::long::LIMIT;

use crate::ci::table::STEPS;

/// The four steps of the job that hold a script, by name.
pub(super) const TAKE: &str = "Take the scanner from the base's table";
pub(super) const CANARY: &str = "Hold the scanner to its canary";
pub(super) const SCAN: &str = "Scan the commits that the run judges";
pub(super) const LAST: &str = "Hold a scanner that the change brings to the same canary";

/// The scanner, as each of the two scripts starts it: by its whole path, in
/// the folder that holds that one program.
pub(super) const SCANNER: &str = r#""$RUNNER_TEMP/scan/bin/gitleaks""#;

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
///   for a table, the base's, by the path of the manifest in that worktree:
///   each of the lines below stands once in the script, in that order,
///   down to the row kept for the last step, and the archive held to the
///   row's SHA-256 before it is unpacked and the program installed;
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
        r#"found=$(row --manifest-path "$RUNNER_TEMP/scan/base/Cargo.toml")"#,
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

/// A base whose table holds no row for the scanner is red, and no table of
/// the change is read for a scanner.
///
/// Scenario: the lines of the step that takes the scanner between the
/// reading of the base's table and the line that keeps the row that was
/// found; and where the job's scripts name the change's checkout.
///
/// Expected behavior:
/// - the step reads a row once, by the path of the manifest in the base's
///   worktree, and names no other manifest;
/// - the lines after that reading are exactly the lines below: where the
///   base's table gave no row for the scanner, the step is red, with a
///   sentence that names the commit, says that nothing was scanned and
///   nothing of the change was run, that the base is older than the
///   scanner's row, and what to do: bring the branch that the change is to
///   merge into up to `main`;
/// - the step tells the run no warning, writes nothing to its summary, and
///   names the change's checkout nowhere; nor do the canary's step and the
///   scan's. The last step names it once, to read the change's row and
///   compare it with the base's, once the change is judged.
#[test]
fn a_base_whose_table_holds_no_row_for_the_scanner_is_red_and_no_table_of_the_change_is_read() {
    let (take, canary, scan) = (script(TAKE), script(CANARY), script(SCAN));
    let read = "found=$(row --manifest-path \"$RUNNER_TEMP/scan/base/Cargo.toml\")\n";
    let between = take
        .split_once(read)
        .and_then(|(_, after)| after.split_once("echo \"$found\" > \"$RUNNER_TEMP/scan/row\"\n"))
        .map_or("", |(between, _)| between);
    let named = |script: &str| script.matches("GITHUB_WORKSPACE").count();

    assert_eq!(take.matches("$(row").count(), 1);
    assert_eq!(take.matches("--manifest-path").count(), 1);
    assert_eq!(
        between,
        r#"if [ -z "$found" ]; then
  echo "::error title=scan::the table of archives of the base, the commit $from, holds no row for the scanner, so nothing was scanned and nothing of the change was run: the base is older than the scanner's row. Bring the branch that the change is to merge into up to main, whose table holds the row"
  exit 1
fi
"#
    );
    assert_eq!((named(take), named(canary), named(scan)), (0, 0, 0));
    assert_eq!(named(script(LAST)), 1);
    for told in ["::warning", "GITHUB_STEP_SUMMARY"] {
        assert_eq!(take.matches(told).count(), 0, "{told}");
    }
}

/// The canary and the change reach the scanner in one form, twice: with an
/// empty line after each line, and plain, each changed file whole.
///
/// Scenario: in the canary's script and in the scan's, the lines from the
/// one that writes git's stream to a file to the first scan, and the lines
/// of the two scans with the check that follows them.
///
/// Expected behavior:
/// - each stream is `git log` with exactly the words of the tool's own
///   list, in order, and then what to read, the canary's one commit and the
///   change's range, written to a file outside the checkout: a failure of
///   git ends the step before the scanner starts;
/// - both lines carry the same context, 2147483647 lines, once each, and it
///   is a word of the tool's list too: with it git prints each file that a
///   commit changes whole;
/// - each script then writes the stream with an empty line after each of
///   its lines (`sed G`, byte by byte), and is red unless that file holds
///   the stream's bytes and one more for each of its lines;
/// - each then moves to the empty folder outside the checkout, and states
///   the scanner's command once, as a function of what it is handed, its
///   report and what it says: the scanner by its whole path, the
///   configuration by its path, the empty folder as where a list of
///   findings to pass over would be, no comment honoured, nothing printed
///   of what is found, and 7 as the end that finding gives; the function is
///   the same in both scripts, word for word;
/// - each scans twice with it, the stream with the empty lines and then
///   the stream plain, each with a report and an end of its own, prints
///   what the scanner said of both, and is red unless the scanner said each
///   time that it read as many bytes as it was handed.
#[test]
fn the_canary_and_the_change_reach_the_scanner_in_one_form_twice_with_each_file_whole() {
    let asked = STREAM.join(" ");
    let (canary, scan) = (script(CANARY), script(SCAN));
    let handed = |stream: &str, handed: &str, whose: &str| {
        vec![
            format!(
                r#"LC_ALL=C sed G "$RUNNER_TEMP/scan/{stream}" > "$RUNNER_TEMP/scan/{handed}""#
            ),
            format!(r#"handed=$(( $(wc -c < "$RUNNER_TEMP/scan/{handed}") ))"#),
            format!(r#"plain=$(( $(wc -c < "$RUNNER_TEMP/scan/{stream}") ))"#),
            format!(
                r#"if [ "$handed" != "$(( plain + $(wc -l < "$RUNNER_TEMP/scan/{stream}") ))" ]; then"#
            ),
            format!(
                r#"echo "::error title=scan::{whose} was not handed whole: with an empty line after each of its lines it does not hold $handed bytes""#
            ),
            "exit 1".to_owned(),
            "fi".to_owned(),
            r#"cd "$RUNNER_TEMP/scan/none""#.to_owned(),
            "scanner() {".to_owned(),
            format!(r#"{SCANNER} stdin --config "$RUNNER_TEMP/scan/rules.toml""#),
            r#"--gitleaks-ignore-path "$RUNNER_TEMP/scan/none" --ignore-gitleaks-allow"#.to_owned(),
            "--no-banner --no-color --redact --exit-code 7".to_owned(),
            r#"--report-format json --report-path "$2" < "$1" 2> "$3""#.to_owned(),
            "}".to_owned(),
            "ended=0".to_owned(),
        ]
    };
    let scans = |handed: &str, stream: &str, report: &str, said: &str| {
        let folder = "\"$RUNNER_TEMP/scan";
        format!(
            "ended=0\nscanner {folder}/{handed}\" {folder}/{report}.json\" {folder}/{said}\" || ended=$?\nended_plain=0\nscanner {folder}/{stream}\" {folder}/{report}.plain.json\" {folder}/{said}.plain\" || ended_plain=$?\ncat {folder}/{said}\" {folder}/{said}.plain\"\nif ! grep -q \"scanned ~$handed bytes \" {folder}/{said}\" || ! grep -q \"scanned ~$plain bytes \" {folder}/{said}.plain\"; then\n"
        )
    };

    assert_eq!(asked.split(' ').filter(|word| *word == WHOLE).count(), 1);
    for script in [canary, scan] {
        assert_eq!(script.matches("git log ").count(), 1);
        assert_eq!(script.matches("--unified").count(), 1);
        assert_eq!(script.matches(WHOLE).count(), 1);
        assert_eq!(script.matches("sed ").count(), 1);
        assert_eq!(script.matches("\nscanner \"").count(), 2);
    }
    let mut expected = vec![format!(
        r#"git {asked} HEAD~1..HEAD > "$RUNNER_TEMP/scan/canary.stream""#
    )];
    expected.extend(handed(
        "canary.stream",
        "canary.handed",
        "the canary's stream",
    ));
    expected.push(
        r#"scanner "$RUNNER_TEMP/scan/canary.handed" "$RUNNER_TEMP/scan/canary.json" "$RUNNER_TEMP/scan/canary.said" || ended=$?"#
            .to_owned(),
    );
    assert_eq!(lines(canary, "git log "), expected);
    let mut expected = vec![format!(
        r#"git {asked} "$from..$CHANGE" > "$RUNNER_TEMP/scan/stream""#
    )];
    expected.extend(handed("stream", "stream.handed", "the stream"));
    expected.push(
        r#"scanner "$RUNNER_TEMP/scan/stream.handed" "$RUNNER_TEMP/scan/found.json" "$RUNNER_TEMP/scan/said" || ended=$?"#
            .to_owned(),
    );
    assert_eq!(lines(scan, "git log "), expected);
    let canary_s = "ended=0\nscanner \"$RUNNER_TEMP/scan/canary.handed\" \"$RUNNER_TEMP/scan/canary.json\" \"$RUNNER_TEMP/scan/canary.said\" || ended=$?\nended_plain=0\nscanner \"$RUNNER_TEMP/scan/canary.stream\" \"$RUNNER_TEMP/scan/canary.plain.json\" \"$RUNNER_TEMP/scan/canary.plain.said\" || ended_plain=$?\ncat \"$RUNNER_TEMP/scan/canary.said\" \"$RUNNER_TEMP/scan/canary.plain.said\"\nif ! grep -q \"scanned ~$handed bytes \" \"$RUNNER_TEMP/scan/canary.said\" || ! grep -q \"scanned ~$plain bytes \" \"$RUNNER_TEMP/scan/canary.plain.said\"; then\n";
    assert_eq!(canary.matches(canary_s).count(), 1);
    assert_eq!(
        scan.matches(&scans("stream.handed", "stream", "found", "said"))
            .count(),
        1
    );
}

/// The scanner's exits decide, and only the tool of the base may say that
/// a match is no finding, and which files hold a line that the scanner
/// cannot be relied on in.
///
/// Scenario: the lines of the scan's script after the check that the
/// scanner read every byte that it was handed, both times: what the step
/// does with the two scans' ends.
///
/// Expected behavior:
/// - they are exactly the lines below. An end of either scan that is
///   neither clean nor a match is red. The step copies the stream with
///   every byte that is no printable ASCII, tab or line break made a `?`,
///   and counts the lines of the copy that hold more than 25,000 bytes.
///   Where either scan found a match, or the copy holds such a line, it
///   moves to the worktree of the commit that the scan starts from, which
///   the first step added and whose toolchain it installed; builds that
///   commit's tool there, into a build folder of its own, and is red with
///   a sentence where the build fails; then asks that tool, with the copy
///   and the run's summary, and with the report of each scan that found a
///   match, and is red with a sentence unless it ends clean;
/// - the number that the step counts long lines by is the tool's own
///   limit;
/// - the script starts the change's own tool nowhere: no `cargo xtask`, no
///   `cargo run`, and `cargo` once, for the base's build, after the one
///   move to the base's worktree.
#[test]
fn the_scanner_s_exits_decide_and_only_the_tool_of_the_base_may_say_that_a_match_is_no_finding() {
    let scan = script(SCAN);
    let after = scan
        .split_once("a stream that is cut short is not scanned\"\n  exit 1\nfi\n")
        .map_or("", |(_, after)| after);

    assert_eq!(
        after,
        r#"for end in "$ended" "$ended_plain"; do
  if [ "$end" != 0 ] && [ "$end" != 7 ]; then
    echo "::error title=scan::a scan ended $end, which is neither clean nor a match: the scanner failed, so nothing was scanned"
    exit 1
  fi
done
LC_ALL=C tr -c '\11\12\40-\176' '?' < "$RUNNER_TEMP/scan/stream" > "$RUNNER_TEMP/scan/stream.txt"
long=$(LC_ALL=C awk 'length($0) > 25000 { count++ } END { print count + 0 }' "$RUNNER_TEMP/scan/stream.txt")
if [ "$ended" = 7 ] || [ "$ended_plain" = 7 ] || [ "$long" != 0 ]; then
  asked=(--stream "$RUNNER_TEMP/scan/stream.txt" --summary "$GITHUB_STEP_SUMMARY")
  if [ "$ended" = 7 ]; then
    asked+=(--report "$RUNNER_TEMP/scan/found.json")
  fi
  if [ "$ended_plain" = 7 ]; then
    asked+=(--plain "$RUNNER_TEMP/scan/found.plain.json")
  fi
  cd "$RUNNER_TEMP/scan/base"
  if ! cargo build --locked --quiet --package xtask --target-dir "$RUNNER_TEMP/scan/base-target"; then
    echo "::error title=scan::the tool of the base did not build on the runner, and only that tool may say that the change adds no match that the scanner found, and which files hold a line longer than 25,000 bytes: the scans ended $ended and $ended_plain, where 7 is a match, and the stream holds $long such line(s), so the run is red"
    exit 1
  fi
  if ! "$RUNNER_TEMP/scan/base-target/debug/xtask" scanned "${asked[@]}"; then
    echo "::error title=scan::the tool of the base did not end clean, so the run is red: the scans ended $ended and $ended_plain, where 7 is a match, and the stream holds $long line(s) longer than 25,000 bytes; what that tool said is above, and a base whose tool knows no command scanned says so there"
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
