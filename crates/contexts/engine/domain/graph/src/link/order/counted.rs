// SPDX-License-Identifier: MIT OR Apache-2.0
//! Six counts of this thread, so that a test can hold the lookups to asking little of the order and to reading little: the questions put, one for each way and each choice that it is asked to take; the steps taken to answer them, one for each project that a pair of roots asks of and each time a project that waits is looked at; the files visited where ways that are alike are made one; the ways asked whether every order of them loads a file; the names that the walk of the names goes below; and the prefixes read, one for each project that stands first and each group of orders.

use std::cell::Cell;

thread_local! {
    /// How many questions were put on this thread.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

/// Counts one question.
pub(super) fn count() {
    ASKED.with(|asked| asked.set(asked.get() + 1));
}

/// Returns how many questions were put on this thread, and starts
/// the count again.
pub(in crate::link) fn taken() -> usize {
    ASKED.with(Cell::take)
}

thread_local! {
    /// How many steps were taken on this thread.
    static STEPS: Cell<usize> = const { Cell::new(0) };
}

/// Counts one step.
pub(in crate::link) fn step() {
    STEPS.with(|steps| steps.set(steps.get() + 1));
}

/// Returns how many steps were taken on this thread, and starts the
/// count again.
pub(in crate::link) fn steps() -> usize {
    STEPS.with(Cell::take)
}

thread_local! {
    /// How many files were visited on this thread where ways were
    /// made one.
    static VISITED: Cell<usize> = const { Cell::new(0) };
}

/// Counts `files` more files visited where ways are made one.
pub(in crate::link) fn visit(files: usize) {
    VISITED.with(|visited| visited.set(visited.get() + files));
}

/// Returns how many files were visited on this thread where ways
/// were made one, and starts the count again.
pub(in crate::link) fn visited() -> usize {
    VISITED.with(Cell::take)
}

thread_local! {
    /// How many ways were asked on this thread whether every order of
    /// them loads a file.
    static LOOKED: Cell<usize> = const { Cell::new(0) };
}

/// Counts one way asked whether every order of it loads a file.
pub(in crate::link) fn look() {
    LOOKED.with(|looked| looked.set(looked.get() + 1));
}

/// Returns how many ways were asked on this thread whether every
/// order of them loads a file, and starts the count again.
pub(in crate::link) fn looked() -> usize {
    LOOKED.with(Cell::take)
}

thread_local! {
    /// How many names the walk of the names went below on this
    /// thread.
    static WALKED: Cell<usize> = const { Cell::new(0) };
}

/// Counts one name that the walk of the names goes below.
pub(in crate::link) fn walk() {
    WALKED.with(|walked| walked.set(walked.get() + 1));
}

/// Returns how many names the walk of the names went below on this
/// thread, and starts the count again.
pub(in crate::link) fn walked() -> usize {
    WALKED.with(Cell::take)
}
thread_local! {
    /// How many prefixes were read on this thread.
    static READ: Cell<usize> = const { Cell::new(0) };
}

/// Counts one prefix read.
pub(in crate::link) fn read() {
    READ.with(|read| read.set(read.get() + 1));
}

/// Returns how many prefixes were read on this thread, and starts
/// the count again.
pub(in crate::link) fn prefixes() -> usize {
    READ.with(Cell::take)
}
