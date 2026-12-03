// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each file of a codebase read ahead: its facts, from the tree's cache where an earlier run kept them, else from its bytes, on several threads at once.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use facts::{ContentId, Extractor, Facts};
use ports::{Cache, Kept, Parser, Tree, TreeError, TreePath};

use super::threads::Threads;

/// Returns the facts that `kept` holds, as the codec's bytes, where they
/// are read whole and state `extractor` and, where it is given, the
/// content id `content`: what a cache gave is taken only so.
fn taken(kept: &[u8], extractor: Extractor, content: Option<ContentId>) -> Option<Facts> {
    let facts = Facts::decode(kept).ok()?;
    let ours = facts.header.extractor == extractor
        && content.is_none_or(|content| facts.header.content == content);
    ours.then_some(facts)
}

/// Returns the facts of the file at `path` of `tree`, which `parser`
/// reads, and keeps them in `cache` for the next run: those kept for the
/// file's stamp, where the tree gives one and the cache trusts it, without
/// reading the file; else those kept for the content id of its bytes; else
/// those that the parser reads from them.
///
/// What the cache gives is taken only where it decodes whole, states the
/// parser's extractor and, where the bytes were read, their content id, so
/// that the facts are the parser's whatever the cache holds.
///
/// # Errors
///
/// The tree's refusal of the file's bytes.
fn kept_or_read(
    tree: &impl Tree,
    parser: &impl Parser,
    cache: Option<&impl Cache>,
    path: &TreePath,
) -> Result<Facts, TreeError> {
    let Some(cache) = cache else {
        return tree.bytes(path).map(|bytes| parser.facts(&bytes));
    };
    let extractor = parser.extractor();
    let stamp = tree.stamp(path);
    let stamped = stamp.as_ref().and_then(|stamp| cache.by_stamp(path, stamp));
    if let Some(facts) = stamped.and_then(|kept| taken(kept, extractor, None)) {
        cache.keep(path, stamp, facts.header.content, Kept::AsRead);
        return Ok(facts);
    }
    let bytes = tree.bytes(path)?;
    let content = ContentId::of(&bytes);
    let kept = cache.by_content(&content);
    if let Some(facts) = kept.and_then(|kept| taken(kept, extractor, Some(content))) {
        cache.keep(path, stamp, content, Kept::AsRead);
        return Ok(facts);
    }
    let facts = parser.facts(&bytes);
    if let Ok(encoded) = facts.encode() {
        cache.keep(path, stamp, content, Kept::Made(encoded));
    }
    Ok(facts)
}

/// Returns the facts of the file at each of `files`, whose bytes `tree`
/// gives and `parser` reads, or the tree's refusal of its bytes, by its
/// path, each kept in `cache` where one is given; each file is read once,
/// on one of `threads` threads, and never on more threads than there are
/// files.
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
    cache: Option<&impl Cache>,
) -> BTreeMap<&'t TreePath, Result<Facts, TreeError>> {
    spread(tree, parser, files, threads, cache, &|_, _| true)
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
    cache: Option<&impl Cache>,
    grants: &dyn Fn(usize, usize) -> bool,
) -> BTreeMap<&'t TreePath, Result<Facts, TreeError>> {
    let one = |path: &TreePath| kept_or_read(tree, parser, cache, path);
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
