// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one small graph that the snapshot's tests share: its content as it is given to a builder, its 20 sections written out by hand, and a snapshot put together from sections with a writer of the tests' own.

use crate::{Builder, Certainty, Graph, Head, Kind, Loads, Section, Snapshot};

/// The number that stands for "none" in a section, written out.
pub(super) const NONE: u32 = 0xFFFF_FFFF;

/// Returns the small graph, frozen: three files, `a.py` and `b.py` source
/// files and `t.py` a test file; four edges of two mechanisms, every hop
/// word and both certainties; the unit `lib` of `a.py` and `b.py`, and the
/// unit `old` of no file; and the module names `a` and `pkg.b`. The content
/// is given out of its order, and one edge twice.
pub(super) fn frozen() -> Snapshot {
    let mut builder = Builder::default();
    builder.unit("old", &[]);
    builder.edge(
        "t.py",
        "b.py",
        Certainty::Possible,
        Loads::AtImport,
        "import statement",
    );
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::Later,
        "parent package",
    );
    builder.file("t.py", Kind::Test);
    builder.module("b.py", "pkg.b");
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::AtImport,
        "import statement",
    );
    builder.file("b.py", Kind::Source);
    builder.edge(
        "t.py",
        "a.py",
        Certainty::Certain,
        Loads::ForTypes,
        "import statement",
    );
    builder.unit("lib", &["b.py", "a.py"]);
    builder.file("a.py", Kind::Source);
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Certain,
        Loads::AtImport,
        "import statement",
    );
    builder.module("a.py", "a");
    builder.freeze().unwrap()
}

/// Returns `numbers` as a section of numbers of 4 bytes, the lowest byte
/// of each first.
pub(super) fn numbers(numbers: &[u32]) -> Vec<u8> {
    numbers
        .iter()
        .flat_map(|number| number.to_le_bytes())
        .collect()
}

/// The 20 sections of a snapshot, each as its bytes, in the table's order.
#[derive(Clone)]
pub(super) struct Parts(pub(super) Vec<Vec<u8>>);

impl Parts {
    /// Returns the sections of the snapshot `bytes`, each read where the
    /// table of 20 entries says that it lies.
    pub(super) fn of_snapshot(bytes: &[u8]) -> Self {
        let number = |at: usize| {
            let number = u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
            usize::try_from(number).unwrap()
        };
        let section = |entry: usize| {
            let (start, length) = (number(28 + 16 * entry), number(36 + 16 * entry));
            bytes[start..start + length].to_vec()
        };
        Self((0..20).map(section).collect())
    }

    /// Returns the bytes of `section`, to be changed.
    pub(super) fn of(&mut self, section: Section) -> &mut Vec<u8> {
        let at = Section::ALL
            .iter()
            .position(|listed| *listed == section)
            .unwrap();
        &mut self.0[at]
    }

    /// Sets the number at `at` of `section` to `number`.
    pub(super) fn set(&mut self, section: Section, at: usize, number: u32) {
        self.of(section)[at * 4..at * 4 + 4].copy_from_slice(&number.to_le_bytes());
    }

    /// Removes the last number of `section`.
    pub(super) fn pop(&mut self, section: Section) {
        let bytes = self.of(section);
        bytes.truncate(bytes.len() - 4);
    }

    /// Returns the snapshot of the sections: the signature, the major 1,
    /// the minor 0, the seal, the table and the sections, as the layout
    /// states them.
    pub(super) fn assembled(&self) -> Vec<u8> {
        let mut bytes = b"frozen graph\x01\x00\x00\x00\x00\x00\x00\x00".to_vec();
        bytes.extend([0; 8]);
        let mut start = 28 + 16 * self.0.len() as u64;
        for part in &self.0 {
            bytes.extend(start.to_le_bytes());
            bytes.extend((part.len() as u64).to_le_bytes());
            start += part.len() as u64;
        }
        bytes.extend(self.0.iter().flatten());
        resealed(bytes)
    }
}

/// Returns the sections of the small graph, written out by hand from the
/// layout: the files `a.py`, `b.py` and `t.py` are 0, 1 and 2; the labels
/// `import statement` and `parent package` 0 and 1; the units `lib` and
/// `old` 0 and 1; the module names `a` and `pkg.b` 0 and 1. An edge's
/// manner is four bytes, lowest first: 0 certain or 1 possible; 0 at
/// import, 1 later or 2 for types only; then its label in two.
pub(super) fn parts() -> Parts {
    Parts(vec![
        // The paths' offsets: three paths of four bytes each.
        numbers(&[0, 4, 8, 12]),
        // Where each file's edges start: two from `a.py`, none from `b.py`, two from `t.py`.
        numbers(&[0, 2, 2, 4]),
        // Each edge's target: `a.py` to `b.py` twice, `t.py` to `a.py` and to `b.py`.
        numbers(&[1, 1, 0, 1]),
        // Their manners: certain at import by label 0; possible later by label 1;
        // certain for types only by label 0; possible at import by label 0.
        numbers(&[0x0000_0000, 0x0001_0101, 0x0000_0200, 0x0000_0001]),
        // Where the edges to each file start: one to `a.py`, three to `b.py`, none to `t.py`.
        numbers(&[0, 1, 4, 4]),
        // Each one's source: `t.py`; then `a.py` twice and `t.py`.
        numbers(&[2, 0, 0, 2]),
        // Their manners, as above.
        numbers(&[0x0000_0200, 0x0000_0000, 0x0001_0101, 0x0000_0001]),
        // The labels' offsets: 16 bytes, then 14.
        numbers(&[0, 16, 30]),
        // The units' names' offsets: `lib`, `old`.
        numbers(&[0, 3, 6]),
        // Where each unit's files start: two in `lib`, none in `old`.
        numbers(&[0, 2, 2]),
        // The files of `lib`.
        numbers(&[0, 1]),
        // Each file's unit: `lib`, `lib`, none.
        numbers(&[0, 0, NONE]),
        // The module names' offsets: `a`, `pkg.b`.
        numbers(&[0, 1, 6]),
        // The file that each module name names.
        numbers(&[0, 1]),
        // Each file's module name: `a`, `pkg.b`, none.
        numbers(&[0, 1, NONE]),
        // The kinds: source, source, test.
        vec![0, 0, 1],
        b"a.pyb.pyt.py".to_vec(),
        b"import statementparent package".to_vec(),
        b"libold".to_vec(),
        b"apkg.b".to_vec(),
    ])
}

/// Returns `bytes` sealed again as the layout states: bytes 20 to 27 are
/// the seal of the 20 bytes before them and of every byte after them.
/// Bytes shorter than a header are returned as they are.
pub(super) fn resealed(mut bytes: Vec<u8>) -> Vec<u8> {
    if bytes.len() >= 28 {
        let seal = facts::seal(&[&bytes[..20], &bytes[28..]]);
        bytes[20..28].copy_from_slice(&seal);
    }
    bytes
}

/// Returns the content of `graph` given to a fresh builder and frozen: the
/// bytes that a freeze writes for what the graph's methods answer.
pub(super) fn frozen_again(graph: &Graph<'_, Head>) -> Vec<u8> {
    let mut builder = Builder::default();
    let path = |file| graph.path(file).unwrap();
    for file in graph.files() {
        builder.file(path(file), graph.kind(file).unwrap());
        if let Some(module) = graph.module(file) {
            builder.module(path(file), module);
        }
        for edge in graph.edges_from(file) {
            let label = graph.label(edge.mechanism).unwrap();
            builder.edge(
                path(edge.from),
                path(edge.to),
                edge.certainty,
                edge.loads,
                label,
            );
        }
    }
    for unit in graph.units() {
        let files: Vec<&str> = graph.unit_files(unit).map(path).collect();
        builder.unit(graph.unit_name(unit).unwrap(), &files);
    }
    builder.freeze().unwrap().into_bytes()
}
