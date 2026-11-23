// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one file says, as written: `facts.rs` holds the whole, `header.rs`
//! its header, `content.rs` the content id, `definition.rs`, `import.rs`
//! and `names.rs` what the file defines, imports and lists, `within.rs` the
//! bodies and guards that a statement stands in, and `place.rs` where a
//! thing is written.

mod content;
mod definition;
mod facts;
mod header;
mod import;
mod names;
mod place;
mod within;

#[cfg(test)]
mod tests;

pub use content::ContentId;
pub use definition::{Defined, Definition};
pub use facts::Facts;
pub use header::{Cap, Extractor, Header, ParseStatus, Unparsed};
pub use import::{Import, Imported, Origin};
pub use names::{Change, Extent, Names};
pub use place::Place;
pub use within::{Body, Clause, Enclosure, Guard, Within};
