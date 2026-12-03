// SPDX-License-Identifier: MIT OR Apache-2.0
//! The threads that the files are read on: as many asked of the system as the run reads with, never more than there are files, and the files left by a thread that the system refuses read on the thread that asked.

use std::sync::Mutex;

use ports::{MemoryParser, TreePath};

use super::threads::{Refusing, plain, threads};
use super::{NO_CACHE, blank};
use crate::build::Threads;
use crate::build::facts::{ahead, spread};

/// Returns the paths `0.py`, `1.py` and on, `count` of them.
fn named(count: usize) -> Vec<String> {
    (0..count).map(|file| format!("{file}.py")).collect()
}

/// Returns the paths of `names`.
fn paths(names: &[String]) -> Vec<TreePath> {
    names
        .iter()
        .map(|name| TreePath::new(name.as_str()).unwrap())
        .collect()
}

/// The system is asked for as many threads as the run reads with, never for more than there are files, and the files are read as one thread reads them.
///
/// Scenario: a tree of 6 files is read on 4 threads and on 64, and one of 70 files on 64; each through a seam that counts the threads asked of the system and gives each.
///
/// Expected behavior:
/// - on 4 threads, the 6 files are read with 4 threads asked of the system;
/// - on 64, with 6, one for each file;
/// - the 70 files on 64, with 64;
/// - on each, every file is read once, and its facts are those that one thread reads.
#[test]
fn the_system_is_asked_for_the_threads_read_with_and_never_more_than_there_are_files() {
    for (count, many, asked) in [(6, 4, 4), (6, 64, 6), (70, 64, 64)] {
        let names = named(count);
        let plain = || plain(&names.iter().map(String::as_str).collect::<Vec<_>>());
        let tree = Refusing::of(plain(), &[]);
        let paths = paths(&names);
        let files: Vec<&TreePath> = paths.iter().collect();
        let parser = MemoryParser::new(blank());
        let one = ahead(&plain(), &parser, &files, Threads::ONE, NO_CACHE);
        let counted = Mutex::new(0_usize);

        let read = spread(&tree, &parser, &files, threads(many), NO_CACHE, &|_| {
            *counted.lock().unwrap() += 1;
            true
        });

        assert_eq!(
            counted.into_inner().unwrap(),
            asked,
            "{count} files, {many} threads"
        );
        assert_eq!(read, one, "{count} files, {many} threads");
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(
            tree.asked().0,
            sorted,
            "{count} files, {many} threads: each once"
        );
    }
}

/// Where the system refuses a thread, no more are asked of it, and the thread that asked for the codebase reads what the others leave.
///
/// Scenario: a tree of 8 files is read on 4 threads, through a seam that refuses every thread after the first; and again through one that refuses the first.
///
/// Expected behavior:
/// - with the first given, the system is asked for 2 threads, and the files are read on 2 threads at most;
/// - with none given, it is asked for 1, and every file is read on the thread that asked;
/// - on each, every file is read once, and its facts are those that one thread reads.
#[test]
fn where_the_system_refuses_a_thread_the_thread_that_asked_reads_what_is_left() {
    let names = named(8);
    let paths = paths(&names);
    let files: Vec<&TreePath> = paths.iter().collect();
    let parser = MemoryParser::new(blank());
    let plain = || plain(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let one = ahead(&plain(), &parser, &files, Threads::ONE, NO_CACHE);

    for (given, asked) in [(1, 2), (0, 1)] {
        let tree = Refusing::of(plain(), &[]);
        let counted = Mutex::new(0_usize);

        let read = spread(&tree, &parser, &files, threads(4), NO_CACHE, &|thread| {
            *counted.lock().unwrap() += 1;
            thread < given
        });

        assert_eq!(counted.into_inner().unwrap(), asked, "{given} given");
        assert_eq!(read, one, "{given} given");
        let (read_once, on) = tree.asked();
        assert_eq!(read_once, names, "{given} given");
        if given == 0 {
            assert_eq!(on, [std::thread::current().id()]);
        } else {
            assert!(on.len() <= 2, "{} threads", on.len());
        }
    }
}
