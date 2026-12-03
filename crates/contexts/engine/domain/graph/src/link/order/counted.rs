// SPDX-License-Identifier: MIT OR Apache-2.0
//! Seven counts of this thread, so that a test can hold the lookups to asking little of the order and to reading little: the questions put, one for each way and each choice that it is asked to take; the steps taken to answer them, one for each project that a pair of roots asks of and each time a project that waits is looked at; the files visited where ways that are alike are made one; the readings of a way's files that every order of it loads; the names that the walk of the names goes below; the prefixes read, one for each project that stands first and each group of orders; and the names asked whether one way alone gives them under one folder.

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
    /// How many times the files that every order of a way loads were
    /// read on this thread.
    static LOOKED: Cell<usize> = const { Cell::new(0) };
}

/// Counts one reading of the files that every order of a way loads.
pub(in crate::link) fn look() {
    LOOKED.with(|looked| looked.set(looked.get() + 1));
}

/// Returns how many times the files that every order of a way loads
/// were read on this thread, and starts the count again.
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

thread_local! {
    /// How many names were asked on this thread whether one way alone
    /// gives them under one folder.
    static ALONE: Cell<usize> = const { Cell::new(0) };
}

/// Counts one name asked whether one way alone gives it under one
/// folder.
pub(in crate::link) fn ask_alone() {
    ALONE.with(|alone| alone.set(alone.get() + 1));
}

/// Returns how many names were asked on this thread whether one way
/// alone gives them under one folder, and starts the count again.
pub(in crate::link) fn asked_alone() -> usize {
    ALONE.with(Cell::take)
}
