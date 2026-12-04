// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run keeps of its graph, by hand: a record read back as it was written, and bytes that are none; the key's context and the key, each moved by each of its inputs; and the content ids that a kept table gives without reading a file, and what is read for the others.

use std::collections::{BTreeSet, HashSet};
use std::num::NonZeroUsize;
use std::sync::Mutex;
use std::thread::{self, ThreadId};

use facts::{ContentId, Extractor, seal};
use graph::{LINKER, LazyMode, Statements};
use ports::{
    Entry, MemoryTree, Reading, Revision, SETTLED, Stamp, Stands, StatedRoot, Token, Tree,
    TreeError, TreePath,
};

use super::key::{Context, Found, LAZY, contents, context, key};
use super::record::{Record, Row};
use crate::build::read::Stated;
use crate::build::threads::Threads;

/// Returns the path `path`.
fn at(path: &str) -> TreePath {
    TreePath::new(path).unwrap()
}

/// Returns a stamp of a file of `size` bytes, changed at naught.
const fn stamp(size: u64) -> Stamp {
    Stamp {
        size,
        modified: 0,
        changed: 0,
        device: 1,
        record: 2,
        mode: 0o644,
    }
}

/// Returns a record that holds a row with a stamp and one with none, every count, a file not admitted and one capped, a project of each reading, and some bytes as its snapshot.
fn record() -> Record {
    let mut statements = Statements {
        external: 3,
        missing: 1,
        standard_library: 2,
        ..Statements::default()
    };
    statements.packages.insert("httpx".to_owned(), 2);
    let stated = |folder: &str, reading: Reading| Stated {
        folder: folder.to_owned(),
        file: format!("{folder}/pyproject.toml"),
        reading,
    };
    Record {
        key: [9; 32],
        begun: 1_700_000_000_000_000_000,
        table: vec![
            Row {
                path: b"a.py".to_vec(),
                content: [1; 32],
                stamp: Some(stamp(5)),
            },
            Row {
                path: b"b/pyproject.toml".to_vec(),
                content: [2; 32],
                stamp: None,
            },
        ],
        statements,
        not_admitted: vec!["broken.py".to_owned()],
        capped: vec!["deep.py".to_owned()],
        projects: vec![
            stated(
                "a",
                Reading::Roots(vec![
                    StatedRoot::itself("a/src"),
                    StatedRoot::judged_by("a", "a/pkg").unwrap(),
                ]),
            ),
            stated("b", Reading::Nothing),
            stated("c", Reading::NotRead("`x` is given".to_owned())),
            stated(
                "d",
                Reading::Invalid("the file is no TOML: oops".to_owned()),
            ),
        ],
        snapshot: b"the snapshot's bytes".to_vec(),
    }
}

/// A record reads back as it was written, and its table finds each of its paths.
///
/// Scenario: a record that holds a row with a stamp and one with none, the statements counted, a file not admitted and one capped, a project of each of the four readings and some bytes as its snapshot is written as bytes and read back; its table is asked for each of its paths and for one that it does not hold.
///
/// Expected behavior:
/// - what is read back is the record written;
/// - the table gives the row of `a.py` and that of `b/pyproject.toml`, and none for `c.py`.
#[test]
fn a_record_reads_back_as_it_was_written() {
    let written = record();

    let read = Record::decode(written.encode());

    assert_eq!(read.as_ref(), Some(&written));
    assert_eq!(
        (
            written.row(b"a.py").map(|row| row.content),
            written.row(b"b/pyproject.toml").map(|row| row.content),
            written.row(b"c.py")
        ),
        (Some([1; 32]), Some([2; 32]), None)
    );
}

/// Bytes of another major, whose head does not hold its seal, cut inside the head or that say a head longer than they hold are no record.
///
/// Scenario: the bytes of a record are changed five ways: the major raised by one; one byte of the head changed; cut at the middle of the head; no bytes at all; and the head's length raised past the bytes. Each is read.
///
/// Expected behavior:
/// - none of the five is a record;
/// - the bytes as written are one, as a control.
#[test]
fn bytes_of_another_major_unsealed_or_cut_are_no_record() {
    let bytes = record().encode();
    let mut major = bytes.clone();
    major[0] += 1;
    let mut changed = bytes.clone();
    changed[30] ^= 1;
    let cut = bytes[..bytes.len() / 2].to_vec();
    let mut longer = bytes.clone();
    longer[12] = 0xff;

    let read: Vec<bool> = [major, changed, cut, Vec::new(), longer]
        .into_iter()
        .map(|bytes| Record::decode(bytes).is_some())
        .collect();

    assert_eq!(read, [false; 5]);
    assert!(Record::decode(bytes).is_some());
}

/// A head that holds a byte past what it reads is no record, though its seal holds.
///
/// Scenario: the head of a record's bytes is given one more byte, naught, at its end, its length raised by one and its seal made again over it, so that the seal holds; and, as a control, the head is sealed again as it is.
///
/// Expected behavior:
/// - the bytes whose head holds the byte more are no record;
/// - the head sealed again as it is reads back as the record written.
#[test]
fn a_head_that_holds_a_byte_past_what_it_reads_is_no_record() {
    let written = record();
    let bytes = written.encode();
    let length = usize::try_from(u64::from_le_bytes(bytes[12..20].try_into().unwrap())).unwrap();
    let (head, snapshot) = (&bytes[20..20 + length], &bytes[20 + length..]);
    let framed = |head: &[u8]| -> Vec<u8> {
        let mut framed = bytes[..4].to_vec();
        framed.extend(seal(&[head]));
        framed.extend(u64::try_from(head.len()).unwrap().to_le_bytes());
        framed.extend(head);
        framed.extend(snapshot);
        framed
    };
    let mut longer = head.to_vec();
    longer.push(0);

    let read = (
        Record::decode(framed(&longer)),
        Record::decode(framed(head)),
    );

    assert_eq!(read, (None, Some(written)));
}

/// The key's context moves with each input of linking that is not the tree, and a run's context is this build's.
///
/// Scenario: the context of a run of this build, with extractor 5, reader 1 and the roots `a` and `b`, is computed again as it is, and with each input changed alone: the snapshot's layout's major and its minor, the facts' codec's major and its minor, linking's number, the extractor, the reader's number, the lazy mode, the roots in the other order, the root `a` alone, and no root.
///
/// Expected behavior:
/// - a run's inputs are the versions of `graph` and `facts`, `LINKER` and `LAZY`, the normal mode, with the extractor, the reader and the roots given; and `context` digests them;
/// - the same inputs give the same context, with the extractor 5;
/// - each of the eleven changes gives a context that differs from it, and from each other.
#[test]
fn the_context_moves_with_each_input_of_linking_that_is_not_the_tree() {
    let (ab, ba, a) = (
        ["a".to_owned(), "b".to_owned()],
        ["b".to_owned(), "a".to_owned()],
        ["a".to_owned()],
    );
    let run = Context::now(Extractor::new(5), 1, &ab);
    let changed = |change: fn(&mut Context<'_>)| {
        let mut changed = run;
        change(&mut changed);
        changed
    };

    let others = [
        changed(|context| context.layout.0 += 1),
        changed(|context| context.layout.1 += 1),
        changed(|context| context.codec.0 += 1),
        changed(|context| context.codec.1 += 1),
        changed(|context| context.linker += 1),
        changed(|context| context.extractor = Extractor::new(6)),
        changed(|context| context.reader = 2),
        changed(|context| context.lazy = LazyMode::All),
        Context { given: &ba, ..run },
        Context { given: &a, ..run },
        Context { given: &[], ..run },
    ];

    assert_eq!(
        (run.layout, run.codec, run.linker, run.lazy, LAZY),
        (
            (graph::VERSION.major, graph::VERSION.minor),
            (facts::VERSION.major, facts::VERSION.minor),
            LINKER,
            LazyMode::Normal,
            LazyMode::Normal
        )
    );
    assert_eq!(
        (run.extractor, run.reader, run.given),
        (Extractor::new(5), 1, &ab[..])
    );
    assert_eq!(context(Extractor::new(5), 1, &ab), run.key());
    assert_eq!(run.key().extractor, Extractor::new(5));
    let mut contexts: Vec<ContentId> = others.iter().map(|other| other.key().context).collect();
    contexts.push(run.key().context);
    contexts.sort();
    contexts.dedup();
    assert_eq!(contexts.len(), 12);
}

/// The key moves with each entry, with what stands there, and with each content id.
///
/// Scenario: the key of a context, the entries `a.py`, a file, and `l`, a link to `a.py`, and the content ids of `a.py` is computed again as it is, and with one change each: another context; an entry added; `l` a link to `b.py`; `l` a nested tree; and another content id of `a.py`.
///
/// Expected behavior:
/// - the same inputs give the same key;
/// - each of the five changes gives a key that differs from it, and from each other.
#[test]
fn the_key_moves_with_each_entry_what_stands_there_and_each_content_id() {
    let base = context(Extractor::new(5), 1, &[]);
    let other = context(Extractor::new(5), 2, &[]);
    let entry = |path: &str, stands: Stands| Entry {
        path: at(path),
        stands,
    };
    let entries = vec![
        entry("a.py", Stands::File),
        entry("l", Stands::Link(b"a.py".to_vec())),
    ];
    let a = at("a.py");
    let contents = [(&a, [1; 32])];
    let first = key(&base, &entries, &contents);
    let mut added = entries.clone();
    added.push(entry("z.txt", Stands::File));

    let others = [
        key(&other, &entries, &contents),
        key(&base, &added, &contents),
        key(
            &base,
            &[
                entries[0].clone(),
                entry("l", Stands::Link(b"b.py".to_vec())),
            ],
            &contents,
        ),
        key(
            &base,
            &[entries[0].clone(), entry("l", Stands::Nested)],
            &contents,
        ),
        key(&base, &entries, &[(&a, [2; 32])]),
    ];

    assert_eq!(key(&base, &entries, &contents), first);
    let mut keys = others.to_vec();
    keys.push(first);
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), 6);
}

/// Holds a tree in memory, keeping the thread that each file's bytes were read on.
#[derive(Debug)]
struct OnThreads {
    /// The tree.
    tree: MemoryTree,
    /// The threads that files' bytes were read on.
    on: Mutex<HashSet<ThreadId>>,
}

impl Tree for OnThreads {
    fn revision(&self) -> Revision {
        self.tree.revision()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        self.tree.entries()
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        self.tree.tokens(paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        self.on.lock().unwrap().insert(thread::current().id());
        self.tree.bytes(path)
    }

    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        self.tree.stamp(path)
    }
}

/// What content ids were found, and each file read for them, by its path, with whether it kept its bytes.
type Given = (Option<Vec<[u8; 32]>>, Vec<(String, bool)>);

/// The files of the tree that the content ids are asked of, each holding its own name as its bytes.
const NAMES: [&str; 6] = ["a.py", "b.py", "c.py", "d.py", "e.py", "pyproject.toml"];

/// When the content ids are asked: 3 s after the stamps' time.
const NOW: i128 = SETTLED + 1_000_000_000;

/// Returns the content id of the bytes `name`.
fn own(name: &str) -> [u8; 32] {
    *ContentId::of(name.as_bytes()).bytes()
}

/// Returns the tree of `NAMES`, each holding its name as its bytes.
fn named() -> MemoryTree {
    let mut tree = MemoryTree::new(Revision::Working);
    for name in NAMES {
        tree = tree.with_file(at(name), name.as_bytes()).unwrap();
    }
    tree
}

/// Returns a record of `tree` kept by a run that began at `begun`: `a.py` and `b.py` with the stamp that the tree gives them and a content id that no bytes give; `c.py` with a stamp of another size and the content id of its own bytes; `d.py` with no stamp and a content id that no bytes give; `pyproject.toml` with a stamp of another size and the content id of its bytes; and no row of `e.py`.
fn kept_at(tree: &MemoryTree, begun: i128) -> Record {
    let row = |name: &str, content: [u8; 32], stamp: Option<Stamp>| Row {
        path: name.as_bytes().to_vec(),
        content,
        stamp,
    };
    let other = |name: &str| {
        let mut other = tree.stamp(&at(name)).unwrap();
        other.size += 1;
        Some(other)
    };
    Record {
        begun,
        table: vec![
            row("a.py", [7; 32], tree.stamp(&at("a.py"))),
            row("b.py", [7; 32], tree.stamp(&at("b.py"))),
            row("c.py", own("c.py"), other("c.py")),
            row("d.py", [7; 32], None),
            row(
                "pyproject.toml",
                own("pyproject.toml"),
                other("pyproject.toml"),
            ),
        ],
        ..record()
    }
}

/// Returns what `found` found: its content ids, and each file read, with whether it kept its bytes, each read file's content id held to be that of its bytes.
fn given(found: &Found<'_>) -> Given {
    let contents = found.contents.as_ref();
    let read = found.read.iter().map(|(path, hashed)| {
        assert_eq!(hashed.content.bytes(), &own(&path.to_string()));
        (path.to_string(), hashed.bytes.is_some())
    });
    (
        contents.map(|found| found.iter().map(|(_, content)| *content).collect()),
        read.collect(),
    )
}

/// What the record kept at `SETTLED` gives on `named`: the rows' content ids for `a.py` and `b.py` and the others' own, and four files read, each keeping its bytes but `c.py`.
fn settled_expected() -> Given {
    let read = [
        ("c.py", false),
        ("d.py", true),
        ("e.py", true),
        ("pyproject.toml", true),
    ];
    (
        Some(vec![
            [7; 32],
            [7; 32],
            own("c.py"),
            own("d.py"),
            own("e.py"),
            own("pyproject.toml"),
        ]),
        read.iter()
            .map(|(name, bytes)| ((*name).to_owned(), *bytes))
            .collect(),
    )
}

/// A row whose stamp is the tree's, settled, gives its content id without the file's bytes; any other path is read once, and keeps its bytes only where a run that links anew needs them.
///
/// Scenario: the tree `named` holds `a.py`, `b.py`, `c.py`, `d.py`, `e.py` and `pyproject.toml`, each with bytes of its own, `pyproject.toml` a project's file; the record `kept_at` holds rows for all but `e.py`, two with the tree's stamps. Their content ids are asked as of `NOW`, 3 s after the stamps' time, on one thread: once with the record kept at 2 s, once with it kept at 1 s, within `SETTLED` of the stamps; then `f.py`, which the tree does not hold, is asked.
///
/// Expected behavior:
/// - where the stamps are settled, `a.py` and `b.py` give the rows' content ids, and the others the content ids of their bytes; four files are read, and keep their bytes but `c.py`, whose bytes are those of its row: `d.py` and `e.py`, which differ from their row or have none, and `pyproject.toml`, a project's file;
/// - where the stamps are not settled, each of the six gives the content id of its bytes, six read;
/// - a path whose bytes cannot be read gives no content ids, and nothing read.
#[test]
fn a_row_whose_stamp_is_the_tree_s_and_settled_gives_its_content_without_the_bytes() {
    let tree = named();
    let paths: Vec<TreePath> = NAMES.iter().map(|name| at(name)).collect();
    let needed: Vec<&TreePath> = paths.iter().collect();
    let (project, missing) = (at("pyproject.toml"), at("f.py"));
    let projects: BTreeSet<&TreePath> = [&project].into_iter().collect();
    let one = Threads::ONE;

    let settled = contents(
        &tree,
        &kept_at(&tree, SETTLED),
        &needed,
        &projects,
        NOW,
        one,
    );
    let unsettled = contents(&tree, &kept_at(&tree, 1), &needed, &projects, NOW, one);
    let unread = contents(
        &tree,
        &kept_at(&tree, SETTLED),
        &[&missing],
        &projects,
        NOW,
        one,
    );

    assert_eq!(given(&settled), settled_expected());
    let (all, read_all) = given(&unsettled);
    assert_eq!(all, Some(NAMES.iter().map(|name| own(name)).collect()));
    assert_eq!(read_all.len(), 6);
    assert_eq!(given(&unread), (None, Vec::new()));
}

/// The files read for a kept graph's key on four threads are read on the threads asked of the system, and give what one thread gives.
///
/// Scenario: the content ids of the tree `named` are asked as of `NOW`, with the record `kept_at` kept at 2 s, on four threads, through a seam that keeps the thread that each file's bytes are read on.
///
/// Expected behavior:
/// - what is found is what one thread finds: the rows' content ids for `a.py` and `b.py`, the others' own, and four files read, each keeping its bytes but `c.py`;
/// - the files are read on threads asked of the system, and none on the thread that asked.
#[test]
fn the_files_read_for_the_key_on_four_threads_are_read_on_the_threads_asked() {
    let tree = named();
    let paths: Vec<TreePath> = NAMES.iter().map(|name| at(name)).collect();
    let needed: Vec<&TreePath> = paths.iter().collect();
    let project = at("pyproject.toml");
    let projects: BTreeSet<&TreePath> = [&project].into_iter().collect();
    let seam = OnThreads {
        tree: tree.clone(),
        on: Mutex::default(),
    };
    let four = Threads::new(NonZeroUsize::new(4).unwrap());

    let found = contents(
        &seam,
        &kept_at(&tree, SETTLED),
        &needed,
        &projects,
        NOW,
        four,
    );

    assert_eq!(given(&found), settled_expected());
    let on = seam.on.into_inner().unwrap();
    assert!(!on.is_empty() && !on.contains(&thread::current().id()));
}
