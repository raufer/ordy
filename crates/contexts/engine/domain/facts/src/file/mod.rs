// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one file says, as written: `facts.rs` holds the whole, `header.rs`
//! its header, `content.rs` the content id, `definition.rs`, `import.rs`
//! and `names.rs` what the file defines, imports and lists, `string.rs`
//! and `chain.rs` its dotted strings and its chains, `pytest.rs` its
//! fixtures and their requests, `pragma.rs` its comments' directives,
//! `folded.rs` the values of its computed strings and of its calls that
//! import, list or run modules by their names, `within.rs` the bodies and
//! guards that a statement stands in, and `place.rs` where a thing is
//! written.

mod chain;
mod content;
mod definition;
mod facts;
mod folded;
mod header;
mod import;
mod names;
mod place;
mod pragma;
mod pytest;
mod string;
mod within;

#[cfg(test)]
mod tests;

pub use chain::Chain;
pub use content::ContentId;
pub use definition::{Defined, Definition};
pub use facts::Facts;
pub use folded::{Anchor, Call, Callee, Folded, Values};
pub use header::{Cap, Extractor, Header, ParseStatus, Unparsed};
pub use import::{Import, ImportText, Imported, Origin};
pub use names::{Change, Extent, Names};
pub use place::Place;
pub use pragma::Pragma;
pub use pytest::{Autouse, Fixture, FixtureName, FixtureValue, Request, Requested};
pub use string::Literal;
pub use within::{Body, Catches, Catching, Clause, Enclosure, Guard, Raised, Within};
