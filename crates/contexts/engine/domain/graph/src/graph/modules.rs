// SPDX-License-Identifier: MIT OR Apache-2.0
//! The module names of a frozen graph's files, and the file that a dotted name resolves to.

use super::view::Graph;
use crate::id::{FileId, Role};
use crate::snapshot::{Section, place};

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

    /// Returns the file that the dotted `name` resolves to: the file whose
    /// module name is the longest prefix of `name` that is the whole of it
    /// or ends just before one of its dots; none where no file's module
    /// name is such a prefix.
    ///
    /// So `billing.ledger.Entry` resolves to the file of `billing.ledger`
    /// where a file has that module name, else to the file of `billing`,
    /// and `billing.ledgers` never resolves to the file of
    /// `billing.ledger`.
    #[must_use]
    pub fn resolve(&self, name: &str) -> Option<FileId<R>> {
        let names = self
            .sections
            .texts(Section::ModuleNameOffsets, Section::ModuleNameText);
        let files = self.sections.numbers(Section::ModuleFiles);
        let mut prefix = name;
        loop {
            if let Some(module) = names.find(prefix) {
                return Some(FileId::new(files.get(module)?.get()));
            }
            prefix = prefix.rsplit_once('.')?.0;
        }
    }
}
