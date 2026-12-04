// SPDX-License-Identifier: MIT OR Apache-2.0
//! The threads that the files are read on: as many asked of the system as the run reads with, never more than there are files, each with the stack that the parser states, and the files left by a thread that the system refuses read on the thread that asked.

use std::sync::Mutex;

use facts::{Extractor, Facts};
use ports::{MemoryParser, Parser, TreePath};

use super::threads::{Refusing, plain, threads};
use super::{NO_CACHE, blank};
use crate::build::Threads;
use crate::build::facts::{Read, ahead, spread};

/// How much of its stack a frame of [`spends`] holds: 16 KiB.
const FRAME: usize = 16 << 10;

/// What a reading of [`Deep`] leaves of the stack that it states: 512 KiB,
/// for the frames of the thread and of the reading around it.
const SPARED: usize = 512 << 10;

/// Returns 0, once it has held `frames` frames of [`FRAME`] bytes, one
/// above the other, on the stack of the thread it runs on.
fn spends(frames: usize) -> usize {
    let held = [0_u8; FRAME];
    let held = std::hint::black_box(&held);
    if frames == 0 {
        return usize::from(held[0]);
    }
    spends(frames - 1) + usize::from(held[FRAME - 1])
}

/// Reads as the in-memory parser that it holds, after spending all of the
/// stack that it states but [`SPARED`].
struct Deep(MemoryParser);

impl Parser for Deep {
    fn facts(&self, bytes: &[u8]) -> Facts {
        std::hint::black_box(spends((self.0.stack() - SPARED) / FRAME));
        self.0.facts(bytes)
    }

    fn extractor(&self) -> Extractor {
        self.0.extractor()
    }

    fn stack(&self) -> usize {
        self.0.stack()
    }
}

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
        let one = ahead(
            &plain(),
            &parser,
            &files,
            Threads::ONE,
            NO_CACHE,
            &mut Read::new(),
        );
        let counted = Mutex::new(0_usize);

        let read = spread(
            &tree,
            &parser,
            &files,
            threads(many),
            NO_CACHE,
            &mut Read::new(),
            &|_, _| {
                *counted.lock().unwrap() += 1;
                true
            },
        );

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
    let one = ahead(
        &plain(),
        &parser,
        &files,
        Threads::ONE,
        NO_CACHE,
        &mut Read::new(),
    );

    for (given, asked) in [(1, 2), (0, 1)] {
        let tree = Refusing::of(plain(), &[]);
        let counted = Mutex::new(0_usize);

        let read = spread(
            &tree,
            &parser,
            &files,
            threads(4),
            NO_CACHE,
            &mut Read::new(),
            &|thread, _| {
                *counted.lock().unwrap() += 1;
                thread < given
            },
        );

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

/// Each thread is asked of the system with the stack that the parser states its reading takes, and is given it.
///
/// Scenario: a tree of 8 files is read on 4 threads, by a parser that states 3 MiB of stack and by one that states 24 MiB, through a seam that records the stack that each thread is asked with and gives each; then by a parser that states 16 MiB and spends all of it but 512 KiB on each file, through the system alone.
///
/// Expected behavior:
/// - with the first parser, 4 threads are asked, each with 3 MiB;
/// - with the second, 4, each with 24 MiB;
/// - on each, the facts are those that one thread reads;
/// - the third reads every file on the threads that it was given, none on the one that asked, with the facts that one thread reads: a thread given 15 MiB or less, 12 MiB among them, would stop the test.
#[test]
fn each_thread_is_asked_with_the_stack_that_the_parser_states() {
    let names = named(8);
    let paths = paths(&names);
    let files: Vec<&TreePath> = paths.iter().collect();
    let plain = || plain(&names.iter().map(String::as_str).collect::<Vec<_>>());

    for stack in [3 << 20, 24 << 20] {
        let parser = MemoryParser::new(blank()).with_stack(stack);
        let one = ahead(
            &plain(),
            &parser,
            &files,
            Threads::ONE,
            NO_CACHE,
            &mut Read::new(),
        );
        let asked = Mutex::new(Vec::new());

        let read = spread(
            &plain(),
            &parser,
            &files,
            threads(4),
            NO_CACHE,
            &mut Read::new(),
            &|_, with| {
                asked.lock().unwrap().push(with);
                true
            },
        );

        assert_eq!(asked.into_inner().unwrap(), [stack; 4], "{stack} bytes");
        assert_eq!(read, one, "{stack} bytes");
    }
    let parser = MemoryParser::new(blank()).with_stack(16 << 20);
    let one = ahead(
        &plain(),
        &parser,
        &files,
        Threads::ONE,
        NO_CACHE,
        &mut Read::new(),
    );
    let tree = Refusing::of(plain(), &[]);

    let read = ahead(
        &tree,
        &Deep(parser),
        &files,
        threads(4),
        NO_CACHE,
        &mut Read::new(),
    );

    assert_eq!(read, one, "16 MiB");
    let (read_once, on) = tree.asked();
    assert_eq!(read_once, names, "16 MiB: each once");
    assert!(
        !on.contains(&std::thread::current().id()),
        "16 MiB: none on the thread that asked"
    );
}
