// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each file of a codebase read ahead: its bytes and its facts, on several threads at once.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use facts::Facts;
use ports::{Parser, Tree, TreeError, TreePath};

use super::threads::Threads;

/// Returns the facts of the file at each of `files`, whose bytes `tree`
/// gives and `parser` reads, or the tree's refusal of its bytes, by its
/// path; each file is read once, on one of `threads` threads, and never on
/// more threads than there are files.
///
/// A thread takes the next file that no thread has taken, so that a
/// thread that met a long file is passed by the others. What a file gives
/// is kept by its path, and so is the same whichever thread read it and in
/// whichever order the files were read.
pub(super) fn ahead<'t>(
    tree: &(impl Tree + Sync),
    parser: &(impl Parser + Sync),
    files: &[&'t TreePath],
    threads: Threads,
) -> BTreeMap<&'t TreePath, Result<Facts, TreeError>> {
    let one = |path: &TreePath| tree.bytes(path).map(|bytes| parser.facts(&bytes));
    let threads = threads.get().min(files.len());
    if threads <= 1 {
        return files.iter().map(|path| (*path, one(path))).collect();
    }
    let next = AtomicUsize::new(0);
    let taken = || files.get(next.fetch_add(1, Ordering::Relaxed)).copied();
    std::thread::scope(|scope| {
        let reading: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    std::iter::from_fn(taken)
                        .map(|path| (path, one(path)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        reading
            .into_iter()
            .flat_map(|thread| {
                thread
                    .join()
                    .unwrap_or_else(|stopped| std::panic::resume_unwind(stopped))
            })
            .collect()
    })
}
