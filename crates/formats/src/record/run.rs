// SPDX-License-Identifier: MIT OR Apache-2.0
//! The run's record, a rule's record and a finding's, as a reader holds them, and the hop of a chain, which an answer writes too.

use serde_json::{Map, Value};

use crate::{Edge, HopWord, Mode, State, Verdict};

/// The version of the record's format, which every record carries as `format_version`.
///
/// It is also the number in the name of the record's committed schema.
/// Adding a field never raises it; a change that an older reader would
/// misread does.
pub const RECORD_VERSION: u32 = 0;

/// What a run judged and what it found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// What wrote the record: a program's name and its version.
    pub producer: String,
    /// The revision whose code the run judged.
    pub commit: String,
    /// The revision that each finding's state is against, when the run compared its head with one.
    pub base: Option<String>,
    /// Each rule that the run was asked to judge, in the order of their ids.
    pub rules: Vec<RuleRecord>,
    /// Each breach that the run found, in the order of their codes and then their fingerprints.
    pub findings: Vec<Finding>,
}

/// One rule that a run was asked to judge, and its verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleRecord {
    /// The rule's id.
    pub id: String,
    /// What the rule does with its breaches.
    pub mode: Mode,
    /// Whether the rule held, or that the run could not judge it.
    pub verdict: Verdict,
}

/// One breach that a run found, as one diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The id of the rule that the breach breaks.
    pub code: String,
    /// That rule's mode.
    pub mode: Mode,
    /// [`Verdict::Broken`] for a certain breach, [`Verdict::PossiblyBroken`] for a possible one.
    pub verdict: Verdict,
    /// Where the breach stands against the base.
    pub state: State,
    /// What was found, as one line that stands alone.
    pub message: String,
    /// Where the author acts.
    pub span: Span,
    /// The breach's chain, one hop for each of its edges.
    pub chain: Vec<Hop>,
    /// Why the rule holds, when its author wrote it.
    pub why: Option<String>,
    /// What to do, when the rule's author wrote it.
    pub fix: Option<String>,
    /// With [`Finding::code`], the breach's identity: the names that its form gives it.
    pub fingerprint: Vec<String>,
}

/// A place in a file: its path and a line of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    /// The file's path.
    pub file: String,
    /// The line, from 1.
    pub line: u64,
}

/// One edge of a chain, the one shape of a hop wherever a chain is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hop {
    /// The path of the file that the edge goes from.
    pub file: String,
    /// The line of that file, from 1, that states the edge, where the edge keeps one: always, in a record.
    pub line: Option<u64>,
    /// The path of the file that the edge goes to, or `ext:` and the dotted name of the external package that it goes into.
    pub imports: String,
    /// Whether the edge is surely there.
    pub edge: Edge,
    /// When the edge's target loads, by its hop word.
    pub when: HopWord,
    /// The label of the edge's mechanism.
    pub mechanism: String,
}

impl Hop {
    /// Returns the hop as a JSON value.
    pub(crate) fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("file".to_owned(), Value::from(self.file.as_str()));
        if let Some(line) = self.line {
            fields.insert("line".to_owned(), Value::from(line));
        }
        fields.insert("imports".to_owned(), Value::from(self.imports.as_str()));
        fields.insert("edge".to_owned(), Value::from(self.edge.name()));
        fields.insert("when".to_owned(), Value::from(self.when.name()));
        fields.insert("mechanism".to_owned(), Value::from(self.mechanism.as_str()));
        Value::Object(fields)
    }
}
