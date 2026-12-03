// SPDX-License-Identifier: MIT OR Apache-2.0
//! The record: what a run leaves for a program to read, with the record of each rule that it judged and of each finding.
//!
//! [`run`] holds the record and its parts, [`values`] the sets of values
//! that a record gives a field, [`read`] how a record is read, and
//! [`schema`] its committed schema.

mod read;
mod run;
mod schema;
mod values;

#[cfg(test)]
mod tests;

pub use read::RecordError;
pub use run::{Finding, Hop, RECORD_VERSION, Record, RuleRecord, Span};
pub(crate) use schema::hop_schema;
pub use schema::{RECORD_SCHEMA, record_schema};
pub use values::{Edge, HopWord, Mode, State, Verdict};
