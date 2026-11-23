// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bytes of one small graph, written out by hand from the layout: the header, each entry of the table and each section. The seal is what another implementation of SHA-256, Python's `hashlib`, gives for the bytes written out here.

use super::sample::{frozen, parts};
use crate::{Certainty, Edge, Graph, Head, Kind, Loads, Section};

/// The seal of the small graph's snapshot.
const SEAL: [u8; 8] = [0xbb, 0x36, 0xf9, 0x13, 0x73, 0xfb, 0x84, 0x64];

/// Where each section of the small graph starts and how many bytes it
/// holds, in the table's order: the first starts where the 28 bytes of the
/// header and the 20 entries of 16 bytes end, at 348, and each next one
/// where the one before it ends.
const TABLE: [(u64, u64); 20] = [
    (348, 16),
    (364, 16),
    (380, 16),
    (396, 16),
    (412, 16),
    (428, 16),
    (444, 16),
    (460, 12),
    (472, 12),
    (484, 12),
    (496, 8),
    (504, 12),
    (516, 12),
    (528, 8),
    (536, 12),
    (548, 3),
    (551, 12),
    (563, 30),
    (593, 6),
    (599, 6),
];

/// Returns the whole snapshot of the small graph, written out: the
/// signature, the major 1, the minor 0, the seal, the table, and the
/// sections.
fn golden() -> Vec<u8> {
    let mut bytes = b"frozen graph".to_vec();
    bytes.extend([0x01, 0x00, 0x00, 0x00]);
    bytes.extend([0x00, 0x00, 0x00, 0x00]);
    bytes.extend(SEAL);
    for (start, length) in TABLE {
        bytes.extend(start.to_le_bytes());
        bytes.extend(length.to_le_bytes());
    }
    bytes.extend(parts().0.concat());
    bytes
}

/// A freeze writes the small graph as the bytes written out by hand.
///
/// Scenario: the small graph of three files, four edges, two units and two module names is given to a builder out of its order, with one edge given as possible and as certain, and frozen; the 605 bytes expected are the header, the table and the 20 sections written out in this file and in `sample.rs`.
///
/// Expected behavior:
/// - the snapshot is 605 bytes;
/// - its bytes are exactly the bytes written out;
/// - the first entry of the table, at byte 28, is the numbers 348 and 16 in eight bytes each, the lowest byte first;
/// - the first section, at byte 348, is the numbers 0, 4, 8 and 12 in four bytes each, the lowest byte first;
/// - the sections put together by the tests' own writer are the same bytes, seal included.
#[test]
fn a_freeze_writes_the_small_graph_as_the_bytes_written_out_by_hand() {
    let expected = golden();

    let snapshot = frozen();

    assert_eq!(snapshot.as_bytes().len(), 605);
    assert_eq!(snapshot.as_bytes(), expected);
    assert_eq!(
        snapshot.as_bytes()[28..44],
        [0x5c, 0x01, 0, 0, 0, 0, 0, 0, 0x10, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        snapshot.as_bytes()[348..364],
        [0, 0, 0, 0, 4, 0, 0, 0, 8, 0, 0, 0, 12, 0, 0, 0]
    );
    assert_eq!(parts().assembled(), expected);
}

/// The bytes written out by hand open as the small graph.
///
/// Scenario: the 605 bytes written out are opened as a graph of the head, and each of its lists is read.
///
/// Expected behavior:
/// - the files are `a.py`, `b.py` and `t.py`, of the kinds source, source and test;
/// - the labels are `import statement` and `parent package`;
/// - the edges from `a.py` are a certain one at import by `import statement` and a possible one later by `parent package`, both to `b.py`; none goes from `b.py`; those from `t.py` are a certain one for types only to `a.py` and a possible one at import to `b.py`;
/// - the edges to `b.py` are the two from `a.py`, then the one from `t.py`;
/// - the units are `lib`, of `a.py` and `b.py`, and `old`, of no file; `t.py` is in no unit;
/// - the module names are `a` for `a.py` and `pkg.b` for `b.py`, and `t.py` has none.
#[test]
fn the_bytes_written_out_by_hand_open_as_the_small_graph() {
    let bytes = golden();

    let graph: Graph<'_, Head> = Graph::open(&bytes).unwrap();

    let files: Vec<_> = graph.files().collect();
    let [a, b, t] = files[..] else {
        panic!("the graph holds {} files", files.len())
    };
    let paths: Vec<_> = files.iter().map(|file| graph.path(*file)).collect();
    let kinds: Vec<_> = files.iter().map(|file| graph.kind(*file)).collect();
    assert_eq!(paths, [Some("a.py"), Some("b.py"), Some("t.py")]);
    assert_eq!(
        kinds,
        [Some(Kind::Source), Some(Kind::Source), Some(Kind::Test)]
    );
    let labels: Vec<_> = graph.mechanisms().map(|id| graph.label(id)).collect();
    assert_eq!(labels, [Some("import statement"), Some("parent package")]);
    let statement = graph.mechanism("import statement").unwrap();
    let package = graph.mechanism("parent package").unwrap();
    let edge = |from, to, certainty, loads, mechanism| Edge {
        from,
        to,
        certainty,
        loads,
        mechanism,
    };
    let first = edge(a, b, Certainty::Certain, Loads::AtImport, statement);
    let second = edge(a, b, Certainty::Possible, Loads::Later, package);
    let third = edge(t, a, Certainty::Certain, Loads::ForTypes, statement);
    let fourth = edge(t, b, Certainty::Possible, Loads::AtImport, statement);
    assert_eq!(graph.edges_from(a).collect::<Vec<_>>(), [first, second]);
    assert_eq!(graph.edges_from(b).collect::<Vec<_>>(), []);
    assert_eq!(graph.edges_from(t).collect::<Vec<_>>(), [third, fourth]);
    assert_eq!(
        graph.edges_to(b).collect::<Vec<_>>(),
        [first, second, fourth]
    );
    let units: Vec<_> = graph.units().collect();
    let names: Vec<_> = units.iter().map(|unit| graph.unit_name(*unit)).collect();
    assert_eq!(names, [Some("lib"), Some("old")]);
    assert_eq!(graph.unit_files(units[0]).collect::<Vec<_>>(), [a, b]);
    assert_eq!(graph.unit_files(units[1]).collect::<Vec<_>>(), []);
    assert_eq!(graph.unit_of(t), None);
    let modules: Vec<_> = files.iter().map(|file| graph.module(*file)).collect();
    assert_eq!(modules, [Some("a"), Some("pkg.b"), None]);
}

/// The table names the sections in one order, the sections of numbers first.
///
/// Scenario: the list of every section is read beside the order that the layout states, written out here.
///
/// Expected behavior:
/// - the list holds the 20 sections in the order written out, the 15 sections of numbers and then the 5 of bytes.
#[test]
fn the_table_names_the_sections_in_one_order_the_sections_of_numbers_first() {
    let listed = Section::ALL;

    assert_eq!(
        listed,
        [
            Section::PathOffsets,
            Section::OutOffsets,
            Section::OutTargets,
            Section::OutManners,
            Section::InOffsets,
            Section::InSources,
            Section::InManners,
            Section::LabelOffsets,
            Section::UnitNameOffsets,
            Section::UnitFileOffsets,
            Section::UnitFiles,
            Section::FileUnits,
            Section::ModuleNameOffsets,
            Section::ModuleFiles,
            Section::FileModules,
            Section::Kinds,
            Section::PathText,
            Section::LabelText,
            Section::UnitNameText,
            Section::ModuleNameText,
        ]
    );
}
