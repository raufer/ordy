// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cache on disk, held to the suite of the cache.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use ordy_cache_disk::DiskCaches;
use ports::{Cache, Caches, Kept, Place, Stored, TreePath};
use ports_suite::cache::{
    EXTRACTOR, assert_keeps_each_place_apart, assert_keeps_for_the_next_run,
    assert_keeps_from_threads, assert_reads_damage_as_nothing,
    assert_refuses_nothing_when_not_written,
};

use crate::{at, files, fresh};

/// The second at which each run of these tests begins, in 2004: after
/// every stamp that the suite keeps, and before any file that the tests
/// write, so that no prune removes one.
const BEGUN: u64 = 1_100_000_000;

/// Returns the caches in a fresh folder named `name`.
fn caches(name: &str) -> (PathBuf, DiskCaches) {
    let root = fresh(name);
    (root.clone(), DiskCaches::new(Some(root), at(BEGUN)))
}

/// Returns the packs under `root`.
fn packs(root: &Path) -> Vec<PathBuf> {
    let packs: Vec<PathBuf> = files(root)
        .into_iter()
        .filter(|place| place.extension().is_some_and(|ending| ending == "pack"))
        .collect();
    assert!(
        !packs.is_empty(),
        "a pack was written under {}",
        root.display()
    );
    packs
}

/// The caches on disk keep what one run kept for the next run of the place, and nothing else.
///
/// Scenario: caches in a fresh folder are held to the suite's keeping for the next run.
///
/// Expected behavior:
/// - a place that no run wrote gives nothing, and what a run keeps is not read back by that run;
/// - a run that kept something writes it, and the next run reads each file kept with its stamp by that stamp and by its content id;
/// - a file kept with no stamp is read by its content id alone, and a stamp that differs gives nothing;
/// - a run that keeps what it read, as it read it, writes nothing;
/// - a run that keeps less writes, and the next run reads only what it kept.
#[test]
fn the_caches_on_disk_keep_what_one_run_kept_for_the_next() {
    assert_keeps_for_the_next_run(&caches("next").1);
}

/// The caches on disk keep each place, repository and extractor apart.
///
/// Scenario: caches in a fresh folder are held to the suite's keeping of each place apart.
///
/// Expected behavior:
/// - a tree of another repository, and the same place for another extractor, read nothing of what was kept;
/// - another tree of the same repository, that no run wrote, reads the facts by their content ids, and no stamp;
/// - a third tree reads what the newest tree of the repository kept, and not what the first kept alone;
/// - the first tree still reads what it kept.
#[test]
fn the_caches_on_disk_keep_each_place_apart() {
    assert_keeps_each_place_apart(&caches("apart").1);
}

/// The caches on disk keep what several threads keep at once.
///
/// Scenario: caches in a fresh folder are held to the suite's keeping from four threads at once.
///
/// Expected behavior:
/// - the run that kept from several threads writes;
/// - the next run reads every file that each thread kept.
#[test]
fn the_caches_on_disk_keep_what_several_threads_keep_at_once() {
    assert_keeps_from_threads(&caches("threads").1);
}

/// The caches on disk read a pack as nothing kept, whatever damaged it, and write over it.
///
/// Scenario: in a fresh folder each time, caches are held to the suite's reading of damage as nothing, with each pack damaged in one way: a byte of its middle changed; cut to half its length; and replaced by a text that is no pack.
///
/// Expected behavior:
/// - a run keeps two files and writes them;
/// - once damaged in each way, the next run reads neither file, by its stamp or by its content id;
/// - that run keeps one file again and writes it, and the run after it reads that file.
#[test]
fn the_caches_on_disk_read_a_damaged_pack_as_nothing_kept() {
    let damages: [(&str, Damage); 3] = [
        ("changed", |mut bytes| {
            let middle = bytes.len() / 2;
            bytes
                .get_mut(middle)
                .into_iter()
                .for_each(|byte| *byte ^= 1);
            bytes
        }),
        ("cut", |mut bytes| {
            bytes.truncate(bytes.len() / 2);
            bytes
        }),
        ("foreign", |_| b"no pack at all\n".to_vec()),
    ];
    for (name, damaged) in damages {
        let (root, caches) = caches(&format!("damaged-{name}"));
        assert_reads_damage_as_nothing(&caches, || {
            for pack in packs(&root) {
                let bytes = fs::read(&pack).unwrap_or_else(|error| panic!("{pack:?}: {error}"));
                fs::write(&pack, damaged(bytes))
                    .unwrap_or_else(|error| panic!("{pack:?}: {error}"));
            }
        });
    }
}

/// Damages a pack's bytes in one way.
type Damage = fn(Vec<u8>) -> Vec<u8>;

/// Holds the folders under a root at a mode that refuses writing, and
/// gives them their owner's back when dropped, so that they can be removed
/// whatever the test came to.
struct Closed(Vec<PathBuf>);

impl Drop for Closed {
    fn drop(&mut self) {
        for folder in &self.0 {
            let _ = fs::set_permissions(folder, fs::Permissions::from_mode(0o755));
        }
    }
}

/// Returns every folder under `root`, `root` among them.
fn folders(root: &Path) -> Vec<PathBuf> {
    let mut found = vec![root.to_path_buf()];
    let below = fs::read_dir(root).into_iter().flatten().flatten();
    for entry in below.filter(|entry| entry.path().is_dir()) {
        found.extend(folders(&entry.path()));
    }
    found
}

/// The caches on disk refuse nothing when their folder may not be written, and the next run reads what was kept before.
///
/// Scenario: caches in a fresh folder are held to the suite's refusing nothing when closed, every folder of the cache's set to a mode that refuses writing.
///
/// Expected behavior:
/// - a run keeps a file and writes it;
/// - once closed, a run that keeps another file is told that it was not written, and why;
/// - the next run reads the file that the earlier run kept, and not the other.
#[test]
fn the_caches_on_disk_refuse_nothing_when_their_folder_may_not_be_written() {
    let (root, caches) = caches("closed");
    let mut closed = Closed(Vec::new());
    assert_refuses_nothing_when_not_written(&caches, || {
        closed.0 = folders(&root);
        for folder in &closed.0 {
            fs::set_permissions(folder, fs::Permissions::from_mode(0o555))
                .unwrap_or_else(|error| panic!("{folder:?} is closed: {error}"));
        }
    });
}

/// Caches that know no folder give nothing and write nothing, and say why.
///
/// Scenario: caches with no folder give the cache of a place, which keeps a file's facts and writes.
///
/// Expected behavior:
/// - the cache gives nothing for the file;
/// - its write says that it was not written, because no folder is known for the cache.
#[test]
fn caches_that_know_no_folder_give_nothing_and_write_nothing() {
    let caches = DiskCaches::new(None, at(BEGUN));
    let place = Place {
        repository: PathBuf::from("/repository"),
        tree: PathBuf::from("/repository"),
    };
    let path = TreePath::new("a.py").expect("a path");
    let content = facts::ContentId::of(b"a = 1\n");
    let cache = caches.at(&place, EXTRACTOR);

    cache.keep(&path, None, content, Kept::Made(b"facts".to_vec()));

    assert_eq!(
        cache.by_content(&content),
        None,
        "the cache gives nothing for the file"
    );
    assert_eq!(
        cache.write(),
        Stored::NotWritten("no folder is known for the cache".to_owned()),
        "its write says that no folder is known for the cache"
    );
}

/// A stamp of a file changed as late as the run that kept it began is not trusted, and the file is read by its content id.
///
/// Scenario: in a fresh folder, a run that began at a second keeps one file with a stamp of its bytes and its record changed a second earlier, one with a stamp of its bytes changed at that very second and its record earlier, and one with a stamp of its bytes changed earlier and its record at that very second; the next run asks for each by its stamp and by its content id.
///
/// Expected behavior:
/// - the file changed before the run began is given by its stamp;
/// - the file whose bytes changed as the run began is given by its content id alone, and by its stamp nothing;
/// - the file whose record changed as the run began is given by its content id alone, and by its stamp nothing.
#[test]
fn a_stamp_changed_as_late_as_its_run_began_is_not_trusted() {
    let (_, caches) = caches("racy");
    let place = Place {
        repository: PathBuf::from("/racy"),
        tree: PathBuf::from("/racy"),
    };
    let begun = i128::from(BEGUN) * 1_000_000_000;
    let stamp = |modified: i128, changed: i128| ports::Stamp {
        size: 6,
        modified,
        changed,
        device: 1,
        record: 2,
        mode: 0o100_644,
    };
    let earlier = begun - 1_000_000_000;
    let (early, late, touched) = (
        stamp(earlier, earlier),
        stamp(begun, earlier),
        stamp(earlier, begun),
    );
    let (one, other, third) = (
        TreePath::new("early.py").expect("a path"),
        TreePath::new("late.py").expect("a path"),
        TreePath::new("touched.py").expect("a path"),
    );
    let (first, second, last) = (
        facts::ContentId::of(b"early = 1\n"),
        facts::ContentId::of(b"late = 1\n"),
        facts::ContentId::of(b"touched = 1\n"),
    );
    let cache = caches.at(&place, EXTRACTOR);
    cache.keep(
        &one,
        Some(early),
        first,
        Kept::Made(b"early facts".to_vec()),
    );
    cache.keep(
        &other,
        Some(late),
        second,
        Kept::Made(b"late facts".to_vec()),
    );
    cache.keep(
        &third,
        Some(touched),
        last,
        Kept::Made(b"touched facts".to_vec()),
    );
    assert_eq!(cache.write(), Stored::Written, "the run writes");

    let next = caches.at(&place, EXTRACTOR);

    assert_eq!(
        next.by_stamp(&one, &early),
        Some(&b"early facts"[..]),
        "the file changed before the run is given by its stamp"
    );
    assert_eq!(
        (next.by_stamp(&other, &late), next.by_content(&second)),
        (None, Some(&b"late facts"[..])),
        "the file whose bytes changed as the run began is given by its content id alone"
    );
    assert_eq!(
        (next.by_stamp(&third, &touched), next.by_content(&last)),
        (None, Some(&b"touched facts"[..])),
        "the file whose record changed as the run began is given by its content id alone"
    );
}
