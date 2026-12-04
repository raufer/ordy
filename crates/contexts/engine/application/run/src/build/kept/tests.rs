// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run keeps of its graph, by hand: a record read back as it was written, and bytes that are none; the key's context and the key, each moved by each of its inputs; and the content ids that a kept table gives without reading a file.

use facts::{ContentId, Extractor};
use graph::Statements;
use ports::{
    Entry, MemoryTree, Reading, Revision, SETTLED, Stamp, Stands, StatedRoot, Tree, TreePath,
};

use super::key::{Contents, contents, context, key};
use super::record::{Record, Row};
use crate::build::read::Stated;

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

/// The key's context moves with the extractor, the reader's number and the roots given, their order among them.
///
/// Scenario: the context of extractor 5, reader 1 and the roots `a` and `b` is computed again as it is, and with each input changed alone: extractor 6, reader 2, the roots `b` and `a`, the root `a` alone, and no root.
///
/// Expected behavior:
/// - the same inputs give the same context, with the extractor 5;
/// - each of the five changes gives a context that differs from it, and from each other.
#[test]
fn the_context_moves_with_the_extractor_the_reader_and_the_roots_given() {
    let roots =
        |given: &[&str]| -> Vec<String> { given.iter().map(|root| (*root).to_owned()).collect() };
    let first = context(Extractor::new(5), 1, &roots(&["a", "b"]));

    let others = [
        context(Extractor::new(6), 1, &roots(&["a", "b"])),
        context(Extractor::new(5), 2, &roots(&["a", "b"])),
        context(Extractor::new(5), 1, &roots(&["b", "a"])),
        context(Extractor::new(5), 1, &roots(&["a"])),
        context(Extractor::new(5), 1, &[]),
    ];

    assert_eq!(context(Extractor::new(5), 1, &roots(&["a", "b"])), first);
    assert_eq!(first.extractor, Extractor::new(5));
    let mut contexts: Vec<ContentId> = others.iter().map(|other| other.context).collect();
    contexts.push(first.context);
    contexts.sort();
    contexts.dedup();
    assert_eq!(contexts.len(), 6);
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

/// A row whose stamp is the tree's, settled, gives its content id without the file's bytes; any other path is read.
///
/// Scenario: a tree holds `a.py`, `b.py`, `c.py`, `d.py` and `e.py`, each with bytes of its own. A record kept at `kept` holds a row for each of the first four, each with a content id that no bytes give: `a.py` and `b.py` with the stamp that the tree gives them, `c.py` with a stamp of another size and `d.py` with none; `e.py` has no row. Their content ids are asked as of `now`, once 3 s after the stamps' time with the record kept at 2 s, and once with the record kept at 1 s, within `SETTLED` of the stamps; then `f.py`, which the tree does not hold, is asked.
///
/// Expected behavior:
/// - where the stamps are settled, `a.py` and `b.py` give the rows' content ids, and `c.py`, `d.py` and `e.py` the content ids of their bytes, three files read;
/// - where they are not, each of the five gives the content id of its bytes, five read;
/// - a path whose bytes cannot be read gives nothing.
#[test]
fn a_row_whose_stamp_is_the_tree_s_and_settled_gives_its_content_without_the_bytes() {
    let names = ["a.py", "b.py", "c.py", "d.py", "e.py"];
    let mut tree = MemoryTree::new(Revision::Working);
    for name in names {
        tree = tree.with_file(at(name), name.as_bytes()).unwrap();
    }
    let paths: Vec<TreePath> = names.iter().map(|name| at(name)).collect();
    let needed: Vec<&TreePath> = paths.iter().collect();
    let own = |name: &str| *ContentId::of(name.as_bytes()).bytes();
    let row = |name: &str, stamp: Option<Stamp>| Row {
        path: name.as_bytes().to_vec(),
        content: [7; 32],
        stamp,
    };
    let mut other = tree.stamp(&at("c.py")).unwrap();
    other.size += 1;
    let kept_at = |begun: i128| Record {
        begun,
        table: vec![
            row("a.py", tree.stamp(&at("a.py"))),
            row("b.py", tree.stamp(&at("b.py"))),
            row("c.py", Some(other)),
            row("d.py", None),
        ],
        ..record()
    };
    let now = SETTLED + 1_000_000_000;
    let missing = at("f.py");

    let settled = contents(&tree, &kept_at(SETTLED), &needed, now);
    let unsettled = contents(&tree, &kept_at(1), &needed, now);
    let unread = contents(&tree, &kept_at(SETTLED), &[&missing], now);

    let given = |found: &Option<(Contents<'_>, usize)>| {
        found.as_ref().map(|(found, read)| {
            (
                found
                    .iter()
                    .map(|(_, content)| *content)
                    .collect::<Vec<_>>(),
                *read,
            )
        })
    };
    assert_eq!(
        given(&settled),
        Some((
            vec![[7; 32], [7; 32], own("c.py"), own("d.py"), own("e.py")],
            3
        ))
    );
    assert_eq!(
        given(&unsettled),
        Some((names.iter().map(|name| own(name)).collect(), 5))
    );
    assert_eq!(unread, None);
}
