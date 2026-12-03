// SPDX-License-Identifier: MIT OR Apache-2.0
//! The most labels that a snapshot holds: as many as the two bytes of an edge's mechanism tell apart, each the mechanism of an edge.

use super::sample::Parts;
use crate::Section::{LabelOffsets, LabelText};
use crate::{Builder, Certainty, Fault, Graph, Head, Kind, Loads, OpenError, Snapshot};

/// A snapshot of 65,536 labels opens, and one of 65,537, the last the mechanism of no edge, is refused.
///
/// Scenario: a graph of one file and 65,536 edges from it to itself, each by a label of its own of five digits, `00000` to `65535`, is frozen, and its bytes are opened. Its sections are then read from its table; the label `65536` is added after its last label, with the offset where it ends, 5 bytes on; and the sections are put together and sealed again. No edge is known by that label, since an edge's mechanism is two bytes.
///
/// Expected behavior:
/// - the snapshot of 65,536 labels opens, as a graph of 65,536 mechanisms;
/// - the snapshot of 65,537 labels is refused as `Unused`, at the labels' offsets.
#[test]
fn a_snapshot_of_65_536_labels_opens_and_one_of_65_537_is_refused_for_its_unused_label() {
    let mut builder = Builder::default();
    builder.file("a.py", Kind::Source);
    for label in 0..65_536 {
        let label = format!("{label:05}");
        builder.edge(
            "a.py",
            "a.py",
            Certainty::Certain,
            Loads::AtImport,
            &label,
            None,
        );
    }
    let whole = builder.freeze().unwrap().into_bytes();
    let mut parts = Parts::of_snapshot(&whole);
    parts.of(LabelText).extend(b"65536");
    parts
        .of(LabelOffsets)
        .extend((5 * 65_537_u32).to_le_bytes());

    let opened =
        Snapshot::open(whole).map(|snapshot| Graph::<Head>::of(&snapshot).mechanisms().len());
    let one_more = Snapshot::open(parts.assembled()).map(|_| ());

    assert_eq!(opened, Ok(65_536));
    let refused = OpenError::Malformed {
        section: LabelOffsets,
        fault: Fault::Unused,
    };
    assert_eq!(one_more, Err(refused));
}
