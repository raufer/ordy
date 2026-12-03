// SPDX-License-Identifier: MIT OR Apache-2.0
//! Keeps each string literal whose value reads as a dotted name, wherever
//! it is written: a docstring, an annotation, an argument, the body of a
//! function.
//!
//! A value reads so where it is two or more parts joined by dots, each a
//! name as the parser reads one: a first character that Unicode gives
//! `XID_Start`, or `_`, then characters that it gives `XID_Continue`, by
//! the same table, `unicode-ident`, that the parser reads names with. The
//! value is the literal's whole, with an implicit concatenation of
//! literals joined. A bytes literal is no string, and neither is a literal
//! part of an f-string or of a t-string: the string is computed, which a
//! later reading of computed values covers. A literal of one part is not
//! kept here.
//!
//! One string is kept for each text in each innermost enclosure, at the
//! place where it is first written there: how many times a text is written
//! is not kept. Chains are kept once so too (`chains.rs`), by [`Once`].

use std::collections::HashMap;
use std::collections::hash_map::{Entry, RandomState};
use std::hash::{BuildHasher, BuildHasherDefault, Hasher};

use facts::{Chain, Literal};
use ruff_python_ast::ExprStringLiteral;

use super::statements::Walk;

/// A thing that the facts keep once in each innermost enclosure: its text
/// and that enclosure.
pub(super) trait Kept {
    /// Returns the text and the innermost enclosure of the thing.
    fn key(&self) -> (&str, Option<u32>);
}

impl Kept for Literal {
    fn key(&self) -> (&str, Option<u32>) {
        (&self.text, self.within)
    }
}

impl Kept for Chain {
    fn key(&self) -> (&str, Option<u32>) {
        (&self.text, self.within)
    }
}

/// The things kept so far, of one kind, by a hash of their text and
/// enclosure, each to its place among those kept: one hash for each thing
/// met and no copy of its text, so that a thing written often costs little.
/// The hash is keyed at random, by the standard library's hasher, so that
/// no text can be written to make hashes meet; where two meet all the same,
/// the things kept are each compared, and the answer is still exact.
#[derive(Default)]
pub(super) struct Once {
    /// The keys of the hash.
    keys: RandomState,
    /// The place among the things kept of the first kept with each hash.
    seen: HashMap<u64, usize, BuildHasherDefault<Hashed>>,
}

impl Once {
    /// Returns whether `text` is written in `within` for the first time,
    /// `kept` being what was kept so far, and the thing to be kept next if
    /// it is.
    pub(super) fn first<T: Kept>(&mut self, text: &str, within: Option<u32>, kept: &[T]) -> bool {
        let same = |thing: &T| thing.key() == (text, within);
        match self.seen.entry(self.keys.hash_one((within, text))) {
            Entry::Vacant(place) => {
                place.insert(kept.len());
                true
            }
            Entry::Occupied(place) => {
                !(kept.get(*place.get()).is_some_and(same) || kept.iter().any(same))
            }
        }
    }
}

/// A hasher that passes on the hash that it is given, which is already
/// keyed and spread: the map's keys are such hashes.
#[derive(Default)]
pub(super) struct Hashed(u64);

impl Hasher for Hashed {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0.rotate_left(8) ^ u64::from(*byte);
        }
    }

    fn write_u64(&mut self, hash: u64) {
        self.0 = hash;
    }
}

/// Returns whether `text` is a name as the parser reads one.
fn name(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first == '_' || unicode_ident::is_xid_start(first))
        && characters.all(unicode_ident::is_xid_continue)
}

/// Returns whether `text` is two or more names joined by dots.
pub(super) fn dotted(text: &str) -> bool {
    text.contains('.') && text.split('.').all(name)
}

impl Walk<'_> {
    /// Keeps `literal` where its value reads as a dotted name and was not
    /// written before in the same innermost enclosure.
    pub(super) fn literal(&mut self, literal: &ExprStringLiteral) {
        let text = literal.value.to_str();
        if !dotted(text) {
            return;
        }
        let within = self.stands();
        if self.kept_strings
            .first(text, within, &self.found.strings)
        {
            self.found.strings.push(Literal {
                text: text.to_owned(),
                place: self.lines.place(literal.range.start().to_usize()),
                within,
            });
        }
    }
}
