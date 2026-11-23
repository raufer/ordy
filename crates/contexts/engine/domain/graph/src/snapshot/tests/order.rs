// SPDX-License-Identifier: MIT OR Apache-2.0
//! The order in which the sections of a snapshot are held, through its last step.

use super::planted::Change::{self, Byte, Pop, Set};
use super::planted::opened;
use crate::Section::{
    FileModules, FileUnits, InManners, InSources, Kinds, LabelOffsets, ModuleNameOffsets,
    ModuleNameText, OutManners, OutTargets,
};
use crate::{Fault, OpenError, Section};

/// The sections are held in one order, through its last step.
///
/// Scenario: the members are 11 snapshots of the small graph, each sealed again. The first holds one fault for each of the 11 steps of the order: a count, offsets, a text out of its order, a module name with an empty part, a kind, an edge from a file, an edge to a file, the two directions, a label of no edge, a file's unit, and a file's module name. Each next one holds one fault fewer, the fault that the one before it was refused for.
///
/// Expected behavior:
/// - the 11 snapshots are refused, in turn, as `Miscounted` at the files' module names, `Offsets` at the module names' offsets, `Unsorted` at the module names, `EmptyPart` at the module names, `Unknown` at the kinds, `OutOfRange` at the targets, `OutOfRange` at the sources, `Unmirrored` at the sources, `Unused` at the labels' offsets, `Unpaired` at the files' units, and `Unpaired` at the files' module names.
#[test]
fn the_sections_are_held_in_one_order_through_its_last_step() {
    let steps: [(&[Change], Section, Fault); 11] = [
        (&[Pop(FileModules)], FileModules, Fault::Miscounted),
        (
            &[Set(ModuleNameOffsets, 2, 5)],
            ModuleNameOffsets,
            Fault::Offsets,
        ),
        (
            &[Byte(ModuleNameText, 0, b'q')],
            ModuleNameText,
            Fault::Unsorted,
        ),
        (
            &[Byte(ModuleNameText, 5, b'.')],
            ModuleNameText,
            Fault::EmptyPart,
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
        (&[Set(FileModules, 0, 1)], FileModules, Fault::Unpaired),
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
