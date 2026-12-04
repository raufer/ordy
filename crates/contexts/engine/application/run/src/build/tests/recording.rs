// SPDX-License-Identifier: MIT OR Apache-2.0
//! A reader of projects' files that keeps what it is asked, for the tests of what the build hands a reader.

use std::cell::RefCell;

use ports::{Beside, MemoryProjects, Projects, Reading};

/// Reads each project's file as a test says, and keeps what it was asked: each project's folder, the paths of the tree's files, and what stands beside the project's file.
pub(super) struct Recording {
    /// The reader that answers.
    pub(super) answering: MemoryProjects,
    /// Each folder asked, with the paths of the tree's files given with it.
    pub(super) asked: RefCell<Vec<(String, Vec<String>)>>,
    /// Each folder asked, with what stands beside its file.
    pub(super) beside: RefCell<Vec<(String, Vec<Beside>)>>,
}

impl Recording {
    /// Returns a reader that keeps what it is asked and answers as `answering` does.
    pub(super) fn of(answering: MemoryProjects) -> Self {
        Self {
            answering,
            asked: RefCell::new(Vec::new()),
            beside: RefCell::new(Vec::new()),
        }
    }
}

impl Projects for Recording {
    fn reading(&self, folder: &str, file: &[u8], paths: &[String], beside: &[Beside]) -> Reading {
        self.asked
            .borrow_mut()
            .push((folder.to_owned(), paths.to_vec()));
        self.beside
            .borrow_mut()
            .push((folder.to_owned(), beside.to_vec()));
        self.answering.reading(folder, file, paths, beside)
    }

    fn reader(&self) -> u32 {
        self.answering.reader()
    }
}
