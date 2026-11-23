// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one file says, from its bytes alone, and nothing of where the file stands or of any other file.
//!
//! [`Facts`] hold what one Python file says, as written: a [`Header`], with
//! the [`Extractor`] that read the file, its [`ContentId`], its
//! [`ParseStatus`] and each [`Cap`] that the extractor stopped at; each
//! [`Definition`]; each [`Import`], with what it names ([`Imported`]), the
//! [`Place`] of its statement, the bodies and the guards that the statement
//! stands in ([`Within`], each held once as an [`Enclosure`]), whether it is lazy, and where its bound name is
//! first used while its module loads; and each statement that sets,
//! extends, removes from or deletes the module's `__lazy_modules__` or its
//! `__all__` ([`Names`]).
//! They are a function of the file's bytes and of the extractor alone, so a
//! store keys them by the content id, the SHA-256 of the bytes, and by
//! nothing else.
//!
//! [`Facts::encode`] gives their bytes, the same on every platform: the
//! codec's [`VERSION`], a seal of 8 bytes of the SHA-256 of every other
//! byte ([`seal`]), then the facts, in postcard's wire format. [`Facts::decode`]
//! reads them back: it refuses a major that it does not read before it
//! reads anything else, refuses bytes that do not hold their seal, and
//! ignores what a newer minor appends. Every facts that the writer accepts
//! reads back as written: facts that do not hold together, which the
//! reader would refuse, the writer refuses by the same check
//! ([`EncodeError::Incoherent`]).
//!
//! # Examples
//!
//! ```
//! use std::num::NonZeroU32;
//!
//! use ordy_facts::{ContentId, Extractor, Facts, Header, Import, Imported, ParseStatus, Place};
//!
//! let bytes = b"import json\n";
//! let facts = Facts {
//!     header: Header {
//!         extractor: Extractor::new(1),
//!         content: ContentId::of(bytes),
//!         parse: ParseStatus::Valid,
//!         caps: Vec::new(),
//!     },
//!     enclosures: Vec::new(),
//!     definitions: Vec::new(),
//!     imports: vec![Import {
//!         imported: Imported::Module { module: "json".to_owned(), alias: None },
//!         place: Place { line: NonZeroU32::MIN, column: NonZeroU32::MIN },
//!         within: None,
//!         lazy: false,
//!         used_while_loading: None,
//!     }],
//!     lazy_modules: Vec::new(),
//!     all: Vec::new(),
//! };
//!
//! let encoded = facts.encode()?;
//!
//! assert_eq!(encoded.get(..2), Some(&[2, 0][..]));
//! assert_eq!(Facts::decode(&encoded)?, facts);
//! assert_eq!(facts.imports[0].binds(), Some("json"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod codec;
mod file;

pub use codec::{DecodeError, EncodeError, VERSION, Version, seal};
pub use file::{
    Body, Cap, Change, Clause, ContentId, Defined, Definition, Enclosure, Extent, Extractor, Facts,
    Guard, Header, Import, Imported, Names, Origin, ParseStatus, Place, Unparsed, Within,
};
