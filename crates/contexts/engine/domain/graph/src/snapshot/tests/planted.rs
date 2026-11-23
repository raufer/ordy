// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each fault that a section can hold, planted in the small graph's snapshot and sealed again, so that the check behind the seal is the one that refuses it.

use super::sample::{Parts, parts};
use crate::Section::{
    FileModules, FileUnits, InManners, InOffsets, InSources, Kinds, LabelOffsets, LabelText,
    ModuleFiles, ModuleNameOffsets, ModuleNameText, OutManners, OutOffsets, OutTargets,
    PathOffsets, PathText, UnitFileOffsets, UnitFiles, UnitNameOffsets, UnitNameText,
};
use crate::{Fault, Graph, Head, OpenError, Section};
use Change::{Byte, Clear, Cut, Pop, Set};

/// One change of the small graph's sections.
#[derive(Clone, Copy)]
enum Change {
    /// The number at a place of a section of numbers is set.
    Set(Section, usize, u32),
    /// The byte at a place of a section is set.
    Byte(Section, usize, u8),
    /// The last number of a section is removed.
    Pop(Section),
    /// A section is cut to a number of bytes.
    Cut(Section, usize),
    /// A section is left empty.
    Clear(Section),
}

/// A planted fault: what it is, the changes that plant it in the small
/// graph's sections, and the section that the reader names.
type Planted = (&'static str, &'static [Change], Section);

/// Returns what opening the small graph's sections says after `changes`
/// were made to them and they were put together and sealed.
fn opened(changes: &[Change]) -> Result<(), OpenError> {
    let mut parts: Parts = parts();
    for change in changes {
        match *change {
            Set(section, at, number) => parts.set(section, at, number),
            Byte(section, at, byte) => parts.of(section)[at] = byte,
            Pop(section) => parts.pop(section),
            Cut(section, length) => parts.of(section).truncate(length),
            Clear(section) => parts.of(section).clear(),
        }
    }
    Graph::<Head>::open(&parts.assembled()).map(|_| ())
}

/// Asserts that the small graph opens as it is, and that each planted
/// fault is refused as `fault`, at its section.
fn assert_each_is_refused(fault: Fault, planted: &[Planted]) {
    assert_eq!(opened(&[]), Ok(()));
    for (what, changes, section) in planted {
        let section = *section;
        let refused = OpenError::Malformed { section, fault };
        assert_eq!(opened(changes), Err(refused), "{what}");
    }
}

/// A section that holds another count than those beside it is refused as miscounted.
///
/// Scenario: the members are 15 changes of the small graph's sections, each one number or one byte removed, or a section of offsets left empty, each sealed again: one for each section whose count is held to the files', the edges', the units' or the module names'.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Miscounted`, at the section that it shortened, or, for a kind or a target removed, at the first section that is held to that count.
#[test]
fn a_section_that_holds_another_count_than_those_beside_it_is_refused_as_miscounted() {
    let planted: [Planted; 15] = [
        ("one path's offset fewer", &[Pop(PathOffsets)], PathOffsets),
        ("one file's edges fewer", &[Pop(OutOffsets)], OutOffsets),
        ("one edge's manner fewer", &[Pop(OutManners)], OutManners),
        ("one file's edges to it fewer", &[Pop(InOffsets)], InOffsets),
        ("one source fewer", &[Pop(InSources)], InSources),
        ("one manner to a file fewer", &[Pop(InManners)], InManners),
        (
            "one unit's files fewer",
            &[Pop(UnitFileOffsets)],
            UnitFileOffsets,
        ),
        ("one file's unit fewer", &[Pop(FileUnits)], FileUnits),
        (
            "one module name's file fewer",
            &[Pop(ModuleFiles)],
            ModuleFiles,
        ),
        (
            "one file's module name fewer",
            &[Pop(FileModules)],
            FileModules,
        ),
        ("no label's offset", &[Clear(LabelOffsets)], LabelOffsets),
        (
            "no unit name's offset",
            &[Clear(UnitNameOffsets)],
            UnitNameOffsets,
        ),
        (
            "no module name's offset",
            &[Clear(ModuleNameOffsets)],
            ModuleNameOffsets,
        ),
        ("one kind fewer", &[Cut(Kinds, 2)], PathOffsets),
        ("one target fewer", &[Pop(OutTargets)], OutManners),
    ];

    assert_each_is_refused(Fault::Miscounted, &planted);
}

/// Offsets that do not start at 0, that fall, or that end elsewhere than their items are refused.
///
/// Scenario: the members are 9 changes of one number of a section of offsets of the small graph, each sealed again: the paths' offsets made to start at 1, to fall, and to end one byte early; and the last number of each of the other six sections of offsets made one less than where its items end.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Offsets`, at the section that it changed.
#[test]
fn offsets_that_do_not_start_at_0_that_fall_or_that_end_elsewhere_are_refused() {
    let planted: [Planted; 9] = [
        (
            "the paths' start at 1",
            &[Set(PathOffsets, 0, 1)],
            PathOffsets,
        ),
        ("the paths' fall", &[Set(PathOffsets, 1, 9)], PathOffsets),
        (
            "the paths' end early",
            &[Set(PathOffsets, 3, 11)],
            PathOffsets,
        ),
        ("the edges' end early", &[Set(OutOffsets, 3, 3)], OutOffsets),
        (
            "the edges' to a file end early",
            &[Set(InOffsets, 3, 3)],
            InOffsets,
        ),
        (
            "the labels' end early",
            &[Set(LabelOffsets, 2, 29)],
            LabelOffsets,
        ),
        (
            "the unit names' end early",
            &[Set(UnitNameOffsets, 2, 5)],
            UnitNameOffsets,
        ),
        (
            "the units' files' end early",
            &[Set(UnitFileOffsets, 2, 1)],
            UnitFileOffsets,
        ),
        (
            "the module names' end early",
            &[Set(ModuleNameOffsets, 2, 5)],
            ModuleNameOffsets,
        ),
    ];

    assert_each_is_refused(Fault::Offsets, &planted);
}

/// A text that is not UTF-8 is refused.
///
/// Scenario: the members are 4 changes of the small graph, each sealed again: the first byte of the paths, of the labels, of the units' names and of the module names made `ff`, a byte that no UTF-8 text holds.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `NotUtf8`, at the section of the texts that it changed.
#[test]
fn a_text_that_is_not_utf_8_is_refused() {
    let planted: [Planted; 4] = [
        ("a path", &[Byte(PathText, 0, 0xFF)], PathText),
        ("a label", &[Byte(LabelText, 0, 0xFF)], LabelText),
        (
            "a unit's name",
            &[Byte(UnitNameText, 0, 0xFF)],
            UnitNameText,
        ),
        (
            "a module name",
            &[Byte(ModuleNameText, 0, 0xFF)],
            ModuleNameText,
        ),
    ];

    assert_each_is_refused(Fault::NotUtf8, &planted);
}

/// A text out of its order, or there twice, is refused.
///
/// Scenario: the members are 5 changes of one letter of the small graph, each sealed again: the first letter of the first path, label, unit's name and module name made one that puts it after the second; and the second path, `b.py`, made `a.py`, the first one again.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Unsorted`, at the section of the texts that it changed.
#[test]
fn a_text_out_of_its_order_or_there_twice_is_refused() {
    let planted: [Planted; 5] = [
        (
            "the paths `c.py`, `b.py`",
            &[Byte(PathText, 0, b'c')],
            PathText,
        ),
        (
            "the path `a.py` twice",
            &[Byte(PathText, 4, b'a')],
            PathText,
        ),
        (
            "a label that opens with `q`",
            &[Byte(LabelText, 0, b'q')],
            LabelText,
        ),
        (
            "the units `pib`, `old`",
            &[Byte(UnitNameText, 0, b'p')],
            UnitNameText,
        ),
        (
            "the names `q`, `pkg.b`",
            &[Byte(ModuleNameText, 0, b'q')],
            ModuleNameText,
        ),
    ];

    assert_each_is_refused(Fault::Unsorted, &planted);
}

/// A byte that stands for no kind, no certainty or no hop word is refused.
///
/// Scenario: the members are 5 changes of the small graph, each sealed again: the kind of the first file made 2, the first byte that stands for no kind; and, in each direction of the edges, the manner of the first edge given a certainty of 2, and a hop word of 3, the first bytes that stand for none.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Unknown`, at the kinds or at the section of the manners that it changed.
#[test]
fn a_byte_that_stands_for_no_kind_no_certainty_or_no_hop_word_is_refused() {
    let planted: [Planted; 5] = [
        ("a kind of 2", &[Byte(Kinds, 0, 2)], Kinds),
        (
            "a certainty of 2",
            &[Set(OutManners, 0, 0x0000_0002)],
            OutManners,
        ),
        (
            "a hop word of 3",
            &[Set(OutManners, 0, 0x0000_0300)],
            OutManners,
        ),
        (
            "a certainty of 2 to a file",
            &[Set(InManners, 0, 0x0000_0002)],
            InManners,
        ),
        (
            "a hop word of 3 to a file",
            &[Set(InManners, 0, 0x0000_0300)],
            InManners,
        ),
    ];

    assert_each_is_refused(Fault::Unknown, &planted);
}

/// A number that names no file or no label is refused as out of range.
///
/// Scenario: the members are 6 changes of one number of the small graph, of 3 files and 2 labels, each sealed again: a target, a source, a unit's file and a module name's file made 3, the first number past the files; and the manner of the first edge, in each direction, given the mechanism 2, the first past the labels.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `OutOfRange`, at the section that it changed.
#[test]
fn a_number_that_names_no_file_or_no_label_is_refused_as_out_of_range() {
    let planted: [Planted; 6] = [
        ("a target of 3", &[Set(OutTargets, 0, 3)], OutTargets),
        (
            "a mechanism of 2",
            &[Set(OutManners, 0, 0x0002_0000)],
            OutManners,
        ),
        ("a source of 3", &[Set(InSources, 0, 3)], InSources),
        (
            "a mechanism of 2 to a file",
            &[Set(InManners, 0, 0x0002_0000)],
            InManners,
        ),
        ("a unit's file of 3", &[Set(UnitFiles, 0, 3)], UnitFiles),
        (
            "a module name's file of 3",
            &[Set(ModuleFiles, 0, 3)],
            ModuleFiles,
        ),
    ];

    assert_each_is_refused(Fault::OutOfRange, &planted);
}

/// Edges at a file, or files of a unit, that are out of their order or there twice are refused.
///
/// Scenario: the members are 8 changes of the small graph, each sealed again. Of the edges from a file: the second edge of `a.py` given what tells the first apart, with another certainty; the first given a later mechanism than the second; and the targets of `t.py` made to fall. Of the edges to a file: the second edge to `b.py` given what tells the first apart; the last source of `b.py` made to fall, and its second. Of the unit `lib`: its two files swapped, and its second file made its first again.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Unsorted`, at the targets, at the sources or at the units' files.
#[test]
fn edges_or_files_of_a_unit_out_of_their_order_or_there_twice_are_refused() {
    let planted: [Planted; 8] = [
        (
            "an edge from a file twice",
            &[Set(OutManners, 1, 0x0000_0001)],
            OutTargets,
        ),
        (
            "the manners to one target falling",
            &[Set(OutManners, 0, 0x0001_0200)],
            OutTargets,
        ),
        (
            "the targets of a file falling",
            &[Set(OutTargets, 2, 2)],
            OutTargets,
        ),
        (
            "an edge to a file twice",
            &[Set(InManners, 2, 0x0000_0001)],
            InSources,
        ),
        (
            "the sources of a file falling",
            &[Set(InSources, 3, 0)],
            InSources,
        ),
        (
            "its first two sources falling",
            &[Set(InSources, 1, 1)],
            InSources,
        ),
        (
            "a unit's files falling",
            &[Set(UnitFiles, 0, 1), Set(UnitFiles, 1, 0)],
            UnitFiles,
        ),
        ("a unit's file twice", &[Set(UnitFiles, 1, 0)], UnitFiles),
    ];

    assert_each_is_refused(Fault::Unsorted, &planted);
}

/// An edge that one direction holds and the other does not is refused as unmirrored.
///
/// Scenario: the members are 3 changes of the edges that go to a file in the small graph, each in its order still and sealed again: the certain edge to `b.py` made possible; the edge to `a.py` given the source `b.py`; and the edge from `t.py` to `b.py` given the mechanism of label 1.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Unmirrored`, at the sources.
#[test]
fn an_edge_that_one_direction_holds_and_the_other_does_not_is_refused_as_unmirrored() {
    let planted: [Planted; 3] = [
        (
            "certain from, possible to",
            &[Set(InManners, 1, 0x0000_0001)],
            InSources,
        ),
        (
            "to `a.py` from another source",
            &[Set(InSources, 0, 1)],
            InSources,
        ),
        (
            "to `b.py` by another mechanism",
            &[Set(InManners, 3, 0x0001_0001)],
            InSources,
        ),
    ];

    assert_each_is_refused(Fault::Unmirrored, &planted);
}

/// A label that is the mechanism of no edge is refused as unused.
///
/// Scenario: the one edge of the small graph that is known by the label 1 is given the label 0 in both directions, so that both directions agree and stand in their order, and the snapshot is sealed again.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - the change is refused as `Unused`, at the labels' offsets.
#[test]
fn a_label_that_is_the_mechanism_of_no_edge_is_refused_as_unused() {
    let both = &[
        Set(OutManners, 1, 0x0000_0101),
        Set(InManners, 2, 0x0000_0101),
    ];
    let planted: [Planted; 1] = [("no edge by the label 1", both, LabelOffsets)];

    assert_each_is_refused(Fault::Unused, &planted);
}

/// A file and its unit, or a file and its module name, that do not agree are refused as unpaired.
///
/// Scenario: the members are 4 changes of one number of the small graph, each sealed again: `a.py`, which the unit `lib` lists, made to name the unit `old`; `t.py`, which no unit lists, made to name `old`; `a.py`, which the module name `a` names, made to name `pkg.b`; and `t.py`, which no module name names, made to name `a`.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Unpaired`, at the files' units or at the files' module names.
#[test]
fn a_file_and_its_unit_or_its_module_name_that_do_not_agree_are_refused_as_unpaired() {
    let planted: [Planted; 4] = [
        (
            "a file of `lib` that names `old`",
            &[Set(FileUnits, 0, 1)],
            FileUnits,
        ),
        (
            "a file of no unit that names `old`",
            &[Set(FileUnits, 2, 1)],
            FileUnits,
        ),
        (
            "a file named `a` that names `pkg.b`",
            &[Set(FileModules, 0, 1)],
            FileModules,
        ),
        (
            "a file of no name that names `a`",
            &[Set(FileModules, 2, 0)],
            FileModules,
        ),
    ];

    assert_each_is_refused(Fault::Unpaired, &planted);
}

/// The sections are held in one order, through its last step.
///
/// Scenario: the members are 10 snapshots of the small graph, each sealed again. The first holds one fault for each of the 10 steps of the order: a count, offsets, a text out of its order, a kind, an edge from a file, an edge to a file, the two directions, a label of no edge, a file's unit, and a file's module name. Each next one holds one fault fewer, the fault that the one before it was refused for.
///
/// Expected behavior:
/// - the 10 snapshots are refused, in turn, as `Miscounted` at the files' module names, `Offsets` at the module names' offsets, `Unsorted` at the module names, `Unknown` at the kinds, `OutOfRange` at the targets, `OutOfRange` at the sources, `Unmirrored` at the sources, `Unused` at the labels' offsets, `Unpaired` at the files' units, and `Unpaired` at the files' module names.
#[test]
fn the_sections_are_held_in_one_order_through_its_last_step() {
    let steps: [(&[Change], Section, Fault); 10] = [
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
