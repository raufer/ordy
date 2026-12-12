// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a recording given by its file does to the answer: narrowed where it is whole and fresh and explains every path that the change touches; each reason that it is not read a ground of its own; and the grounds of a default input and of the run as a whole (sections 6 and 7 of `docs/spec/impact.md`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use impact::{Actor, Ran, Recorded, Recording};
use parse_ruff::Ruff;
use ports::{
    MemoryCaches, MemoryFolders, MemoryProjects, MemoryRevisions, Place, Recordings,
    RecordingsError, Revision, Stamp,
};

use super::{SHOP, owed, these, with};
use crate::build::Threads;
use crate::check::tests::{FOLDER, commit, engine, tree};
use crate::engine::{Asked, Building, Engine, Outside};
use crate::impact::answer::RecordingRead;
use crate::impact::{Asking, Ground, Impacted, Unrecorded};

/// How many seconds an hour holds.
const HOUR: i64 = 3600;

/// Gives one file that reads as it holds, whatever its path.
struct Given(Result<Recording, RecordingsError>);

impl Recordings for Given {
    fn stamp(&self, _: &Path) -> Option<Stamp> {
        Some(stamp(1))
    }

    fn read(&self, _: &Path) -> Result<Recording, RecordingsError> {
        self.0.clone()
    }

    fn reader(&self) -> u32 {
        1
    }
}

/// Gives one file of the size that it holds, written at the epoch, and counts how many times it is read.
#[derive(Clone)]
struct Counted(Recording, Arc<AtomicUsize>, u64);

impl Recordings for Counted {
    fn stamp(&self, _: &Path) -> Option<Stamp> {
        Some(stamp(self.2))
    }

    fn read(&self, _: &Path) -> Result<Recording, RecordingsError> {
        self.1.fetch_add(1, Ordering::SeqCst);
        Ok(self.0.clone())
    }

    fn reader(&self) -> u32 {
        1
    }
}

/// Returns the stamp of a file of `size` bytes, written at the epoch.
const fn stamp(size: u64) -> Stamp {
    Stamp {
        size,
        modified: 0,
        changed: 0,
        device: 1,
        record: 1,
        mode: 0,
    }
}

/// Returns a recording at `revision`, of the run `ran`, in which `actor` opened `shop/rates.yaml`.
fn recording(revision: &str, ran: Ran, actor: Actor) -> Recording {
    let recorded = Recorded {
        name: "r7".to_owned(),
        revision: revision.to_owned(),
        ran,
        actors: vec![actor],
    };
    Recording::new(
        recorded,
        [(
            "shop/rates.yaml".to_owned(),
            [vec![0], vec![], vec![], vec![]],
        )],
    )
}

/// Returns what the working tree `head` owes against `origin/main`, `c1`, which holds `base`, given `read` as the recording; `c1`'s parent `c0` holds `base` too, `c1` was made `hours` after it, and `c2`, which `HEAD` names, after both.
fn asked(
    base: &[(&str, &str)],
    head: &[(&str, &str)],
    hours: i64,
    read: Option<Result<Recording, RecordingsError>>,
) -> Impacted {
    let history = MemoryRevisions::new()
        .with("c0", commit("c0", base))
        .with_parents("c1", commit("c1", base), &["c0"])
        .with_parents("c2", commit("c2", base), &["c1"])
        .named("HEAD", "c2")
        .named("origin/main", "c1")
        .with_default("origin/main")
        .with_time("c0", 1_000)
        .with_time("c1", 1_000 + hours * HOUR);
    let given = read.is_some();
    let engine = engine(head, history, MemoryProjects::new()).recorded_by(Given(read.unwrap_or(
        Err(RecordingsError::Absent {
            file: "run.jsonl".into(),
        }),
    )));
    let asking = Asking {
        recording: given.then(|| Path::new("run.jsonl")),
        ..Asking::of(None, None)
    };
    engine.impact(&Asked::at(FOLDER), &asking).unwrap()
}

/// A recording that is whole and fresh, and explains the one data file that the change edits, narrows the answer; each reason that a recording is not read is a ground of its own beside `unread`, and refuses nothing.
///
/// Scenario: the shop beside `shop/rates.yaml`, which the change edits; a recording of a whole run at `c0`, whose test `tests/test_alone.py` opened it, given as such, at 72 hours before the base `c1`, and at 73; given as a part of the suite; at `c2`, the head's commit, which comes after the base; at `c9`, which the history does not hold; as a file that does not read; and not given.
///
/// Expected behavior:
/// - at 72 hours the answer is narrowed, names `r7` of `c0` with no unmodelled load, and owes `tests/test_alone.py` by the recording, its chain one hop to the data file;
/// - each other answer is everything, by `unread`, which names the data file, and `unrecorded`, as stale at 73 hours, of part of the suite, of two commits that are no ancestor, not read and not given, in turn.
#[test]
fn a_fresh_whole_recording_narrows_and_each_reason_that_one_is_not_read_is_a_ground() {
    let base = with(&SHOP, "shop/rates.yaml", "rate: 1\n");
    let head = with(&base, "shop/rates.yaml", "rate: 2\n");
    let test = || Actor::Test("tests/test_alone.py".to_owned());
    let whole = |revision: &str| Ok(recording(revision, Ran::Whole, test()));
    let not_read = RecordingsError::NotRead {
        file: "run.jsonl".into(),
        said: "no line".to_owned(),
    };

    let fresh = asked(&base, &head, 72, Some(whole("c0")));
    let unread: Vec<Vec<Ground>> = [
        asked(&base, &head, 73, Some(whole("c0"))),
        asked(
            &base,
            &head,
            1,
            Some(Ok(recording("c0", Ran::Part, test()))),
        ),
        asked(&base, &head, 1, Some(whole("c2"))),
        asked(&base, &head, 1, Some(whole("c9"))),
        asked(&base, &head, 1, Some(Err(not_read.clone()))),
        asked(&base, &head, 1, None),
    ]
    .map(|impacted| impacted.grounds)
    .into();

    assert_eq!(
        (fresh.grounds.as_slice(), fresh.recording.as_ref()),
        (
            &[][..],
            Some(&RecordingRead {
                name: "r7".to_owned(),
                commit: "c0".to_owned(),
                unmodelled: 0,
            })
        )
    );
    assert_eq!(
        owed(&fresh),
        these(&[("tests/test_alone.py", "recorded 1 shop/rates.yaml")])
    );
    let chain = fresh.tests[0].chain.clone();
    assert_eq!(chain, None, "no chain is asked for without `--out`");
    let paths = vec!["shop/rates.yaml".to_owned()];
    let why = [
        Unrecorded::Stale {
            base: "c1".to_owned(),
            hours: 73,
        },
        Unrecorded::Part,
        Unrecorded::NoAncestor {
            commit: "c2".to_owned(),
            base: "c1".to_owned(),
        },
        Unrecorded::NoAncestor {
            commit: "c9".to_owned(),
            base: "c1".to_owned(),
        },
        Unrecorded::NotRead(not_read.to_string()),
        Unrecorded::NotGiven,
    ];
    let expected: Vec<Vec<Ground>> = why
        .into_iter()
        .map(|why| {
            vec![
                Ground::Unread {
                    paths: paths.clone(),
                },
                Ground::Unrecorded(why),
            ]
        })
        .collect();
    assert_eq!(unread, expected);
}

/// A default input that the change touches is the ground `input`, and a path that the run as a whole used the ground `recorded`, whatever the recording explains; each test owed is still listed, at least.
///
/// Scenario: a fresh recording whose run as a whole opened `shop/rates.yaml`; one change edits that file; another edits `uv.lock` and `shop/rates.py`, asked with chains.
///
/// Expected behavior:
/// - the first is everything by `recorded`, which names the data file, and owes no test;
/// - the second is everything by `input`, which names `uv.lock` in the group `lock`, owes `tests/test_orders.py` by its chain of two hops, and gives that chain.
#[test]
fn a_default_input_and_a_path_that_the_run_used_are_grounds_and_the_tests_owed_are_still_listed() {
    let base = with(&SHOP, "shop/rates.yaml", "rate: 1\n");
    let base = with(&base, "uv.lock", "version = 1\n");
    let data = with(&base, "shop/rates.yaml", "rate: 2\n");
    let lock = with(
        &with(&base, "uv.lock", "version = 2\n"),
        "shop/rates.py",
        "RATE = 2\n",
    );
    let run = || Some(Ok(recording("c0", Ran::Whole, Actor::Run)));

    let used = asked(&base, &data, 1, run());
    let locked = {
        let history = MemoryRevisions::new()
            .with("c0", commit("c0", &base))
            .with_parents("c1", commit("c1", &base), &["c0"])
            .named("HEAD", "c1")
            .named("origin/main", "c1")
            .with_default("origin/main");
        let engine = engine(&lock, history, MemoryProjects::new())
            .recorded_by(Given(Ok(recording("c0", Ran::Whole, Actor::Run))));
        let asking = Asking {
            recording: Some(Path::new("run.jsonl")),
            chained: true,
            ..Asking::of(None, None)
        };
        engine.impact(&Asked::at(FOLDER), &asking).unwrap()
    };

    assert_eq!(
        used.grounds,
        [Ground::Recorded {
            paths: vec!["shop/rates.yaml".to_owned()]
        }]
    );
    assert_eq!(owed(&used), these(&[]));
    assert_eq!(
        locked.grounds,
        [Ground::Input {
            paths: vec![("uv.lock".to_owned(), "lock")]
        }]
    );
    assert_eq!(
        owed(&locked),
        these(&[("tests/test_orders.py", "2 shop/rates.py")])
    );
    assert_eq!(locked.tests[0].chain.as_ref().map(Vec::len), Some(2));
}

/// A recording is read once for each stamp of its file and taken from where it was kept after that; a file whose stamp moved is read again, and the answer is the same each time.
///
/// Scenario: caches in memory, begun a day after the epoch, and a tree that stands at a place; the shop beside `shop/rates.yaml`, which the change edits; a fresh recording whose test `tests/test_alone.py` opened it, its file written at the epoch. The change is answered twice, and once more with the file's size moved.
///
/// Expected behavior:
/// - the file is read once for the first two answers, and once more for the third;
/// - the three answers are narrowed, and the same.
#[test]
fn a_recording_is_read_once_for_each_stamp_of_its_file() {
    let base = with(&SHOP, "shop/rates.yaml", "rate: 1\n");
    let head = with(&base, "shop/rates.yaml", "rate: 2\n");
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &base))
        .named("HEAD", "c1")
        .named("origin/main", "c1")
        .with_default("origin/main");
    let place = Place {
        repository: PathBuf::from("/r"),
        tree: PathBuf::from("/r"),
    };
    let working = tree(Revision::Working, &head).standing_at(place);
    let caches = MemoryCaches::new().begun_at(UNIX_EPOCH + Duration::from_hours(24));
    let read = Arc::new(AtomicUsize::new(0));
    let opened = recording(
        "c1",
        Ran::Whole,
        Actor::Test("tests/test_alone.py".to_owned()),
    );
    let answer = |size: u64| {
        let outside = Outside {
            trees: MemoryFolders::new()
                .with(FOLDER, working.clone())
                .with_history(FOLDER, history.clone()),
            parser: Ruff,
            projects: MemoryProjects::new(),
            caches: caches.clone(),
            threads: Threads::ONE,
        };
        let engine =
            Building::new(outside).recorded_by(Counted(opened.clone(), Arc::clone(&read), size));
        let asking = Asking {
            recording: Some(Path::new("run.jsonl")),
            ..Asking::of(None, None)
        };
        engine.impact(&Asked::at(FOLDER), &asking).unwrap()
    };

    let first = answer(1);
    let second = answer(1);
    let read_twice = read.load(Ordering::SeqCst);
    let third = answer(2);

    assert_eq!((read_twice, read.load(Ordering::SeqCst)), (1, 2));
    assert_eq!((first.grounds.as_slice(), &first), (&[][..], &second));
    assert_eq!(second, third);
}
