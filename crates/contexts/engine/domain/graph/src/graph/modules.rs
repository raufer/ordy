// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names of a frozen graph: every file that each dotted name gives, and each file's module name among them.

use std::marker::PhantomData;
use std::ops::Range;

use super::view::Graph;
use crate::id::{FileId, Role};
use crate::name::is_dotted;
use crate::snapshot::{NONE, Section, place};

/// The several files that one dotted name gives, by where they stand in
/// the graph's table of names: [`Graph::several`] gives the files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Several<R: Role> {
    /// Where the name first stands in the table.
    start: u32,
    /// Where the name after it stands.
    end: u32,
    /// The role of the graph.
    role: PhantomData<R>,
}

/// What a dotted name gives, as the graph was told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Given<R: Role> {
    /// One file: the one that an import statement of the name names.
    File(FileId<R>),
    /// Several files, each of which an import statement of the name may
    /// name: those that bear the name among them.
    Several(Several<R>),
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
    /// What the name matched gives: a file, several, or a package with no
    /// file.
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

    /// Returns what the name matched gives: a file, several, or a package
    /// with no file, and never nothing.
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

    /// Returns what the name that first stands at `start` of the table of
    /// names gives, and where the name after it stands.
    fn given_at(&self, start: usize) -> (Given<R>, usize) {
        let names = self
            .sections
            .texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let files = self.sections.numbers(Section::ModuleFiles);
        let name = names.bytes(start);
        let mut end = start + 1;
        while name.is_some() && names.bytes(end) == name {
            end += 1;
        }
        let given = match files.get(start).map(|file| file.get()) {
            Some(NONE) | None => Given::Package,
            Some(file) if end == start + 1 => Given::File(FileId::new(file)),
            Some(_) => Given::Several(Several {
                start: u32::try_from(start).unwrap_or(u32::MAX),
                end: u32::try_from(end).unwrap_or(u32::MAX),
                role: PhantomData,
            }),
        };
        (given, end)
    }

    /// Returns the files of `several`, the several files that one dotted
    /// name gives, in the order of their paths; none where the graph
    /// holds no such place.
    pub fn several(
        &self,
        several: Several<R>,
    ) -> impl ExactSizeIterator<Item = FileId<R>> + use<'bytes, R> {
        let range: Range<usize> = place(several.start)..place(several.end);
        let files = self.sections.numbers(Section::ModuleFiles);
        let files = files.get(range).unwrap_or_default();
        files.iter().map(|file| FileId::new(file.get()))
    }

    /// Returns every file that `given` holds, in the order of their
    /// paths: one, several, or none for a package with no file and for
    /// nothing.
    #[must_use]
    pub fn files_of(&self, given: Given<R>) -> Vec<FileId<R>> {
        match given {
            Given::File(file) => vec![file],
            Given::Several(several) => self.several(several).collect(),
            Given::Package | Given::Nothing => Vec::new(),
        }
    }

    /// Returns every dotted name that gives something, in order, each
    /// once, with what it gives: a file, several, or a package with no
    /// file.
    pub fn given(&self) -> impl Iterator<Item = (&'bytes str, Given<R>)> + use<'bytes, R> {
        let graph = *self;
        let names = self
            .sections
            .texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let mut at = 0;
        std::iter::from_fn(move || {
            let name = names.text(at)?;
            let (given, end) = graph.given_at(at);
            at = end;
            Some((name, given))
        })
    }

    /// Returns what the dotted `name` gives, as the graph was told: a
    /// file, several files, a package with no file, or nothing. Nothing
    /// is looked up part by part here: whoever built the graph said what
    /// each name gives.
    #[must_use]
    pub fn gives(&self, name: &str) -> Given<R> {
        let names = self
            .sections
            .texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        names
            .find(name)
            .map_or(Given::Nothing, |at| self.given_at(at).0)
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
        let (mut prefix, mut dropped) = (name, 0);
        loop {
            if let Some(at) = names.find(prefix) {
                return Some(Resolved {
                    module: names.text(at)?,
                    dropped,
                    given: self.given_at(at).0,
                });
            }
            prefix = prefix.rsplit_once('.')?.0;
            dropped += 1;
        }
    }
}
