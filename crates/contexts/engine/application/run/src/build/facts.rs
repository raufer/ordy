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
/// whichever order the files were read. Each thread is asked with the
/// stack that `parser` states its reading takes, so that, where the system
/// refuses the parser a thread of its own and it reads on the one that
/// called it, the reading holds at the parser's bound of depth. Where the
/// system refuses a thread, no more are asked of it, and the thread that
/// called reads what the others leave.
pub(super) fn ahead<'t>(
    tree: &(impl Tree + Sync),
    parser: &(impl Parser + Sync),
    files: &[&'t TreePath],
    threads: Threads,
) -> BTreeMap<&'t TreePath, Result<Facts, TreeError>> {
    spread(tree, parser, files, threads, &|_, _| true)
}

/// Returns what [`ahead`] returns, where `grants` says, of each thread in
/// the order that they are asked for, from 0, and the bytes of the stack
/// that it is asked with, whether the system gives it, before the system
/// is asked: where it says no, the system is taken to refuse that thread.
pub(super) fn spread<'t>(
    tree: &(impl Tree + Sync),
    parser: &(impl Parser + Sync),
    files: &[&'t TreePath],
    threads: Threads,
    grants: &dyn Fn(usize, usize) -> bool,
) -> BTreeMap<&'t TreePath, Result<Facts, TreeError>> {
    let one = |path: &TreePath| tree.bytes(path).map(|bytes| parser.facts(&bytes));
    let threads = threads.get().min(files.len());
    if threads <= 1 {
        return files.iter().map(|path| (*path, one(path))).collect();
    }
    let stack = parser.stack();
    let next = AtomicUsize::new(0);
    let taken = || files.get(next.fetch_add(1, Ordering::Relaxed)).copied();
    let reading = || {
        std::iter::from_fn(taken)
            .map(|path| (path, one(path)))
            .collect::<Vec<_>>()
    };
    std::thread::scope(|scope| {
        let mut spawned = Vec::with_capacity(threads);
        for asked in 0..threads {
            let opened = grants(asked, stack)
                .then(|| {
                    std::thread::Builder::new()
                        .stack_size(stack)
                        .spawn_scoped(scope, reading)
                        .ok()
                })
                .flatten();
            match opened {
                Some(opened) => spawned.push(opened),
                None => break,
            }
        }
        let left = if spawned.len() < threads {
            reading()
        } else {
            Vec::new()
        };
        spawned
            .into_iter()
            .flat_map(|reader| {
                reader
                    .join()
                    .unwrap_or_else(|stopped| std::panic::resume_unwind(stopped))
            })
            .chain(left)
            .collect()
    })
}
