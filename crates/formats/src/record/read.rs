// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a record: it ignores a field that it does not know, and refuses a version or a value that it does not know and a record that does not hold together.

use std::collections::BTreeSet;
use std::fmt;

use serde_json::{Map, Value};

use crate::{Edge, Finding, Hop, Mode, RECORD_VERSION, Record, RuleRecord, Span, State, Verdict};

/// Why a line was not read as a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordError {
    /// The line is not JSON, as the parser's own words say.
    NotJson(String),
    /// The line is JSON and not an object.
    NotAnObject,
    /// The line nests objects and lists deeper than [`RECORD_DEPTH`] levels; its version was not read.
    TooDeep,
    /// The record's `format_version` is not the one this reader reads; it holds what the record gave, as JSON, or `nothing`.
    UnknownVersion(String),
    /// A field is missing, or does not hold what the format gives it.
    Field {
        /// The field, by its path in the record.
        field: &'static str,
        /// What the reader expected there, in plain words.
        expected: &'static str,
    },
    /// The record does not hold a statement of section 6 of the page.
    Unheld {
        /// The statement, such as `6.2`.
        statement: &'static str,
        /// The rule's id or the finding's code that does not hold it.
        name: String,
    },
}

impl fmt::Display for RecordError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotJson(said) => write!(
                formatter,
                "The line is not JSON: {said}. Give the reader one record on a line."
            ),
            Self::TooDeep => write!(
                formatter,
                "The line nests objects and lists deeper than {RECORD_DEPTH} levels, and no record does. Give the reader one record on a line."
            ),
            Self::NotAnObject => write!(
                formatter,
                "The line is JSON and not an object. Give the reader one record on a line."
            ),
            Self::UnknownVersion(found) => write!(
                formatter,
                "The record states `format_version` {found}, and this reader reads version {RECORD_VERSION}. Read the record with a reader of its own version."
            ),
            Self::Field { field, expected } => write!(
                formatter,
                "The record's `{field}` is not {expected}. Give the reader a record of version {RECORD_VERSION}."
            ),
            Self::Unheld { statement, name } => write!(
                formatter,
                "The record does not hold statement {statement} of `docs/spec/record.md`, at `{name}`. Give the reader a record that holds together."
            ),
        }
    }
}

impl std::error::Error for RecordError {}

/// Returns the refusal of the field at `field`, where the reader expected `expected`.
const fn refuse(field: &'static str, expected: &'static str) -> RecordError {
    RecordError::Field { field, expected }
}

/// Returns whether `version`, the record's `format_version`, is [`RECORD_VERSION`] in its plain spelling: digits alone, with no sign, fraction or exponent.
///
/// The parser reads such a spelling, and it alone, as a whole number that
/// is not negative; `0.0`, `-0`, `0e0` and `1e-400` are each read as a
/// fraction, and refused.
fn known(version: Option<&Value>) -> bool {
    version.and_then(Value::as_u64) == Some(u64::from(RECORD_VERSION))
}

/// How deep a record nests objects and lists at most, the record's own object counted; a reader refuses a deeper one.
pub const RECORD_DEPTH: usize = 64;

/// Returns how deep `line`, read as JSON text, nests objects and lists: the most braces and brackets that stand open at once outside a string.
fn levels(line: &str) -> usize {
    let (mut open, mut deepest) = (0_usize, 0_usize);
    let (mut in_text, mut escaped) = (false, false);
    for byte in line.bytes() {
        if in_text {
            match byte {
                _ if escaped => escaped = false,
                b'\\' => escaped = true,
                b'"' => in_text = false,
                _ => {}
            }
        } else {
            match byte {
                b'"' => in_text = true,
                b'{' | b'[' => {
                    open += 1;
                    deepest = deepest.max(open);
                }
                b'}' | b']' => open = open.saturating_sub(1),
                _ => {}
            }
        }
    }
    deepest
}

/// Returns the text at `key` of `fields`, which is never empty.
fn text(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<String, RecordError> {
    match fields.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
        Some(_) | None => Err(refuse(field, "a text that is not empty")),
    }
}

/// Returns the text at `key` of `fields` when it is there, which is never empty.
fn optional(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Option<String>, RecordError> {
    match fields.get(key) {
        None => Ok(None),
        Some(_) => text(fields, key, field).map(Some),
    }
}

/// Returns the whole number at `key` of `fields`, which is 1 or more.
fn line(fields: &Map<String, Value>, key: &str, field: &'static str) -> Result<u64, RecordError> {
    fields
        .get(key)
        .and_then(Value::as_u64)
        .filter(|number| *number >= 1)
        .ok_or(refuse(field, "a whole number from 1"))
}

/// Returns the objects of the list at `key` of `fields`.
fn objects<'a>(
    fields: &'a Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Vec<&'a Map<String, Value>>, RecordError> {
    let Some(Value::Array(items)) = fields.get(key) else {
        return Err(refuse(field, "a list"));
    };
    items
        .iter()
        .map(|item| item.as_object().ok_or(refuse(field, "a list of objects")))
        .collect()
}

/// Returns the value of a set that `named` reads from the text at `key` of `fields`.
fn member<T>(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
    (named, expected): (fn(&str) -> Option<T>, &'static str),
) -> Result<T, RecordError> {
    let given = text(fields, key, field).map_err(|_| refuse(field, expected))?;
    named(&given).ok_or(refuse(field, expected))
}

/// Returns the rule's record that `fields` hold.
fn rule(fields: &Map<String, Value>) -> Result<RuleRecord, RecordError> {
    Ok(RuleRecord {
        id: text(fields, "id", "rules.id")?,
        mode: member(
            fields,
            "mode",
            "rules.mode",
            (Mode::named, "`report` or `hold`"),
        )?,
        verdict: member(
            fields,
            "verdict",
            "rules.verdict",
            (
                Verdict::named,
                "`kept`, `possibly_broken`, `broken` or `not_judged`",
            ),
        )?,
    })
}

/// Returns the hop that `fields` hold.
fn hop(fields: &Map<String, Value>) -> Result<Hop, RecordError> {
    Ok(Hop {
        file: text(fields, "file", "findings.chain.file")?,
        line: line(fields, "line", "findings.chain.line")?,
        imports: text(fields, "imports", "findings.chain.imports")?,
        edge: member(
            fields,
            "edge",
            "findings.chain.edge",
            (Edge::named, "`certain` or `possible`"),
        )?,
    })
}

/// Returns the finding's record that `fields` hold.
fn finding(fields: &Map<String, Value>) -> Result<Finding, RecordError> {
    let Some(Value::Object(span)) = fields.get("span") else {
        return Err(refuse("findings.span", "an object"));
    };
    let Some(Value::Array(names)) = fields.get("fingerprint") else {
        return Err(refuse("findings.fingerprint", "a list of texts"));
    };
    let fingerprint = names
        .iter()
        .map(|name| {
            name.as_str()
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .ok_or(refuse("findings.fingerprint", "a list of texts"))
        })
        .collect::<Result<Vec<String>, RecordError>>()?;
    Ok(Finding {
        code: text(fields, "code", "findings.code")?,
        mode: member(
            fields,
            "mode",
            "findings.mode",
            (Mode::named, "`report` or `hold`"),
        )?,
        verdict: member(
            fields,
            "verdict",
            "findings.verdict",
            (
                |name| {
                    Verdict::named(name).filter(|verdict| {
                        matches!(verdict, Verdict::Broken | Verdict::PossiblyBroken)
                    })
                },
                "`broken` or `possibly_broken`",
            ),
        )?,
        state: member(
            fields,
            "state",
            "findings.state",
            (State::named, "`new`, `owed`, `accepted` or `design`"),
        )?,
        message: text(fields, "message", "findings.message")?,
        span: Span {
            file: text(span, "file", "findings.span.file")?,
            line: line(span, "line", "findings.span.line")?,
        },
        chain: objects(fields, "chain", "findings.chain")?
            .into_iter()
            .map(hop)
            .collect::<Result<_, _>>()?,
        why: optional(fields, "why", "findings.why")?,
        fix: optional(fields, "fix", "findings.fix")?,
        fingerprint,
    })
}

/// Returns the refusal of statement `statement` at `name`.
fn unheld(statement: &'static str, name: &str) -> RecordError {
    RecordError::Unheld {
        statement,
        name: name.to_owned(),
    }
}

/// Returns the first statement of section 6 of the page that `record` does not hold, with the name where it fails.
fn held(record: &Record) -> Result<(), RecordError> {
    let mut ids = BTreeSet::new();
    if let Some(twice) = record
        .rules
        .iter()
        .find(|rule| !ids.insert(rule.id.as_str()))
    {
        return Err(unheld("6.1", &twice.id));
    }
    for finding in &record.findings {
        let Some(rule) = record.rules.iter().find(|rule| rule.id == finding.code) else {
            return Err(unheld("6.2", &finding.code));
        };
        if rule.mode != finding.mode {
            return Err(unheld("6.2", &finding.code));
        }
    }
    for rule in &record.rules {
        let mut found = record
            .findings
            .iter()
            .filter(|finding| finding.code == rule.id);
        let holds = match rule.verdict {
            Verdict::Kept | Verdict::NotJudged => found.next().is_none(),
            Verdict::Broken => found.any(|finding| finding.verdict == Verdict::Broken),
            Verdict::PossiblyBroken => {
                found.next().is_some()
                    && record.findings.iter().all(|finding| {
                        finding.code != rule.id || finding.verdict != Verdict::Broken
                    })
            }
        };
        if !holds {
            return Err(unheld("6.3", &rule.id));
        }
    }
    let mut breaches = BTreeSet::new();
    if let Some(twice) = record
        .findings
        .iter()
        .find(|finding| !breaches.insert((&finding.code, &finding.fingerprint)))
    {
        return Err(unheld("6.4", &twice.code));
    }
    if record.base.is_none()
        && let Some(owed) = record
            .findings
            .iter()
            .find(|finding| finding.state == State::Owed)
    {
        return Err(unheld("6.5", &owed.code));
    }
    Ok(())
}

impl Record {
    /// Reads `line`, one record, with or without its line feed.
    ///
    /// The reader ignores every field that it does not know, refuses a
    /// line that nests deeper than [`RECORD_DEPTH`] first of all, a
    /// record whose `format_version` is not [`RECORD_VERSION`] in its plain
    /// spelling before it reads any other field, refuses a value outside those that the page
    /// lists for a field, and refuses a record that does not hold together
    /// as section 6 of `docs/spec/record.md` says. The version is read in its
    /// plain spelling alone, so `0` is version 0, and `0.0`, `-0` and the
    /// text `"0"` are not. The rules
    /// are returned in the order of their ids, and the findings in the order
    /// of their codes and then their fingerprints, whatever order the record
    /// gave them in.
    ///
    /// # Errors
    ///
    /// A [`RecordError`] that says what the line is and what to give instead.
    pub fn read(line: &str) -> Result<Self, RecordError> {
        if levels(line) > RECORD_DEPTH {
            return Err(RecordError::TooDeep);
        }
        let value: Value =
            serde_json::from_str(line).map_err(|said| RecordError::NotJson(said.to_string()))?;
        let Value::Object(fields) = value else {
            return Err(RecordError::NotAnObject);
        };
        let version = fields.get("format_version");
        if !known(version) {
            let found = version.map_or_else(|| "nothing".to_owned(), Value::to_string);
            return Err(RecordError::UnknownVersion(found));
        }
        let producer = text(&fields, "producer", "producer")?;
        let commit = text(&fields, "commit", "commit")?;
        let base = optional(&fields, "base", "base")?;
        let mut rules = objects(&fields, "rules", "rules")?
            .into_iter()
            .map(rule)
            .collect::<Result<Vec<_>, _>>()?;
        let mut findings = objects(&fields, "findings", "findings")?
            .into_iter()
            .map(finding)
            .collect::<Result<Vec<_>, _>>()?;
        rules.sort_by(|one, other| one.id.cmp(&other.id));
        findings.sort_by(|one, other| {
            (&one.code, &one.fingerprint).cmp(&(&other.code, &other.fingerprint))
        });
        let record = Self {
            producer,
            commit,
            base,
            rules,
            findings,
        };
        held(&record)?;
        Ok(record)
    }
}
