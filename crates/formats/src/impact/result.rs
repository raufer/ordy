// SPDX-License-Identifier: MIT OR Apache-2.0
//! The result of `impact`: the change, why its decision is everything, the tests that it can reach, what pulls them, and the files that no test reaches (section 3 of `docs/spec/impact.md`).

use serde_json::{Map, Value, json};

use crate::record::{base_value, shown_value};
use crate::{Base, Edge, Hop, Shown, TestedBy, UnnarrowedBy};

/// The version of the format of `impact`'s result, which every such result carries as `format_version`.
///
/// It is also the number in the name of its committed schema.
pub const IMPACT_VERSION: u32 = 0;

/// The word of a decision that owes every test.
pub(super) const EVERYTHING: &str = "everything";

/// What `impact` returns: what wrote it, the head and the base, why every test is owed, the suite, the tests that the change can reach, what pulls them, and the changed files that no test reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impact {
    /// What wrote the result: the program's name and its version, one space apart.
    pub producer: String,
    /// The head's commit.
    pub commit: String,
    /// Whether the head is the working tree's files over that commit.
    pub working: bool,
    /// The base.
    pub base: Base,
    /// Each ground on which the decision is everything, one at least.
    pub grounds: Vec<Ground>,
    /// The suite, counted.
    pub suite: Suite,
    /// The tests owed, in the order of their paths, or the one asked about.
    pub tests: Shown<Reachable>,
    /// What pulls the tests owed, the most first.
    pub causes: Shown<Pull>,
    /// The files that the change touches, tests apart, and no test reaches, in the order of their paths.
    pub untested: Shown<String>,
}

/// A ground on which a decision is everything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ground {
    /// Which ground it is.
    pub by: GroundBy,
    /// The ground, in a sentence for a person.
    pub says: String,
    /// What would remove it, in a sentence.
    pub fix: String,
}

/// Which ground keeps a decision from being narrowed, each a word of a decision's record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroundBy {
    /// No recording of a run was read.
    Unrecorded,
    /// The change touches these files, which are not read whole.
    Unparsed(Shown<String>),
}

/// A suite, counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suite {
    /// How many tests the head holds.
    pub total: u64,
    /// How many of them the change owes.
    pub owed: u64,
}

/// A test that a change can reach.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reachable {
    /// The path of the test module.
    pub path: String,
    /// Why the change owes it.
    pub by: ReachableBy,
    /// The same, in a sentence for a person.
    pub says: String,
}

/// Why a change owes a test, each a word of a decision's record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReachableBy {
    /// The change touches the test itself.
    Changed,
    /// A chain joins the test to a file that the change moves, or that may load any file.
    Reached {
        /// `Certain` where each hop of the chain is.
        certainty: Edge,
        /// The path of the file that the chain ends at.
        start: String,
        /// How many hops the chain has.
        hops: u64,
        /// The chain, where the test was asked about.
        chain: Option<Vec<Hop>>,
    },
}

/// A file that the chains of some tests end at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pull {
    /// The path of the file.
    pub start: String,
    /// How many tests it pulls.
    pub tests: u64,
}

impl Ground {
    /// Returns the ground as a JSON value.
    fn value(&self) -> Value {
        let (by, paths) = match &self.by {
            GroundBy::Unrecorded => (UnnarrowedBy::Unrecorded, None),
            GroundBy::Unparsed(paths) => (UnnarrowedBy::Unparsed, Some(paths)),
        };
        let mut fields = Map::new();
        fields.insert("by".to_owned(), json!(by.name()));
        fields.insert("says".to_owned(), json!(self.says));
        fields.insert("fix".to_owned(), json!(self.fix));
        if let Some(paths) = paths {
            let paths = shown_value(paths, "paths", |path| json!(path));
            fields.insert("paths".to_owned(), paths);
        }
        Value::Object(fields)
    }
}

impl Reachable {
    /// Returns the test as a JSON value.
    fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("path".to_owned(), json!(self.path));
        match &self.by {
            ReachableBy::Changed => {
                fields.insert("by".to_owned(), json!(TestedBy::Changed.name()));
            }
            ReachableBy::Reached {
                certainty,
                start,
                hops,
                chain,
            } => {
                fields.insert("by".to_owned(), json!(TestedBy::Reached.name()));
                fields.insert("certainty".to_owned(), json!(certainty.name()));
                fields.insert("start".to_owned(), json!(start));
                fields.insert("hops".to_owned(), json!(hops));
                if let Some(chain) = chain {
                    let chain = chain.iter().map(Hop::value).collect();
                    fields.insert("chain".to_owned(), Value::Array(chain));
                }
            }
        }
        fields.insert("says".to_owned(), json!(self.says));
        Value::Object(fields)
    }
}

impl Impact {
    /// Returns the result as a JSON value: the fields that the page lists, a field absent where it says so.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_formats::{
    ///     Base, BaseFrom, Ground, GroundBy, Impact, Pull, Reachable, ReachableBy, Shown, Suite,
    /// };
    ///
    /// let impact = Impact {
    ///     producer: "ordy 0.1.0".to_owned(),
    ///     commit: "c2".to_owned(),
    ///     working: false,
    ///     base: Base {
    ///         asked: "origin/main".to_owned(),
    ///         from: BaseFrom::Default,
    ///         commits: vec!["c1".to_owned()],
    ///         shallow: false,
    ///     },
    ///     grounds: vec![Ground {
    ///         by: GroundBy::Unrecorded,
    ///         says: "No recording was read.".to_owned(),
    ///         fix: "Run every test.".to_owned(),
    ///     }],
    ///     suite: Suite { total: 2, owed: 1 },
    ///     tests: Shown::of(vec![Reachable {
    ///         path: "test_a.py".to_owned(),
    ///         by: ReachableBy::Changed,
    ///         says: "The change touches `test_a.py`.".to_owned(),
    ///     }]),
    ///     causes: Shown::of(vec![Pull { start: "test_a.py".to_owned(), tests: 1 }]),
    ///     untested: Shown::of(Vec::new()),
    /// };
    ///
    /// assert_eq!(
    ///     impact.value()["tests"].to_string(),
    ///     r#"{"count":1,"total":1,"truncated":false,"tests":[{"path":"test_a.py","by":"changed","says":"The change touches `test_a.py`."}]}"#
    /// );
    /// ```
    #[must_use]
    pub fn value(&self) -> Value {
        let grounds: Vec<Value> = self.grounds.iter().map(Ground::value).collect();
        json!({
            "format_version": IMPACT_VERSION,
            "producer": self.producer,
            "commit": self.commit,
            "working": self.working,
            "base": base_value(&self.base),
            "decision": EVERYTHING,
            "grounds": grounds,
            "suite": { "total": self.suite.total, "owed": self.suite.owed },
            "tests": shown_value(&self.tests, "tests", Reachable::value),
            "causes": shown_value(&self.causes, "causes", |pull| {
                json!({ "start": pull.start, "tests": pull.tests })
            }),
            "untested": shown_value(&self.untested, "files", |file| json!(file)),
        })
    }
}
