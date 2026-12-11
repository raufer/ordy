// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a check in the native reading: the base and the configuration, the head's profile in a few lines, each new breach with its chain and its cause, each rule's counts, and the exit's word (section 6 of `docs/spec/check.md`), made from the output alone.

use std::fmt::Write as _;

use formats::{Edge, Finding, Outcome, Output, PROGRAM, Record, RuleRecord, State, Verdict, plain};
use serde_json::Value;

/// How many characters of a commit's id the rendering shows.
const SHORT: usize = 12;

/// Returns `many`, then `word`, or its plural, `words`, where `many` is not one.
pub(super) fn counted(many: u64, word: &str, words: &str) -> String {
    format!("{many} {}", if many == 1 { word } else { words })
}

/// Returns the first characters of a commit's id.
pub(super) fn short(commit: &str) -> String {
    plain(&commit.chars().take(SHORT).collect::<String>())
}

/// What a line says of a head that is the working tree, before its commit.
pub(super) const OVER: &str = "the working tree over ";

/// What a line says of a base read in a history that is cut.
pub(super) const CUT: &str = ", in a cut history";

/// Returns the base of a change: the revision `asked`, the remote's default branch where `from` says so, and its merge bases `commits`.
pub(super) fn against(asked: &str, from: formats::BaseFrom, commits: &[&str]) -> String {
    let from = match from {
        formats::BaseFrom::Default => ", the remote's default branch",
        formats::BaseFrom::Option => "",
    };
    let commits: Vec<String> = commits.iter().map(|commit| short(commit)).collect();
    format!(
        "against {}{from}, at {}",
        plain(asked),
        commits.join(" and ")
    )
}

/// Writes the commands that may follow `output` to `text`.
pub(super) fn following(text: &mut String, output: &Output) {
    for (place, next) in output.next_actions().iter().enumerate() {
        let lead = if place == 0 { "try   " } else { "      " };
        text.push_str(lead);
        text.push_str(&plain(&next.command));
        text.push('\n');
    }
}

/// Returns the first line: the base, where it came from, its merge bases, whether the history is cut, and the configuration read.
fn first(record: &Record) -> String {
    let base = record.base.as_ref().map_or_else(String::new, |base| {
        let commits: Vec<&str> = base.commits.iter().map(String::as_str).collect();
        let cut = if base.shallow { CUT } else { "" };
        format!("{}{cut}", against(&base.asked, base.from, &commits))
    });
    let configuration = record.configuration.as_ref().map_or_else(
        || "no configuration".to_owned(),
        |configured| match &configured.table {
            Some(table) => format!(
                "the configuration [{}] of {}",
                plain(table),
                plain(&configured.file)
            ),
            None => format!("the configuration {}", plain(&configured.file)),
        },
    );
    let over = if record.working { OVER } else { "" };
    format!(
        "checked {over}{} {base}, with {configuration}\n",
        short(&record.commit)
    )
}

/// Writes the head's profile in a few lines to `text`.
fn profiled(text: &mut String, record: &Record) {
    let Some(lines) = &record.profile else {
        return;
    };
    let largest = lines
        .cycles
        .largest
        .as_ref()
        .map_or(0, formats::Listed::total);
    // A `String` takes every write, so neither this nor the writes below can fail.
    let _ = writeln!(
        text,
        "  {}, {}; {}, the largest of {largest}; {} writing {}",
        counted(lines.files.source, "source file", "source files"),
        counted(lines.files.test, "test file", "test files"),
        counted(lines.cycles.count, "cycle at import", "cycles at import"),
        counted(lines.missing.statements, "statement", "statements"),
        counted(lines.missing.names, "missing import", "missing imports"),
    );
    let _ = writeln!(
        text,
        "  not read whole: {} not admitted, {} capped; {} left out",
        counted(lines.not_admitted.total(), "file", "files"),
        counted(lines.capped.total(), "file", "files"),
        counted(lines.environments.total(), "environment", "environments"),
    );
}

/// Writes one new breach to `text`: its verdict, its rule and its message, each hop of its chain on a line, the hops of its cause marked, the path that the repository's ignore rules ignore and the rule that ignores it, where it names one, and its fix.
fn breach(text: &mut String, finding: &Finding) {
    let verdict = match finding.verdict {
        Verdict::PossiblyBroken => "POSSIBLY BROKEN",
        Verdict::Kept | Verdict::Broken | Verdict::NotJudged => "BROKEN",
    };
    let _ = writeln!(
        text,
        "{verdict} {}: {}",
        plain(&finding.code),
        plain(&finding.message)
    );
    let cause = finding.cause.as_deref().unwrap_or_default();
    for (place, hop) in finding.chain.iter().enumerate() {
        let line = hop.line.map_or_else(String::new, |line| format!(":{line}"));
        let edge = match hop.edge {
            Edge::Certain => "",
            Edge::Possible => ", possible",
        };
        let added = u64::try_from(place).is_ok_and(|place| cause.contains(&place));
        let added = if added { "  (added by the change)" } else { "" };
        let _ = writeln!(
            text,
            "  {}{line} imports {} ({}, {}{edge}){added}",
            plain(&hop.file),
            plain(&hop.imports),
            hop.when.name(),
            plain(&hop.mechanism),
        );
    }
    if let Some(ignored) = &finding.ignored_path {
        let _ = writeln!(
            text,
            "  ignored: {} by {}:{}",
            plain(&ignored.path),
            plain(&ignored.file),
            ignored.line,
        );
    }
    if let Some(fix) = &finding.fix {
        let _ = writeln!(text, "  fix: {}", plain(fix));
    }
}

/// Writes one rule's counts to `text`, with the missing imports that it leaves undecided.
fn counts(text: &mut String, rule: &RuleRecord) {
    let split = |split: &formats::Split| split.certain.saturating_add(split.possible);
    let _ = match (&rule.counts, &rule.refused) {
        (_, Some(why)) => writeln!(text, "  {}: not judged: {}", plain(&rule.id), plain(why)),
        (Some(counts), None) => writeln!(
            text,
            "  {}: {} new, {} owed, {} paid",
            plain(&rule.id),
            split(&counts.new),
            split(&counts.owed),
            split(&counts.paid),
        ),
        (None, None) => writeln!(text, "  {}", plain(&rule.id)),
    };
    if let Some(undecided) = &rule.undecided {
        let _ = writeln!(
            text,
            "    {} left undecided: {} installed, {} caught, {} looked up in a module, {} by a file with no module name",
            counted(undecided.total, "missing import", "missing imports"),
            undecided.installed,
            undecided.caught,
            undecided.in_a_module,
            undecided.no_module_name,
        );
    }
}

/// Returns whether a held rule of `record` has a new certain breach or was not judged, so that the check refuses the change (5.1 of `docs/spec/check.md`).
fn refuses(record: &Record) -> bool {
    record.rules.iter().any(|rule| {
        let new = rule
            .counts
            .as_ref()
            .is_some_and(|counts| counts.new.certain > 0);
        rule.mode == formats::Mode::Hold && (new || rule.verdict == Verdict::NotJudged)
    })
}

/// Returns the rendering of `output` when it is a check's record in the native reading, and `None` for any other output: the first line, the profile's lines, each new breach, each rule's counts, and the exit's word, `refused` where a held rule has a new certain breach or was not judged and `--exit-zero` was not given, and `passed` otherwise; then the commands that may follow.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { args, result } = output.outcome() else {
        return None;
    };
    if output.command().strip_prefix(PROGRAM)?.trim_start() != "check" {
        return None;
    }
    let record = Record::read(&result.to_string()).ok()?;
    let mut text = first(&record);
    profiled(&mut text, &record);
    for finding in record
        .findings
        .iter()
        .filter(|finding| finding.state == State::New)
    {
        breach(&mut text, finding);
    }
    for rule in &record.rules {
        counts(&mut text, rule);
    }
    let zero = args.get("exit_zero").and_then(Value::as_bool) == Some(true);
    let word = if refuses(&record) && !zero {
        "refused: a held rule has a new certain breach, or was not judged"
    } else {
        "passed"
    };
    let _ = writeln!(text, "{word}");
    following(&mut text, output);
    Some(text)
}
