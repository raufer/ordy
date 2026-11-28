// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes a graph's content as the bytes of a snapshot: the header, the table, and each section in the table's order.
//!
//! The content arrives in its order: the paths, the labels, the units'
//! names and the module names each rising and none twice, and the edges by
//! their source, their target and their manner, each with its line. The
//! writer derives the rest: the edges by their target, each file's unit
//! and each file's module name.

use super::layout::{HEADER, Layout, NONE, SEALED_FROM, SECTIONS, SIGNATURE, TABLE_END, VERSION};
use super::owned::Snapshot;
use crate::kind::Kind;

/// An edge as a snapshot keeps it: its two files, each by its place among
/// the paths, the number that keeps its manner, and the number that keeps
/// its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Arc {
    /// The file that the edge goes from.
    pub(crate) from: u32,
    /// The file that it goes to.
    pub(crate) to: u32,
    /// Its manner, as one number.
    pub(crate) manner: u32,
    /// Its line, as one number: 0 for none.
    pub(crate) line: u32,
}

/// The content of a graph, in its order.
pub(crate) struct Content<'given> {
    /// The paths, rising, none twice.
    pub(crate) paths: Vec<&'given str>,
    /// The kind of each file, in the order of the paths.
    pub(crate) kinds: Vec<Kind>,
    /// The labels of the mechanisms, rising, none twice.
    pub(crate) labels: Vec<&'given str>,
    /// The edges, by their source, their target and their manner, no two of
    /// one source, one target, one mechanism and one hop word.
    pub(crate) edges: Vec<Arc>,
    /// The units by their names, rising, none twice, each with its files,
    /// rising, none twice, and no file in two units.
    pub(crate) units: Vec<(&'given str, Vec<u32>)>,
    /// The dotted names that give something, rising, none twice, each with
    /// the file that it gives, or none where it gives a package with no
    /// file.
    pub(crate) modules: Vec<(&'given str, Option<u32>)>,
    /// For each file in the order of the paths, the place of its module
    /// name among the dotted names, one that gives the file, or none.
    pub(crate) own: Vec<Option<u32>>,
    /// The external packages' import roots, rising, none twice.
    pub(crate) externals: Vec<&'given str>,
    /// The edges into external packages: the file, the package and the
    /// byte of the hop word, rising, none twice, each with the number that
    /// keeps its line.
    pub(crate) entering: Vec<(u32, u32, u8, u32)>,
    /// The missing imports: the file, the name and the byte of the hop
    /// word, rising, none twice, each with the number that keeps its line.
    pub(crate) missing: Vec<(u32, &'given str, u8, u32)>,
}

/// Returns the snapshot of `content`; none where a list of it is longer
/// than a number of 4 bytes counts.
pub(crate) fn written(content: &Content<'_>) -> Option<Snapshot> {
    let files = content.paths.len();
    let (in_offsets, in_sources, in_manners) = towards(content)?;
    let mut file_units = vec![NONE; files];
    for (unit, (_, members)) in content.units.iter().enumerate() {
        for member in members {
            *file_units.get_mut(usize::try_from(*member).ok()?)? = numbered(unit)?;
        }
    }
    let unit_names: Vec<&str> = content.units.iter().map(|(name, _)| *name).collect();
    let unit_sizes = content.units.iter().map(|(_, members)| members.len());
    let module_names: Vec<&str> = content.modules.iter().map(|(name, _)| *name).collect();
    let missing_names: Vec<&str> = content
        .missing
        .iter()
        .map(|(_, name, _, _)| *name)
        .collect();
    let entering = content.entering.iter();
    let missing = content.missing.iter();

    let mut writer = Writer::default();
    writer.offsets(content.paths.iter().map(|path| path.len()))?;
    writer.offsets(degrees(files, content.edges.iter().map(|edge| edge.from)).into_iter())?;
    writer.numbers(content.edges.iter().map(|edge| edge.to));
    writer.numbers(content.edges.iter().map(|edge| edge.manner));
    writer.numbers(content.edges.iter().map(|edge| edge.line));
    writer.numbers(in_offsets.into_iter());
    writer.numbers(in_sources.into_iter());
    writer.numbers(in_manners.into_iter());
    writer.offsets(content.labels.iter().map(|label| label.len()))?;
    writer.offsets(unit_names.iter().map(|name| name.len()))?;
    writer.offsets(unit_sizes)?;
    writer.numbers(
        content
            .units
            .iter()
            .flat_map(|(_, members)| members.iter().copied()),
    );
    writer.numbers(file_units.into_iter());
    writer.offsets(module_names.iter().map(|name| name.len()))?;
    writer.numbers(content.modules.iter().map(|(_, file)| file.unwrap_or(NONE)));
    writer.numbers(content.own.iter().map(|module| module.unwrap_or(NONE)));
    writer.offsets(content.externals.iter().map(|name| name.len()))?;
    writer.offsets(degrees(files, entering.clone().map(|(file, ..)| *file)).into_iter())?;
    writer.numbers(entering.clone().map(|(_, package, ..)| *package));
    writer.numbers(entering.clone().map(|(.., line)| *line));
    writer.offsets(degrees(files, missing.clone().map(|(file, ..)| *file)).into_iter())?;
    writer.offsets(missing_names.iter().map(|name| name.len()))?;
    writer.numbers(missing.clone().map(|(.., line)| *line));
    writer.bytes(content.kinds.iter().map(|kind| kind.byte()));
    writer.bytes(entering.map(|(_, _, loads, _)| *loads));
    writer.bytes(missing.map(|(_, _, loads, _)| *loads));
    writer.texts(&content.paths);
    writer.texts(&content.labels);
    writer.texts(&unit_names);
    writer.texts(&module_names);
    writer.texts(&content.externals);
    writer.texts(&missing_names);
    writer.sealed()
}

/// Returns `place` as the number of a unit; none where it is past the
/// numbers of 4 bytes, or is the one that stands for "none".
fn numbered(place: usize) -> Option<u32> {
    u32::try_from(place).ok().filter(|number| *number != NONE)
}

/// Returns how many items each of `files` files has, where `of` gives the
/// file of each item.
fn degrees(files: usize, of: impl Iterator<Item = u32>) -> Vec<usize> {
    let mut degrees = vec![0_usize; files];
    for file in of {
        if let Some(degree) = usize::try_from(file)
            .ok()
            .and_then(|file| degrees.get_mut(file))
        {
            *degree += 1;
        }
    }
    degrees
}

/// Returns the edges of `content` by their target: for each file where the
/// edges that go to it start, one number more than the files; then each
/// edge's source and its manner. The edges arrive by their source, so those
/// of one target keep the order of their sources and their manner.
fn towards(content: &Content<'_>) -> Option<(Vec<u32>, Vec<u32>, Vec<u32>)> {
    let files = content.paths.len();
    let mut offsets = vec![0_u32; files.checked_add(1)?];
    for edge in &content.edges {
        let after = usize::try_from(edge.to).ok()?.checked_add(1)?;
        let count = offsets.get_mut(after)?;
        *count = count.checked_add(1)?;
    }
    let mut total = 0_u32;
    for offset in &mut offsets {
        total = total.checked_add(*offset)?;
        *offset = total;
    }
    let mut next: Vec<u32> = offsets.clone();
    let mut sources = vec![0_u32; content.edges.len()];
    let mut manner = vec![0_u32; content.edges.len()];
    for edge in &content.edges {
        let slot = next.get_mut(usize::try_from(edge.to).ok()?)?;
        let at = usize::try_from(*slot).ok()?;
        *sources.get_mut(at)? = edge.from;
        *manner.get_mut(at)? = edge.manner;
        *slot = slot.checked_add(1)?;
    }
    Some((offsets, sources, manner))
}

/// The sections of a snapshot as they are written, one after the other.
#[derive(Default)]
struct Writer {
    /// The sections' bytes, in the table's order.
    body: Vec<u8>,
    /// How many bytes each section written so far holds.
    lengths: Vec<usize>,
}

impl Writer {
    /// Writes a section of numbers.
    fn numbers(&mut self, numbers: impl Iterator<Item = u32>) {
        let before = self.body.len();
        for number in numbers {
            self.body.extend_from_slice(&number.to_le_bytes());
        }
        self.lengths.push(self.body.len() - before);
    }

    /// Writes a section of offsets: 0, then where each item of `sizes`
    /// ends; none where an offset is past what a number of 4 bytes counts.
    fn offsets(&mut self, sizes: impl Iterator<Item = usize>) -> Option<()> {
        let mut offsets = vec![0_u32];
        let mut end = 0_usize;
        for size in sizes {
            end = end.checked_add(size)?;
            offsets.push(u32::try_from(end).ok()?);
        }
        self.numbers(offsets.into_iter());
        Some(())
    }

    /// Writes a section of bytes.
    fn bytes(&mut self, bytes: impl Iterator<Item = u8>) {
        let before = self.body.len();
        self.body.extend(bytes);
        self.lengths.push(self.body.len() - before);
    }

    /// Writes a section of texts, one after the other.
    fn texts(&mut self, texts: &[&str]) {
        self.bytes(texts.iter().flat_map(|text| text.bytes()));
    }

    /// Returns the snapshot of the sections written: the header, the table
    /// that states where each lies, the sections, and the seal of them all;
    /// none unless every section of the table was written.
    fn sealed(self) -> Option<Snapshot> {
        let lengths: [usize; SECTIONS] = self.lengths.try_into().ok()?;
        let mut bounds = [TABLE_END; SECTIONS + 1];
        let mut bytes = Vec::with_capacity(TABLE_END.checked_add(self.body.len())?);
        bytes.extend_from_slice(&SIGNATURE);
        bytes.extend_from_slice(&VERSION.major.to_le_bytes());
        bytes.extend_from_slice(&VERSION.minor.to_le_bytes());
        bytes.extend_from_slice(&[0; HEADER - SEALED_FROM]);
        let mut start = TABLE_END;
        for (length, end) in lengths.into_iter().zip(bounds.iter_mut().skip(1)) {
            bytes.extend_from_slice(&u64::try_from(start).ok()?.to_le_bytes());
            bytes.extend_from_slice(&u64::try_from(length).ok()?.to_le_bytes());
            start = start.checked_add(length)?;
            *end = start;
        }
        bytes.extend_from_slice(&self.body);
        let seal = facts::seal(&[bytes.get(..SEALED_FROM)?, bytes.get(HEADER..)?]);
        for (slot, byte) in bytes.iter_mut().skip(SEALED_FROM).zip(seal) {
            *slot = byte;
        }
        Some(Snapshot::new(bytes, &Layout::new(&bounds)))
    }
}
