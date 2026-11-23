// SPDX-License-Identifier: MIT OR Apache-2.0
//! The module names of a frozen graph's files, and what a dotted name resolves to.

use std::marker::PhantomData;

use zerocopy::byteorder::little_endian::U32;

use super::view::Graph;
use crate::id::{FileId, Role};
use crate::name::is_dotted;
use crate::snapshot::{Section, place};

/// What a dotted name resolved to: the module name that it matched, how
/// many of its parts were dropped to match it, and the file of that
/// module name.
///
/// A caller that asked `billing.ledger.Entry` and is answered the module
/// name `billing`, with two parts dropped, was not answered for the name
/// that it asked: it compares the two before it takes the file for the
/// name's own.
#[derive(Clone, Copy, Debug)]
pub struct Resolved<'bytes, R: Role> {
    /// The module name matched.
    module: &'bytes str,
    /// How many parts of the name asked were dropped from its end.
    dropped: usize,
    /// The files of the module name matched.
    files: &'bytes [U32],
    /// The role whose ids are given.
    role: PhantomData<fn() -> R>,
}

impl<'bytes, R: Role> Resolved<'bytes, R> {
    /// Returns the module name that was matched: the name asked, or what
    /// is left of it once its last parts are dropped.
    #[must_use]
    pub const fn module(&self) -> &'bytes str {
        self.module
    }

    /// Returns how many parts of the name asked were dropped from its end
    /// to match: 0 where the name asked is itself a module name.
    #[must_use]
    pub const fn dropped(&self) -> usize {
        self.dropped
    }

    /// Returns the files of the module name matched, in the order of
    /// their paths.
    pub fn files(&self) -> impl ExactSizeIterator<Item = FileId<R>> + use<'bytes, R> {
        self.files.iter().map(|file| FileId::new(file.get()))
    }
}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the module name of `file`, as it was given; none where the
    /// file was given none, or the graph holds no such file.
    #[must_use]
    pub fn module(&self, file: FileId<R>) -> Option<&'bytes str> {
        let modules = self.sections.numbers(Section::FileModules);
        let module = modules.get(place(file.index()))?.get();
        // The number that stands for none is past every list of module
        // names, so it reads as none with no case of its own.
        self.sections
            .texts(Section::ModuleNameOffsets, Section::ModuleNameText)
            .text(place(module))
    }

    /// Returns what the dotted `name` resolves to: the longest module name
    /// of the graph that is the whole of `name`, or what is left of it
    /// once parts are dropped from its end, with how many were dropped;
    /// none where no module name is such a prefix, and none for a name
    /// that is empty or has an empty part, one that opens or ends with a
    /// dot among them.
    ///
    /// So `billing.ledger.Entry` resolves to `billing.ledger` with one
    /// part dropped where that is a module name, else to `billing` with
    /// two, and `billing.ledgers` never resolves to `billing.ledger`. The
    /// lookup is this crate's own: no statement of `docs/spec/graph.md`
    /// gives it.
    #[must_use]
    pub fn resolve(&self, name: &str) -> Option<Resolved<'bytes, R>> {
        if !is_dotted(name) {
            return None;
        }
        let names = self
            .sections
            .texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let files = self.sections.numbers(Section::ModuleFiles);
        let (mut prefix, mut dropped) = (name, 0);
        loop {
            if let Some(module) = names.find(prefix) {
                return Some(Resolved {
                    module: names.text(module)?,
                    dropped,
                    files: files.get(module..module.checked_add(1)?)?,
                    role: PhantomData,
                });
            }
            prefix = prefix.rsplit_once('.')?.0;
            dropped += 1;
        }
    }
}
