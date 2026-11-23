// SPDX-License-Identifier: MIT OR Apache-2.0
//! The order in which the sections of a snapshot are held, through its last step.

use super::planted::Change::{self, Byte, Pop, Set};
use super::planted::opened;
use crate::Section::{
    ExternalLoads, ExternalNameOffsets, ExternalTargets, FileModules, FileUnits, InManners,
    InSources, Kinds, LabelOffsets, MissingLoads, ModuleFiles, ModuleNameText, OutManners,
    OutTargets, UnitNameOffsets, UnitNameText,
};
use crate::{Fault, OpenError, Section};

/// The sections are held in one order, through its last step.
///
/// Scenario: the members are 14 snapshots of the small graph, each sealed again. The first holds one fault for each of the 14 steps of the order: a count, offsets, a text out of its order, a kind, an edge from a file, an edge to a file, the two directions, a label of no edge, a file's unit, a dotted name with an empty part, what a dotted name gives, a file's module name, an external package of no edge, and a missing import's hop word. Each next one holds one fault fewer, the fault that the one before it was refused for.
///
/// Expected behavior:
/// - the 14 snapshots are refused, in turn, as `Miscounted` at the files' units, `Offsets` at the units' names' offsets, `Unsorted` at the units' names, `Unknown` at the kinds, `OutOfRange` at the targets, `OutOfRange` at the sources, `Unmirrored` at the sources, `Unused` at the labels' offsets, `Unpaired` at the files' units, `EmptyPart` at the dotted names, `OutOfRange` at what the dotted names give, `Unpaired` at the files' module names, `Unused` at the import roots' offsets, and `Unknown` at the missing imports' hop words.
#[test]
fn the_sections_are_held_in_one_order_through_its_last_step() {
    let steps: [(&[Change], Section, Fault); 14] = [
        (&[Pop(FileUnits)], FileUnits, Fault::Miscounted),
        (
            &[Set(UnitNameOffsets, 2, 5)],
            UnitNameOffsets,
            Fault::Offsets,
        ),
        (
            &[Byte(UnitNameText, 0, b'p')],
            UnitNameText,
            Fault::Unsorted,
        ),
        (&[Byte(Kinds, 0, 2)], Kinds, Fault::Unknown),
        (&[Set(OutTargets, 0, 3)], OutTargets, Fault::OutOfRange),
        (&[Set(InSources, 0, 3)], InSources, Fault::OutOfRange),
        (
            &[Set(InManners, 1, 0x0000_0001)],
            InSources,
            Fault::Unmirrored,
        ),
        (
            &[
                Set(OutManners, 1, 0x0000_0101),
                Set(InManners, 2, 0x0000_0101),
            ],
            LabelOffsets,
            Fault::Unused,
        ),
        (&[Set(FileUnits, 0, 1)], FileUnits, Fault::Unpaired),
        (
            &[Byte(ModuleNameText, 8, b'.')],
            ModuleNameText,
            Fault::EmptyPart,
        ),
        (&[Set(ModuleFiles, 0, 3)], ModuleFiles, Fault::OutOfRange),
        (&[Set(FileModules, 2, 0)], FileModules, Fault::Unpaired),
        (
            &[Set(ExternalTargets, 2, 0), Byte(ExternalLoads, 2, 2)],
            ExternalNameOffsets,
            Fault::Unused,
        ),
        (&[Byte(MissingLoads, 0, 3)], MissingLoads, Fault::Unknown),
    ];

    for (first, (_, section, fault)) in steps.iter().enumerate() {
        let changes: Vec<Change> = steps[first..]
            .iter()
            .flat_map(|(changes, _, _)| changes.iter().copied())
            .collect();
        let refused = OpenError::Malformed {
            section: *section,
            fault: *fault,
        };
        assert_eq!(opened(&changes), Err(refused), "from step {first}");
    }
}
