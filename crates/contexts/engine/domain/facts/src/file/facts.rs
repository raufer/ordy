// SPDX-License-Identifier: MIT OR Apache-2.0
//! The facts of one file, whole: its header, and what it defines, imports
//! and lists, each in the order that the file writes it.

use serde::{Deserialize, Serialize};

use super::definition::Definition;
use super::header::{Extractor, Header, ParseStatus};
use super::import::Import;
use super::names::Names;
use super::within::{Enclosure, Within};

/// Holds what one file says, as written, from its bytes and its extractor
/// alone.
///
/// Each list is in the order that the file writes its items, so that the
/// same bytes give the same facts whatever reads them, and in whatever
/// order a tree's files are read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facts {
    /// What read the file, which bytes, and how far.
    pub header: Header,
    /// Each body and each guard that a definition or an import of the file
    /// stands in, once, each after the enclosure that it stands in: a
    /// definition and an import name the innermost by its index here, so
    /// that the facts grow with the file and not with how deep it nests.
    pub enclosures: Vec<Enclosure>,
    /// Each class, function and assigned name that the file defines.
    pub definitions: Vec<Definition>,
    /// Each name that the file's import statements import.
    pub imports: Vec<Import>,
    /// Each statement at the module's top level that sets, extends, removes
    /// from or deletes its `__lazy_modules__`.
    pub lazy_modules: Vec<Names>,
    /// Each statement at the module's top level that sets, extends, removes
    /// from or deletes its `__all__`.
    pub all: Vec<Names>,
}

impl Facts {
    /// Returns the bodies and the guards that a statement stands in, from
    /// the outside in, given the innermost as a definition or an import
    /// names it: none for a statement at the top level of its module. An
    /// index that the enclosures do not hold ends the list where it stands,
    /// which facts that the codec wrote or read never hold.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_facts::{Body, ContentId, Enclosure, Extractor, Facts, Guard, Header, ParseStatus, Within};
    ///
    /// let class = Within::Body(Body::Class { name: "Plugin".to_owned() });
    /// let facts = Facts {
    ///     header: Header {
    ///         extractor: Extractor::new(1),
    ///         content: ContentId::of(b""),
    ///         parse: ParseStatus::Valid,
    ///         caps: Vec::new(),
    ///     },
    ///     enclosures: vec![
    ///         Enclosure { within: class.clone(), inside: None },
    ///         Enclosure { within: Within::Guard(Guard::If), inside: Some(0) },
    ///     ],
    ///     definitions: Vec::new(),
    ///     imports: Vec::new(),
    ///     lazy_modules: Vec::new(),
    ///     all: Vec::new(),
    /// };
    ///
    /// assert_eq!(facts.within(Some(1)), [&class, &Within::Guard(Guard::If)]);
    /// assert_eq!(facts.within(None), [&class; 0]);
    /// ```
    #[must_use]
    pub fn within(&self, innermost: Option<u32>) -> Vec<&Within> {
        let mut chain = Vec::new();
        let mut at = innermost;
        while let Some(index) = at {
            let held = usize::try_from(index)
                .ok()
                .and_then(|index| self.enclosures.get(index));
            let Some(enclosure) = held else {
                break;
            };
            chain.push(&enclosure.within);
            at = enclosure.inside.filter(|inside| *inside < index);
        }
        chain.reverse();
        chain
    }

    /// Returns whether the facts are the whole of what `extractor` reads of
    /// the file: read by that extractor, the grammar admitting every
    /// statement, and no cap hit. Facts that are not whole hold less than
    /// the file says, or what another extractor read of it.
    #[must_use]
    pub fn whole(&self, extractor: Extractor) -> bool {
        self.header.extractor == extractor
            && self.header.parse == ParseStatus::Valid
            && self.header.caps.is_empty()
    }
}
