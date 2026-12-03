// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each fault that a section can hold, planted in the small graph's snapshot and sealed again, so that the check behind the seal is the one that refuses it.

use super::sample::{Parts, parts};
use crate::Section::{
    FileModules, FileUnits, Kinds, LabelOffsets, LabelText, ModuleNameOffsets, ModuleNameText,
    PathOffsets, PathText, RowLines, RowManners, RowOffsets, RowTargets, TargetFiles,
    TargetOffsets, UnitFileOffsets, UnitFiles, UnitNameOffsets, UnitNameText,
};
use crate::{Fault, OpenError, Section, Snapshot};
use Change::{Byte, Clear, Cut, Pop, Push, Set};

/// One change of the small graph's sections.
#[derive(Clone, Copy)]
pub(super) enum Change {
    /// The number at a place of a section of numbers is set.
    Set(Section, usize, u32),
    /// The byte at a place of a section is set.
    Byte(Section, usize, u8),
    /// The last number of a section is removed.
    Pop(Section),
    /// A number is added after the last of a section.
    Push(Section, u32),
    /// A section is cut to a number of bytes.
    Cut(Section, usize),
    /// A section is left empty.
    Clear(Section),
}

/// A planted fault: what it is, the changes that plant it in the small
/// graph's sections, and the section that the reader names.
pub(super) type Planted = (&'static str, &'static [Change], Section);

/// Returns what opening the small graph's sections says after `changes`
/// were made to them and they were put together and sealed.
pub(super) fn opened(changes: &[Change]) -> Result<(), OpenError> {
    let mut parts: Parts = parts();
    for change in changes {
        match *change {
            Set(section, at, number) => parts.set(section, at, number),
            Byte(section, at, byte) => parts.of(section)[at] = byte,
            Pop(section) => parts.pop(section),
            Push(section, number) => parts.of(section).extend(number.to_le_bytes()),
            Cut(section, length) => parts.of(section).truncate(length),
            Clear(section) => parts.of(section).clear(),
        }
    }
    Snapshot::open(parts.assembled()).map(|_| ())
}

/// Asserts that the small graph opens as it is, and that each planted
/// fault is refused as `fault`, at its section.
pub(super) fn assert_each_is_refused(fault: Fault, planted: &[Planted]) {
    assert_eq!(opened(&[]), Ok(()));
    for (what, changes, section) in planted {
        let section = *section;
        let refused = OpenError::Malformed { section, fault };
        assert_eq!(opened(changes), Err(refused), "{what}");
    }
}

/// A section that holds another count than those beside it is refused as miscounted.
///
/// Scenario: the members are 12 changes of the small graph's sections, each one number or one byte removed, a section of offsets left empty, or, for the edge rows' lines, one number added, each sealed again: one for each section of the files, the edge rows, the target sets and the units whose count is held to the files', the edge rows', the target sets' or the units'.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Miscounted`, at the section that it shortened or lengthened, or, for a kind or an edge row's target removed, at the first section that is held to that count.
#[test]
fn a_section_that_holds_another_count_than_those_beside_it_is_refused_as_miscounted() {
    let planted: [Planted; 12] = [
        ("one path's offset fewer", &[Pop(PathOffsets)], PathOffsets),
        ("one file's rows fewer", &[Pop(RowOffsets)], RowOffsets),
        ("one row's manner fewer", &[Pop(RowManners)], RowManners),
        ("one row's line fewer", &[Pop(RowLines)], RowLines),
        ("one row's line more", &[Push(RowLines, 8)], RowLines),
        ("no set's offset", &[Clear(TargetOffsets)], TargetOffsets),
        (
            "one unit's files fewer",
            &[Pop(UnitFileOffsets)],
            UnitFileOffsets,
        ),
        ("one file's unit fewer", &[Pop(FileUnits)], FileUnits),
        ("no label's offset", &[Clear(LabelOffsets)], LabelOffsets),
        (
            "no unit name's offset",
            &[Clear(UnitNameOffsets)],
            UnitNameOffsets,
        ),
        ("one kind fewer", &[Cut(Kinds, 2)], PathOffsets),
        ("one row's target fewer", &[Pop(RowTargets)], RowManners),
    ];

    assert_each_is_refused(Fault::Miscounted, &planted);
}

/// Offsets that do not start at 0, that fall, or that end elsewhere than their items are refused.
///
/// Scenario: the members are 8 changes of one number of a section of offsets of the small graph, each sealed again: the paths' offsets made to start at 1, to fall, and to end one byte early; and the last number of each of five other sections of offsets, the edge rows', the target sets', the labels', the units' names' and the units' files', made one less than where its items end.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Offsets`, at the section that it changed.
#[test]
fn offsets_that_do_not_start_at_0_that_fall_or_that_end_elsewhere_are_refused() {
    let planted: [Planted; 8] = [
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
        ("the rows' end early", &[Set(RowOffsets, 3, 3)], RowOffsets),
        (
            "the sets' end early",
            &[Set(TargetOffsets, 1, 1)],
            TargetOffsets,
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
    ];

    assert_each_is_refused(Fault::Offsets, &planted);
}

/// A text that is not UTF-8 is refused.
///
/// Scenario: the members are 4 changes of the small graph, each sealed again: the first byte of the paths, of the labels, of the units' names and of the dotted names made `ff`, a byte that no UTF-8 text holds.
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
            "a dotted name",
            &[Byte(ModuleNameText, 0, 0xFF)],
            ModuleNameText,
        ),
    ];

    assert_each_is_refused(Fault::NotUtf8, &planted);
}

/// A text out of its order, or there twice, is refused.
///
/// Scenario: the members are 4 changes of one letter of the small graph, each sealed again: the first letter of the first path, label and unit's name made one that puts it after the second; and the second path, `b.py`, made `a.py`, the first one again.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Unsorted`, at the section of the texts that it changed.
#[test]
fn a_text_out_of_its_order_or_there_twice_is_refused() {
    let planted: [Planted; 4] = [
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
    ];

    assert_each_is_refused(Fault::Unsorted, &planted);
}

/// A byte that stands for no kind, no certainty or no hop word is refused.
///
/// Scenario: the members are 3 changes of the small graph, each sealed again: the kind of the first file made 2, the first byte that stands for no kind; and the manner of the first edge row given a certainty of 2, and a hop word of 3, the first bytes that stand for none.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Unknown`, at the kinds or at the edge rows' manners.
#[test]
fn a_byte_that_stands_for_no_kind_no_certainty_or_no_hop_word_is_refused() {
    let planted: [Planted; 3] = [
        ("a kind of 2", &[Byte(Kinds, 0, 2)], Kinds),
        (
            "a certainty of 2",
            &[Set(RowManners, 0, 0x0000_0002)],
            RowManners,
        ),
        (
            "a hop word of 3",
            &[Set(RowManners, 0, 0x0000_0300)],
            RowManners,
        ),
    ];

    assert_each_is_refused(Fault::Unknown, &planted);
}

/// A number that names no file, no target set or no label is refused as out of range.
///
/// Scenario: the members are 5 changes of one number of the small graph, of 3 files, 1 target set and 2 labels, each sealed again: a target set's file, the one file of the first edge row and a unit's file made 3, the first number past the files; the target set of the last edge row made 1, the first past the target sets; and the manner of the first edge row given the mechanism 2, the first past the labels.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `OutOfRange`, at the section that it changed.
#[test]
fn a_number_that_names_no_file_no_target_set_or_no_label_is_refused_as_out_of_range() {
    let planted: [Planted; 5] = [
        ("a set's file of 3", &[Set(TargetFiles, 1, 3)], TargetFiles),
        (
            "a row's one file of 3",
            &[Set(RowTargets, 0, 0x8000_0003)],
            RowTargets,
        ),
        ("a row's set of 1", &[Set(RowTargets, 3, 1)], RowTargets),
        (
            "a mechanism of 2",
            &[Set(RowManners, 0, 0x0002_0000)],
            RowManners,
        ),
        ("a unit's file of 3", &[Set(UnitFiles, 0, 3)], UnitFiles),
    ];

    assert_each_is_refused(Fault::OutOfRange, &planted);
}

/// The changes that give the small graph a second target set, of `b.py` and `t.py`, before its one target set of `a.py` and `b.py`, so that the target sets fall.
const SETS_FALLING: [Change; 5] = [
    Push(TargetOffsets, 4),
    Set(TargetFiles, 0, 1),
    Set(TargetFiles, 1, 2),
    Push(TargetFiles, 0),
    Push(TargetFiles, 1),
];

/// The changes that give the small graph its one target set, of `a.py` and `b.py`, twice.
const A_SET_TWICE: [Change; 3] = [
    Push(TargetOffsets, 4),
    Push(TargetFiles, 0),
    Push(TargetFiles, 1),
];

/// Edge rows, target sets, or files of a target set or of a unit, out of their order or there twice, are refused.
///
/// Scenario: the members are 9 changes of the small graph, each sealed again. Of the edge rows of a file: the two edge rows of `a.py` swapped, by their manner, so that they fall; the second edge row of `a.py` given the first's manner and line, so that one edge row stands twice; and the two edge rows of `t.py` swapped. Of the target sets: a second target set, of `b.py` and `t.py`, put before the one of `a.py` and `b.py`, so that the target sets fall; and the one target set put after itself again. Of the target set's files: its two files swapped, and its second file made its first again. Of the unit `lib`: its two files swapped, and its second file made its first again.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Unsorted`, at the edge rows' manners, at the target sets' offsets, at the target sets' files or at the units' files.
#[test]
fn edge_rows_target_sets_or_files_out_of_their_order_or_there_twice_are_refused() {
    let planted: [Planted; 9] = [
        (
            "the rows of `a.py` falling",
            &[Set(RowManners, 0, 0x0001_0101), Set(RowManners, 1, 0)],
            RowManners,
        ),
        (
            "a row of `a.py` twice",
            &[Set(RowManners, 1, 0), Set(RowLines, 1, 9)],
            RowManners,
        ),
        (
            "the rows of `t.py` falling",
            &[
                Set(RowManners, 2, 0x0000_0200),
                Set(RowManners, 3, 0x0000_0001),
            ],
            RowManners,
        ),
        ("the sets falling", &SETS_FALLING, TargetOffsets),
        ("a set twice", &A_SET_TWICE, TargetOffsets),
        (
            "a set's files falling",
            &[Set(TargetFiles, 0, 1), Set(TargetFiles, 1, 0)],
            TargetFiles,
        ),
        ("a set's file twice", &[Set(TargetFiles, 1, 0)], TargetFiles),
        (
            "a unit's files falling",
            &[Set(UnitFiles, 0, 1), Set(UnitFiles, 1, 0)],
            UnitFiles,
        ),
        ("a unit's file twice", &[Set(UnitFiles, 1, 0)], UnitFiles),
    ];

    assert_each_is_refused(Fault::Unsorted, &planted);
}

/// A target set of no file is refused as empty, and one of one file as alone.
///
/// Scenario: the one target set of the small graph, of `a.py` and `b.py`, is made two, each sealed again: one that ends where it starts, so that it holds no file and the second holds both; and one of `a.py` alone, the second of `b.py` alone.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - the first change is refused as `Empty` and the second as `Alone`, each at the target sets' offsets: an edge row into one file holds the file itself.
#[test]
fn a_target_set_of_no_file_is_refused_as_empty_and_one_of_one_file_as_alone() {
    let empty: [Planted; 1] = [(
        "a set of no file",
        &[Set(TargetOffsets, 1, 0), Push(TargetOffsets, 2)],
        TargetOffsets,
    )];
    let alone: [Planted; 1] = [(
        "a set of one file",
        &[Set(TargetOffsets, 1, 1), Push(TargetOffsets, 2)],
        TargetOffsets,
    )];

    assert_each_is_refused(Fault::Empty, &empty);
    assert_each_is_refused(Fault::Alone, &alone);
}

/// An edge that one file's edge rows of one mechanism and one hop word hold twice is refused.
///
/// Scenario: the members are 3 changes of the small graph, each sealed again. Of the second edge row of `a.py`, which goes to `b.py` alone as the first does: it is given the first edge row's mechanism and hop word as possible, on its own line, so that the two edge rows differ only in certainty and line; and it is given the first edge row's manner on the next line, so that they differ only in line. Of the first edge row of `t.py`, to `b.py` alone: it is given the manner of the second, into the target set of `a.py` and `b.py`, which is put on a later line, so that `b.py` is in both.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Twice`, at the edge rows' targets.
#[test]
fn an_edge_that_one_file_s_edge_rows_of_one_mechanism_and_hop_word_hold_twice_is_refused() {
    let planted: [Planted; 3] = [
        (
            "the edge to `b.py` certain and possible",
            &[Set(RowManners, 1, 0x0000_0001)],
            RowTargets,
        ),
        (
            "the edge to `b.py` on two lines",
            &[Set(RowManners, 1, 0), Set(RowLines, 1, 10)],
            RowTargets,
        ),
        (
            "the edge to `b.py` alone and in a set",
            &[Set(RowManners, 2, 0x0000_0200), Set(RowLines, 3, 8)],
            RowTargets,
        ),
    ];

    assert_each_is_refused(Fault::Twice, &planted);
}

/// A label that is the mechanism of no edge row, or a target set that is the target set of no edge row, is refused as unused.
///
/// Scenario: the members are 2 changes of the small graph, each sealed again: the one edge row known by the label 1 given the label 0, later, so that it stands in its order still; and the one edge row into the target set of `a.py` and `b.py` made to hold `a.py` alone.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `Unused`, at the labels' offsets or at the target sets' offsets.
#[test]
fn a_label_or_a_target_set_that_no_edge_row_uses_is_refused_as_unused() {
    let planted: [Planted; 2] = [
        (
            "no row by the label 1",
            &[Set(RowManners, 1, 0x0000_0101)],
            LabelOffsets,
        ),
        (
            "no row into the set",
            &[Set(RowTargets, 3, 0x8000_0000)],
            TargetOffsets,
        ),
    ];

    assert_each_is_refused(Fault::Unused, &planted);
}

/// A file and its unit, or a file and its module name, that do not agree are refused as unpaired.
///
/// Scenario: the members are 4 changes of one number of the small graph, each sealed again: `a.py`, which the unit `lib` lists, made to name the unit `old`; `t.py`, which no unit lists, made to name `old`; `a.py`, which the module name `a` gives, made to name `pkg`, which gives a package with no file; and `t.py`, which has no module name, made to name `a`, which gives another file.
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
            "a file given by `a` that names `pkg`",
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

/// A module name that is empty or has an empty part is refused.
///
/// Scenario: the members are 2 changes of the small graph's dotted names, `a`, `pkg` and `pkg.b`, each sealed again: the last letter of `pkg.b` made a dot, so that the name is `pkg..`; and the first name's end target set to where it starts, so that the names are the empty name, `apkg` and `pkg.b`.
///
/// Expected behavior:
/// - the small graph opens as it is;
/// - each change is refused as `EmptyPart`, at the dotted names.
#[test]
fn a_module_name_that_is_empty_or_has_an_empty_part_is_refused() {
    let planted: [Planted; 2] = [
        (
            "the name `pkg..`",
            &[Byte(ModuleNameText, 8, b'.')],
            ModuleNameText,
        ),
        (
            "the empty name",
            &[Set(ModuleNameOffsets, 1, 0)],
            ModuleNameText,
        ),
    ];

    assert_each_is_refused(Fault::EmptyPart, &planted);
}
