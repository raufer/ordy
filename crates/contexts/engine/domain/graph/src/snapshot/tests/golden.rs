// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bytes of one small graph, written out by hand from the layout: the header, each entry of the table and each section. The seal is what another implementation of SHA-256, Python's `hashlib`, gives for the bytes written out here.

use super::sample::{frozen, parts};
use crate::line::numbered as line;
use crate::{Certainty, Edge, Given, Graph, Head, Kind, Loads, Section};

/// The seal of the small graph's snapshot.
const SEAL: [u8; 8] = [0x12, 0x58, 0x8a, 0x01, 0x1c, 0x5c, 0xd7, 0xf8];

/// Where each section of the small graph starts and how many bytes it
/// holds, in the table's order: the first starts where the 28 bytes of the
/// header and the 32 entries of 16 bytes end, at 540, and each next one
/// where the one before it ends.
const TABLE: [(u64, u64); 32] = [
    (540, 16),
    (556, 16),
    (572, 16),
    (588, 16),
    (604, 16),
    (620, 16),
    (636, 16),
    (652, 16),
    (668, 12),
    (680, 12),
    (692, 12),
    (704, 8),
    (712, 12),
    (724, 16),
    (740, 12),
    (752, 12),
    (764, 12),
    (776, 16),
    (792, 12),
    (804, 12),
    (816, 16),
    (832, 12),
    (844, 8),
    (852, 3),
    (855, 3),
    (858, 2),
    (860, 12),
    (872, 30),
    (902, 6),
    (908, 9),
    (917, 11),
    (928, 16),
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
/// Scenario: the small graph of three files, four edges, two units, three dotted names that give something, two of them module names, three edges into two external packages and two missing imports, each with the line that it is given on or with none, is given to a builder out of its order, with one edge given as possible on one line and as certain on another, and frozen; the 944 bytes expected are the header, the table and the 32 sections written out in this file and in `sample.rs`.
///
/// Expected behavior:
/// - the snapshot is 944 bytes;
/// - its bytes are exactly the bytes written out;
/// - the first entry of the table, at byte 28, is the numbers 540 and 16 in eight bytes each, the lowest byte first;
/// - the first section, at byte 540, is the numbers 0, 4, 8 and 12 in four bytes each, the lowest byte first;
/// - the sections put together by the tests' own writer are the same bytes, seal included.
#[test]
fn a_freeze_writes_the_small_graph_as_the_bytes_written_out_by_hand() {
    let expected = golden();

    let snapshot = frozen();

    assert_eq!(snapshot.as_bytes().len(), 944);
    assert_eq!(snapshot.as_bytes(), expected);
    assert_eq!(
        snapshot.as_bytes()[28..44],
        [0x1c, 0x02, 0, 0, 0, 0, 0, 0, 0x10, 0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        snapshot.as_bytes()[540..556],
        [0, 0, 0, 0, 4, 0, 0, 0, 8, 0, 0, 0, 12, 0, 0, 0]
    );
    assert_eq!(parts().assembled(), expected);
}

/// The bytes written out by hand open as the small graph.
///
/// Scenario: the 944 bytes written out are opened as a graph of the head, and each of its lists is read.
///
/// Expected behavior:
/// - the files are `a.py`, `b.py` and `t.py`, of the kinds source, source and test;
/// - the labels are `import statement` and `parent package`;
/// - the edges from `a.py` are a certain one at import by `import statement` and a possible one later by `parent package`, both to `b.py`; none goes from `b.py`; those from `t.py` are a certain one for types only to `a.py` and a possible one at import to `b.py`;
/// - the edges to `b.py` are the two from `a.py`, then the one from `t.py`;
/// - the units are `lib`, of `a.py` and `b.py`, and `old`, of no file; `t.py` is in no unit;
/// - the module names are `a` for `a.py` and `pkg.b` for `b.py`, and `t.py` has none;
/// - the dotted names that give something are `a`, which gives `a.py`, `pkg`, which gives a package with no file, and `pkg.b`, which gives `b.py`;
/// - the external packages are `httpx` and `pytest`: an edge goes into `httpx` from `a.py` at import, and from `t.py` into `httpx` later and into `pytest` at import;
/// - the missing imports are two, both of `a.py` and of `pkg.gone`: at import, then later.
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
        mechanism,
        loads,
        certainty,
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
    let given: Vec<_> = graph.given().collect();
    assert_eq!(
        given,
        [
            ("a", Given::File(a)),
            ("pkg", Given::Package),
            ("pkg.b", Given::File(b))
        ]
    );
    let roots: Vec<_> = graph.externals().map(|id| graph.import_root(id)).collect();
    assert_eq!(roots, [Some("httpx"), Some("pytest")]);
    let entering = |file| -> Vec<_> {
        let edges = graph.externals_from(file);
        edges
            .map(|edge| (graph.import_root(edge.package).unwrap(), edge.loads))
            .collect()
    };
    assert_eq!(entering(a), [("httpx", Loads::AtImport)]);
    assert_eq!(entering(b), []);
    assert_eq!(
        entering(t),
        [("httpx", Loads::Later), ("pytest", Loads::AtImport)]
    );
    let missing: Vec<_> = graph
        .missing_from(a)
        .map(|missing| (missing.name, missing.loads))
        .collect();
    assert_eq!(
        missing,
        [("pkg.gone", Loads::AtImport), ("pkg.gone", Loads::Later)]
    );
    assert_eq!(
        (graph.missing_count(), graph.missing_from(t).count()),
        (2, 0)
    );
}

/// The bytes written out by hand open with the line that each edge, each edge into an external package and each missing import keeps.
///
/// Scenario: the 944 bytes written out are opened as a graph of the head, and each edge that goes from a file, each edge into an external package and each missing import is asked its line, file by file.
///
/// Expected behavior:
/// - the four edges keep the lines 9, 4, none and 7: the first is the line on which the edge was given as certain, and not 2, on which it was given as possible;
/// - the three edges into external packages keep the lines 3, 6, the lesser of the two given, and none;
/// - the two missing imports keep line 5 and none.
#[test]
fn the_bytes_written_out_by_hand_open_with_the_line_that_each_edge_keeps() {
    let bytes = golden();

    let graph: Graph<'_, Head> = Graph::open(&bytes).unwrap();

    let files = || graph.files();
    let edges: Vec<_> = files()
        .flat_map(|file| graph.edges_from(file))
        .map(|edge| graph.line(edge))
        .collect();
    let entering: Vec<_> = files()
        .flat_map(|file| graph.externals_from(file))
        .map(|edge| graph.external_line(edge))
        .collect();
    let missing: Vec<_> = files()
        .flat_map(|file| graph.missing_from(file))
        .map(|import| graph.missing_line(import))
        .collect();
    assert_eq!(edges, [line(9), line(4), None, line(7)]);
    assert_eq!(entering, [line(3), line(6), None]);
    assert_eq!(missing, [line(5), None]);
}

/// The table names the sections in one order, the sections of numbers first.
///
/// Scenario: the list of every section is read beside the order that the layout states, written out here.
///
/// Expected behavior:
/// - the list holds the 32 sections in the order written out, the 23 sections of numbers and then the 9 of bytes.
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
            Section::OutLines,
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
            Section::ExternalNameOffsets,
            Section::ExternalOffsets,
            Section::ExternalTargets,
            Section::ExternalLines,
            Section::MissingOffsets,
            Section::MissingNameOffsets,
            Section::MissingLines,
            Section::Kinds,
            Section::ExternalLoads,
            Section::MissingLoads,
            Section::PathText,
            Section::LabelText,
            Section::UnitNameText,
            Section::ModuleNameText,
            Section::ExternalNameText,
            Section::MissingNameText,
        ]
    );
}
