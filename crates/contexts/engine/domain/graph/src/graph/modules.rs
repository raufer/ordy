// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names of a frozen graph: what each dotted name gives, and each file's module name among them.

use super::view::Graph;
use crate::id::{FileId, Role};
use crate::name::is_dotted;
use crate::snapshot::{NONE, Section, place};

/// What a dotted name gives, as the graph was told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Given<R: Role> {
    /// A file: the one that an import statement of the name names.
    File(FileId<R>),
    /// A package with no file: modules are named through it, and no edge
    /// goes to it.
    Package,
    /// Nothing.
    Nothing,
}

/// What a dotted name resolved to: the longest of the name and its
/// prefixes that gives something, how many parts were dropped from the
/// name's end to reach it, and what it gives.
///
/// A caller that asked `billing.ledger.Entry` and is answered `billing`,
/// with two parts dropped, was not answered for the name that it asked: it
/// compares the two before it takes what is given for the name's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolved<'bytes, R: Role> {
    /// The dotted name matched.
    module: &'bytes str,
    /// How many parts of the name asked were dropped from its end.
    dropped: usize,
    /// What the name matched gives: a file, or a package with no file.
    given: Given<R>,
}

impl<'bytes, R: Role> Resolved<'bytes, R> {
    /// Returns the dotted name that was matched: the name asked, or what
    /// is left of it once its last parts are dropped.
    #[must_use]
    pub const fn module(&self) -> &'bytes str {
        self.module
    }

    /// Returns how many parts of the name asked were dropped from its end
    /// to match: 0 where the name asked itself gives something.
    #[must_use]
    pub const fn dropped(&self) -> usize {
        self.dropped
    }

    /// Returns what the name matched gives: a file, or a package with no
    /// file, and never nothing.
    #[must_use]
    pub const fn given(&self) -> Given<R> {
        self.given
    }
}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the module name of `file`, as it was given: one of the
    /// dotted names that give the file; none where the file was given
    /// none, or the graph holds no such file.
    #[must_use]
    pub fn module(&self, file: FileId<R>) -> Option<&'bytes str> {
        let modules = self.sections.numbers(Section::FileModules);
        let module = modules.get(place(file.index()))?.get();
        // The number that stands for none is past every list of names, so
        // it reads as none with no case of its own.
        self.sections
            .texts(Section::ModuleNameOffsets, Section::ModuleNameText)
            .text(place(module))
    }

    /// Returns every dotted name that gives something, in order, with what
    /// it gives: a file, or a package with no file.
    pub fn given(&self) -> impl ExactSizeIterator<Item = (&'bytes str, Given<R>)> + use<'bytes, R> {
        let names = self
            .sections
            .texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let files = self.sections.numbers(Section::ModuleFiles);
        (0..names.len()).map(move |at| {
            let given = match files.get(at).map(|file| file.get()) {
                Some(NONE) | None => Given::Package,
                Some(file) => Given::File(FileId::new(file)),
            };
            (names.text(at).unwrap_or_default(), given)
        })
    }

    /// Returns what the dotted `name` gives, as the graph was told: a
    /// file, a package with no file, or nothing. Nothing is looked up part
    /// by part here: whoever built the graph said what each name gives.
    #[must_use]
    pub fn gives(&self, name: &str) -> Given<R> {
        let names = self
            .sections
            .texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let files = self.sections.numbers(Section::ModuleFiles);
        let given = names.find(name).and_then(|at| files.get(at));
        match given.map(|file| file.get()) {
            Some(NONE) => Given::Package,
            Some(file) => Given::File(FileId::new(file)),
            None => Given::Nothing,
        }
    }

    /// Returns what the dotted `name` resolves to: the longest of the name
    /// and its prefixes that gives something, with how many parts were
    /// dropped from its end; none where neither the name nor any prefix of
    /// it gives something, and none for a name that is empty or has an
    /// empty part, one that opens or ends with a dot among them.
    ///
    /// So `billing.ledger.Entry` resolves to `billing.ledger` with one
    /// part dropped where that name gives something, else to `billing`
    /// with two, and `billing.ledgers` never resolves to `billing.ledger`.
    ///
    /// The graph does not tell a module from a package, and a part asked
    /// of a module gives nothing: whoever builds the graph gives it only
    /// what the lookup of names gives. The names that give something are
    /// closed under their parents, so the longest prefix found here is
    /// the last part of the name that the lookup gives something for.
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
            if let Some(at) = names.find(prefix) {
                let given = match files.get(at)?.get() {
                    NONE => Given::Package,
                    file => Given::File(FileId::new(file)),
                };
                return Some(Resolved {
                    module: names.text(at)?,
                    dropped,
                    given,
                });
            }
            prefix = prefix.rsplit_once('.')?.0;
            dropped += 1;
        }
    }
}
