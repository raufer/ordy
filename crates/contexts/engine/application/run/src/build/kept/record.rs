// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run keeps of its graph for the next run of its tree, a record, and its bytes.
//!
//! A record is its major, four bytes; the seal of its head, the first 8
//! bytes of the SHA-256 of the head's bytes; the head's length, eight
//! bytes; the head; and the snapshot's bytes, to the end, which carry a
//! seal of their own. The head holds the key that the graph was kept
//! under, when the keeping run began, the table of each path whose bytes
//! linking read, with the content id of those bytes and the stamp that the
//! tree gave the path before they were read, in the order of the paths;
//! the statements counted at link; the files not admitted, the capped
//! ones and those that install names; each call whose name its file does
//! not work out, with its file, what is called and its line; each
//! project's file, with its
//! reading; and each missing import whose file would stand at an ignored
//! path, with the rule that ignores it. Every number is
//! little-endian, and every run of bytes follows its length. Bytes of
//! another major, whose head does not hold its seal, or that end before
//! or after their head does, are no record.

use encoded::{Cursor, Writer};
use facts::seal;
use std::num::NonZeroU32;

use graph::{Loads, Statements};
use ports::{Ignoring, Reading, Stamp, StatedRoot};

use crate::build::link::IgnoredAt;
use crate::build::listed::UnresolvedAt;
use crate::build::read::Stated;

/// The major of the records that this build writes and reads.
const MAJOR: u32 = 4;

/// Where the head starts: after the major, the seal and the head's length.
const HEAD: usize = 4 + 8 + 8;

/// Holds one path of the table: the path whose bytes linking read, the content id of those bytes, and the stamp that the tree gave the path before they were read, where it gave one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    /// The path, as the tree lists it.
    pub(crate) path: Vec<u8>,
    /// The content id of its bytes.
    pub(crate) content: [u8; 32],
    /// Its stamp, taken before its bytes were read.
    pub(crate) stamp: Option<Stamp>,
}

/// Holds what a run keeps of its graph for the next run of its tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    /// The key that the graph was kept under: the context, and what the tree held.
    pub(crate) key: [u8; 32],
    /// When the run that kept it began, in nanoseconds since the Unix epoch.
    pub(crate) begun: i128,
    /// Each path whose bytes linking read, in the order of the paths.
    pub(crate) table: Vec<Row>,
    /// What the statements name outside the codebase, counted at link.
    pub(crate) statements: Statements,
    /// The files not admitted, in the order of the paths.
    pub(crate) not_admitted: Vec<String>,
    /// The capped files, in the order of the paths.
    pub(crate) capped: Vec<String>,
    /// The files that install names, in the order of the paths.
    pub(crate) installers: Vec<String>,
    /// Each call whose name its file does not work out, in the order of the paths, then of the lines.
    pub(crate) unresolved: Vec<UnresolvedAt>,
    /// Each project's file, with what it states of its roots, in the order of the paths.
    pub(crate) projects: Vec<Stated>,
    /// Each missing import whose file would stand at an ignored path, with the rule that ignores it, in their order.
    pub(crate) ignored: Vec<IgnoredAt>,
    /// The snapshot's bytes.
    pub(crate) snapshot: Vec<u8>,
}

/// Writes `texts`, after how many they are.
fn texts(writer: &mut Writer, texts: &[String]) {
    writer.count(texts.len());
    for text in texts {
        writer.run(text.as_bytes());
    }
}

/// Writes `reading`: a byte for which it is, and what it holds.
fn reading(writer: &mut Writer, reading: &Reading) {
    match reading {
        Reading::Roots(stated) => {
            writer.byte(0);
            writer.count(stated.len());
            for one in stated {
                writer.run(one.root().as_bytes());
                writer.run(one.judged().as_bytes());
            }
        }
        Reading::Nothing => writer.byte(1),
        Reading::NotRead(why) => {
            writer.byte(2);
            writer.run(why.as_bytes());
        }
        Reading::Invalid(why) => {
            writer.byte(3);
            writer.run(why.as_bytes());
        }
    }
}

/// Writes `stamp` as [`Stamp::encode`] writes it, after a flag that says whether there is one.
fn stamp(writer: &mut Writer, stamp: Option<&Stamp>) {
    if let Some(stamp) = writer.flag(stamp) {
        writer.extend(&stamp.encode());
    }
}

/// Returns the byte that a record keeps the hop word `loads` in: 0 for at import, 1 for later, 2 for types only.
const fn loads_byte(loads: Loads) -> u8 {
    match loads {
        Loads::AtImport => 0,
        Loads::Later => 1,
        Loads::ForTypes => 2,
    }
}

/// Returns the hop word that a record keeps in `byte`, as [`loads_byte`] writes it; none for another byte.
const fn loads_of(byte: u8) -> Option<Loads> {
    match byte {
        0 => Some(Loads::AtImport),
        1 => Some(Loads::Later),
        2 => Some(Loads::ForTypes),
        _ => None,
    }
}

/// Returns the texts that `cursor` reads next.
fn read_texts(cursor: &mut Cursor<'_>) -> Option<Vec<String>> {
    (0..cursor.count()?).map(|_| cursor.text()).collect()
}

/// Returns the calls whose names their files do not work out that `cursor` reads next.
fn read_unresolved(cursor: &mut Cursor<'_>) -> Option<Vec<UnresolvedAt>> {
    (0..cursor.count()?)
        .map(|_| {
            Some(UnresolvedAt {
                file: cursor.text()?,
                called: cursor.text()?,
                line: NonZeroU32::new(cursor.u32()?)?,
            })
        })
        .collect()
}

/// Returns the projects' files, each with its reading, that `cursor` reads next.
fn read_projects(cursor: &mut Cursor<'_>) -> Option<Vec<Stated>> {
    (0..cursor.count()?)
        .map(|_| {
            Some(Stated {
                folder: cursor.text()?,
                file: cursor.text()?,
                reading: read_reading(cursor)?,
            })
        })
        .collect()
}

/// Returns the reading that `cursor` reads next.
fn read_reading(cursor: &mut Cursor<'_>) -> Option<Reading> {
    Some(match cursor.take(1)? {
        [0] => {
            let stated = (0..cursor.count()?).map(|_| {
                let (root, judged) = (cursor.text()?, cursor.text()?);
                StatedRoot::judged_by(&root, &judged)
            });
            Reading::Roots(stated.collect::<Option<_>>()?)
        }
        [1] => Reading::Nothing,
        [2] => Reading::NotRead(cursor.text()?),
        [3] => Reading::Invalid(cursor.text()?),
        _ => return None,
    })
}

impl Record {
    /// Returns the head's bytes.
    fn head(&self) -> Vec<u8> {
        let mut head = Writer::default();
        head.extend(&self.key);
        head.i128(self.begun);
        head.count(self.table.len());
        for row in &self.table {
            head.run(&row.path);
            head.extend(&row.content);
            stamp(&mut head, row.stamp.as_ref());
        }
        let statements = &self.statements;
        head.u64(statements.external);
        head.u64(statements.missing);
        head.u64(statements.standard_library);
        head.count(statements.packages.len());
        for (package, count) in &statements.packages {
            head.run(package.as_bytes());
            head.u64(*count);
        }
        texts(&mut head, &self.not_admitted);
        texts(&mut head, &self.capped);
        texts(&mut head, &self.installers);
        head.count(self.unresolved.len());
        for each in &self.unresolved {
            head.run(each.file.as_bytes());
            head.run(each.called.as_bytes());
            head.u32(each.line.get());
        }
        head.count(self.projects.len());
        for project in &self.projects {
            head.run(project.folder.as_bytes());
            head.run(project.file.as_bytes());
            reading(&mut head, &project.reading);
        }
        head.count(self.ignored.len());
        for each in &self.ignored {
            for text in [&each.file, &each.name, &each.at, &each.by.file] {
                head.run(text.as_bytes());
            }
            head.byte(loads_byte(each.loads));
            head.u32(each.by.line.get());
        }
        head.into_bytes()
    }

    /// Returns the record's bytes.
    pub(crate) fn encode(&self) -> Vec<u8> {
        let head = self.head();
        let mut bytes = Writer::default();
        bytes.u32(MAJOR);
        bytes.extend(&seal(&[&head]));
        bytes.count(head.len());
        bytes.reserve(head.len() + self.snapshot.len());
        bytes.extend(&head);
        bytes.extend(&self.snapshot);
        bytes.into_bytes()
    }

    /// Returns the record that `bytes` hold; none where they hold none.
    pub(crate) fn decode(mut bytes: Vec<u8>) -> Option<Self> {
        let mut frame = Cursor::new(&bytes);
        let (major, sealed, length) = (frame.u32()?, frame.array::<8>()?, frame.count()?);
        let end = HEAD.checked_add(length)?;
        let head = bytes.get(HEAD..end)?;
        if major != MAJOR || seal(&[head]) != sealed {
            return None;
        }
        let mut cursor = Cursor::new(head);
        let key = cursor.array()?;
        let begun = cursor.i128()?;
        let table = (0..cursor.count()?)
            .map(|_| {
                Some(Row {
                    path: cursor.run()?.to_vec(),
                    content: cursor.array()?,
                    stamp: if cursor.flag()? {
                        Some(Stamp::decode(cursor.array()?))
                    } else {
                        None
                    },
                })
            })
            .collect::<Option<Vec<Row>>>()?;
        let mut statements = Statements {
            external: cursor.u64()?,
            missing: cursor.u64()?,
            standard_library: cursor.u64()?,
            ..Statements::default()
        };
        for _ in 0..cursor.count()? {
            let package = cursor.text()?;
            statements.packages.insert(package, cursor.u64()?);
        }
        let (not_admitted, capped) = (read_texts(&mut cursor)?, read_texts(&mut cursor)?);
        let installers = read_texts(&mut cursor)?;
        let unresolved = read_unresolved(&mut cursor)?;
        let projects = read_projects(&mut cursor)?;
        let ignored = (0..cursor.count()?)
            .map(|_| {
                let (file, name, at, by) = (
                    cursor.text()?,
                    cursor.text()?,
                    cursor.text()?,
                    cursor.text()?,
                );
                let loads = loads_of(*cursor.take(1)?.first()?)?;
                let line = NonZeroU32::new(cursor.u32()?)?;
                let by = Ignoring { file: by, line };
                Some(IgnoredAt {
                    file,
                    name,
                    loads,
                    at,
                    by,
                })
            })
            .collect::<Option<Vec<IgnoredAt>>>()?;
        if !cursor.ended() {
            return None;
        }
        let snapshot = bytes.split_off(end);
        Some(Self {
            key,
            begun,
            table,
            statements,
            not_admitted,
            capped,
            installers,
            unresolved,
            projects,
            ignored,
            snapshot,
        })
    }

    /// Returns the row of the table at `path`, found by its place in the order of the paths.
    pub(crate) fn row(&self, path: &[u8]) -> Option<&Row> {
        let at = self
            .table
            .binary_search_by(|row| row.path.as_slice().cmp(path))
            .ok()?;
        self.table.get(at)
    }
}
