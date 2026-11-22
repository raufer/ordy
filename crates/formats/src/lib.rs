// SPDX-License-Identifier: MIT OR Apache-2.0
//! The published language: the one output of a command, its refusals, the registry of codes and reasons, the tree's description and a run's record, with their schemas.
//!
//! Every command prints one [`Output`], as one line of JSON that carries its
//! [`FORMAT_VERSION`]. A command that is not answered with what was asked
//! carries a [`Refusal`]: a [`Code`], which sets the [`ExitClass`], a
//! [`Reason`] from the one registry, a message, the details and a fix.
//! `describe` returns a [`Description`]: the [`Tree`], or one [`Leaf`] of it.
//! Each published shape has a JSON Schema committed beside the crate,
//! [`OUTPUT_SCHEMA`] and [`DESCRIPTION_SCHEMA`], and the registry is data,
//! [`REGISTRY`], with its own schema, [`REGISTRY_SCHEMA`]. A run's
//! [`Record`] says which rules it judged, each with its [`Verdict`], and
//! each [`Finding`]; it carries its own [`RECORD_VERSION`], and its schema
//! is [`RECORD_SCHEMA`]. `docs/spec/record.md` states the record.
//! `docs/spec/output.md` states what a reader may rely on, and [`breaks`]
//! names each change to a schema that an older reader could not read.
//!
//! # Examples
//!
//! ```
//! use importa_formats::{Code, Outcome, Output, Reason};
//!
//! let line = r#"{"format_version":1,"ok":false,"command":"importa nope","error":{"code":"usage","reason":"unknown_command","message":"No command of the tree has this path.","details":{"command":"nope"}},"fix":"Call a command of the tree: the next actions describe the nearest leaf and list every leaf.","next_actions":[]}"#;
//! let output = Output::read(line)?;
//! let Outcome::Refusal { refusal, .. } = output.outcome() else {
//!     return Err("the line is a refusal".into());
//! };
//! assert_eq!(refusal.code(), Code::Usage);
//! assert_eq!(refusal.known(), Some(Reason::UnknownCommand));
//! assert_eq!(output.exit_class().number(), 2);
//! assert_eq!(output.line(), line);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod depth;
mod output;
mod record;
mod version;

pub use depth::DEPTH;
pub use output::{
    Code, DESCRIPTION_SCHEMA, Description, Effect, ExitClass, FORMAT_VERSION, Generated, Leaf,
    NextAction, OUTPUT_SCHEMA, Outcome, Output, Owed, PROGRAM, REGISTRY, REGISTRY_SCHEMA,
    ReadError, Reason, Refusal, Tree, TreeEntry, TreeOption, breaks, description_schema, generated,
    output_schema, owed, plain, published, registry, registry_schema,
};
pub use record::{
    Edge, Finding, Hop, Mode, RECORD_SCHEMA, RECORD_VERSION, Record, RecordError, RuleRecord, Span,
    State, Verdict, record_schema,
};
