// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the comparer prints: a line for each difference and each explained extra, then the outcome; or why it gives none.

use crate::compare::{Comparison, Difference, Explained, Failed, Failure, Outcome, Side};

/// Returns `fingerprint` as the report shows it: a JSON list of texts, or `as a whole` for none.
fn shown(fingerprint: Option<&Vec<String>>) -> String {
    fingerprint.map_or_else(
        || "as a whole".to_owned(),
        |names| serde_json::Value::from(names.clone()).to_string(),
    )
}

/// Returns the line of one difference that no explanation covers.
fn difference(found: &Difference) -> String {
    match found {
        Difference::MissingRule { commit, rule } => {
            format!(
                "unexplained: {commit} {rule}: the oracle judges the rule, and the records do not."
            )
        }
        Difference::ExtraRule { commit, rule } => {
            format!(
                "unexplained: {commit} {rule}: the records judge the rule, and the oracle does not."
            )
        }
        Difference::NotJudged {
            commit,
            rule,
            oracle,
            engine,
        } => format!(
            "unexplained: {commit} {rule}: the oracle's verdict is `{}` and the records' `{}`, and a rule that a side did not judge compares nothing.",
            oracle.name(),
            engine.name()
        ),
        Difference::MissingBreach {
            commit,
            rule,
            fingerprint,
        } => format!(
            "unexplained: {commit} {rule}: the oracle finds the breach {}, and the records do not.",
            shown(Some(fingerprint))
        ),
        Difference::ExtraBreach {
            commit,
            rule,
            fingerprint,
        } => format!(
            "unexplained: {commit} {rule}: the records find the breach {}, and the oracle does not.",
            shown(Some(fingerprint))
        ),
        Difference::Verdict {
            commit,
            rule,
            oracle,
            engine,
        } => format!(
            "unexplained: {commit} {rule}: the oracle's verdict is `{}` and the records' `{}`, and no breach that the records add accounts for it.",
            oracle.name(),
            engine.name()
        ),
        Difference::Unused(given) => format!(
            "unexplained: the explanation of {} {}{} covers nothing that the records find beyond the oracle.",
            given.rule,
            shown(given.fingerprint.as_ref()),
            given
                .commit
                .as_ref()
                .map_or_else(String::new, |commit| format!(" at {commit}"))
        ),
    }
}

/// Returns the line of one extra that an explanation covers.
fn explained(extra: &Explained) -> String {
    format!(
        "explained: {} {} {}: {}",
        extra.commit,
        extra.rule,
        shown(extra.fingerprint.as_ref()),
        extra.reason
    )
}

/// Returns the lines that the comparer prints of `comparison`, on standard output: each difference, each explained extra, then the outcome with what was compared.
#[must_use]
pub fn lines(comparison: &Comparison) -> Vec<String> {
    let mut lines = Vec::new();
    match &comparison.outcome {
        Outcome::Equal => {}
        Outcome::ExplainedSuperset { explained: extras } => {
            lines.extend(extras.iter().map(explained));
        }
        Outcome::Unexplained {
            differences,
            explained: extras,
        } => {
            lines.extend(differences.iter().map(difference));
            lines.extend(extras.iter().map(explained));
        }
    }
    lines.push(format!(
        "{}: {} commits and {} rules compared; {} commits of the oracle and {} of the records stand in one side alone.",
        comparison.outcome.name(),
        comparison.commits,
        comparison.rules,
        comparison.oracle_alone,
        comparison.engine_alone
    ));
    lines
}

/// Returns the lines that the comparer prints of `failure`, on standard error.
#[must_use]
pub fn failed(failure: &Failure) -> Vec<String> {
    match failure {
        Failure::NothingCompared => {
            vec!["error: the two sides share no commit, so nothing is compared.".to_owned()]
        }
        Failure::Failed(each) => each
            .iter()
            .map(
                |Failed {
                     side,
                     commit,
                     rule,
                     said,
                 }| {
                    let side = match side {
                        Side::Oracle => "the oracle",
                        Side::Engine => "the records",
                    };
                    let on = rule
                        .as_ref()
                        .map_or_else(String::new, |rule| format!(" on {rule}"));
                    format!("error: {side} failed at {commit}{on}: {said}")
                },
            )
            .collect(),
    }
}
