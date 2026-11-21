// SPDX-License-Identifier: MIT OR Apache-2.0
//! What git prints of a range of commits with `log -p --text -m`, read line
//! by line: which commit a line belongs to, and whether it is a line that
//! the commit adds to a file, removes from it or leaves as it was, a line of
//! the file's diff that is no line of the file, or a line of the commit's
//! header or message. The job asks git for each changed file whole, and a
//! stream that shows fewer lines around a change is read the same.
//!
//! Every line of a change opens with its mark, `+`, `-` or a space, so
//! nothing that a file or a message holds can stand at the start of a line
//! and pass for a header: a message is indented, and a file's lines are
//! marked. A change is read by the counts that its header states, and a
//! line inside it that carries no mark is not read as added, removed or
//! left: it is [`Part::Unread`], and is never taken for a line that the
//! commit does not add.
//!
//! For a commit with more than one parent, git prints the commit once for
//! each parent that it differs from, each time with its difference against
//! that parent. [`Read::adds`] sets them side by side: such a commit adds a
//! line only when its difference against every parent adds it.

use std::collections::{BTreeMap, BTreeSet};

/// Names what a line of the stream is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// A line that the commit adds to the file, by the file's line.
    Added(String, u32),
    /// A line that the commit removes from the file, by its line before.
    Removed(String, u32),
    /// A line of the file that the commit leaves as it was, by its line.
    Kept(String, u32),
    /// The header of a change of the file: after its marks, git prints a
    /// line of the file as it was before the change, which stands above it.
    Above(String),
    /// A line of the file's diff that is no line of the file, such as its
    /// name.
    Named(String),
    /// A line inside a change of the file that carries no mark of one.
    Unread(String),
    /// A line of what git shows of the commit before its files: its header
    /// or its message.
    Shown,
}

/// Holds where a line of the stream stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The commit, by its whole hash.
    pub commit: String,
    /// The line of what git prints of the commit, from 1 at its header.
    pub shown: u32,
    /// What the line is.
    pub part: Part,
}

/// Holds what a commit with more than one parent adds: how many parents it
/// has, and for each line of a file, in how many of its differences the
/// line is added. Line 0 stands for the file's diff itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Merged {
    parents: usize,
    added: BTreeMap<(String, u32), usize>,
}

/// Holds what was read of a stream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    /// Where each line that was asked for stands, by the line, from 1; a
    /// line that stands before any commit has no place, and a line that the
    /// stream does not hold is not here.
    pub placed: BTreeMap<usize, Option<Place>>,
    /// Each commit with more than one parent, by its hash.
    merged: BTreeMap<String, Merged>,
}

impl Read {
    /// Returns whether the commit of `place` is one with more than one
    /// parent that takes what stands there from a parent: its difference
    /// against at least one parent does not add it, so that parent holds it
    /// already.
    #[must_use]
    pub fn takes(&self, place: &Place) -> bool {
        let (file, line) = match &place.part {
            Part::Added(file, line) => (file, *line),
            Part::Named(file) => (file, 0),
            Part::Removed(..) | Part::Kept(..) | Part::Above(_) | Part::Unread(_) | Part::Shown => {
                return false;
            }
        };
        self.merged
            .get(&place.commit)
            .is_some_and(|merged| merged.added.get(&(file.clone(), line)) != Some(&merged.parents))
    }

    /// Returns whether the commit of `place` adds what stands there. A line
    /// that it removes or leaves, and the line above a change, it does not
    /// add; nor does a commit with more than one parent add what one parent
    /// holds already. Everything else it adds: a line of its header or
    /// message, a line of a diff that is no line of a file, and a line that
    /// could not be read.
    #[must_use]
    pub fn adds(&self, place: &Place) -> bool {
        match &place.part {
            Part::Removed(..) | Part::Kept(..) | Part::Above(_) => false,
            Part::Added(..) | Part::Named(_) => !self.takes(place),
            Part::Unread(_) | Part::Shown => true,
        }
    }
}

/// Holds one change of a file's diff as it is read: the next line of the
/// file before and after, and how many of each the change still holds.
struct Hunk {
    old: u32,
    new: u32,
    old_left: u32,
    new_left: u32,
}

/// Reads the two ranges of a line `@@ -a,b +c,d @@`; a count that is not
/// stated is 1.
fn hunk(line: &str) -> Option<Hunk> {
    let mut words = line.strip_prefix("@@ -")?.split(' ');
    let range = |word: &str| -> Option<(u32, u32)> {
        match word.split_once(',') {
            Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
            None => Some((word.parse().ok()?, 1)),
        }
    };
    let (old, old_left) = range(words.next()?)?;
    let (new, new_left) = range(words.next()?.strip_prefix('+')?)?;
    (words.next() == Some("@@")).then_some(Hunk {
        old,
        new,
        old_left,
        new_left,
    })
}

/// The file that a header of a diff names: the path after the prefix that
/// git gives the side, without the tab that git may add. A name that git
/// prints in quotes, with its own escapes, is given so, in its quotes: it
/// is the name as git gives it, and no character of it is read.
fn named(header: &str, prefix: &str) -> Option<String> {
    let path = header.trim_end_matches('\t');
    match path.strip_prefix('"') {
        Some(quoted) => quoted.strip_prefix(prefix).map(|name| format!("\"{name}")),
        None => path.strip_prefix(prefix).map(str::to_owned),
    }
}

/// Reads a line of a change of `file`, and moves the change on by it.
fn changed(line: &str, file: &str, change: &mut Hunk) -> Part {
    let file = file.to_owned();
    match line.chars().next() {
        Some('+') if change.new_left > 0 => {
            change.new += 1;
            change.new_left -= 1;
            Part::Added(file, change.new - 1)
        }
        Some('-') if change.old_left > 0 => {
            change.old += 1;
            change.old_left -= 1;
            Part::Removed(file, change.old - 1)
        }
        Some(' ') if change.old_left > 0 && change.new_left > 0 => {
            change.old += 1;
            change.new += 1;
            change.old_left -= 1;
            change.new_left -= 1;
            Part::Kept(file, change.new - 1)
        }
        Some(_) | None => Part::Unread(file),
    }
}

/// Holds where the reading of a stream stands.
#[derive(Default)]
struct Reader<'s> {
    /// The commit that the line belongs to, and the line that opened it.
    commit: Option<&'s str>,
    opened: usize,
    /// The file whose diff the line belongs to, and its change.
    file: Option<String>,
    change: Option<Hunk>,
    merged: BTreeMap<String, Merged>,
}

impl<'s> Reader<'s> {
    /// Counts one more difference of the commit that adds `line` of `file`,
    /// when the commit has more than one parent: one whose header stated
    /// its parents, at any of the times that git printed it.
    fn count(&mut self, file: &str, line: u32) {
        if let Some(commit) = self.commit
            && let Some(merged) = self.merged.get_mut(commit)
        {
            *merged.added.entry((file.to_owned(), line)).or_default() += 1;
        }
    }

    /// Closes the diff of the file that was being read, if one was.
    fn close(&mut self) {
        if let Some(file) = self.file.take() {
            self.count(&file, 0);
        }
        self.change = None;
    }

    /// Reads one line, and returns what it is; `None` before any commit.
    fn line(&mut self, at: usize, line: &'s str) -> Option<Part> {
        let within = self
            .change
            .as_mut()
            .filter(|change| change.old_left + change.new_left > 0);
        if let (Some(change), Some(file)) = (within, &self.file) {
            let part = changed(line, file, change);
            if let Part::Added(file, added) = &part {
                self.count(&file.clone(), *added);
            }
            return Some(part);
        }
        if let Some(rest) = line.strip_prefix("commit ") {
            self.close();
            self.commit = rest.split(' ').next();
            self.opened = at;
            return Some(Part::Shown);
        }
        let commit = self.commit?;
        if let Some(names) = line.strip_prefix("diff --git ") {
            self.close();
            let name = match names.rsplit_once(" \"b/") {
                Some((_, quoted)) => format!("\"{quoted}"),
                None => names
                    .rsplit_once(" b/")
                    .map_or(names, |(_, path)| path)
                    .to_owned(),
            };
            self.file = Some(name.clone());
            return Some(Part::Named(name));
        }
        let Some(file) = &mut self.file else {
            if let Some(parents) = line.strip_prefix("Merge: ") {
                self.merged.entry(commit.to_owned()).or_default().parents =
                    parents.split_whitespace().count();
            }
            return Some(Part::Shown);
        };
        self.change = hunk(line);
        if self.change.is_some() {
            return Some(Part::Above(file.clone()));
        }
        let side = line
            .strip_prefix("+++ ")
            .and_then(|path| named(path, "b/"))
            .or_else(|| line.strip_prefix("--- ").and_then(|path| named(path, "a/")));
        if let Some(side) = side {
            *file = side;
        }
        Some(Part::Named(file.clone()))
    }
}

/// Reads `stream`, what `git log -p --text -m` printed, and returns where
/// each line of `wanted` stands, by the line, from 1, with what each commit
/// of more than one parent adds.
#[must_use]
pub fn read(stream: &str, wanted: &BTreeSet<usize>) -> Read {
    let mut reader = Reader::default();
    let mut placed = BTreeMap::new();
    for (index, line) in stream.split('\n').enumerate() {
        let at = index + 1;
        let part = reader.line(at, line);
        if wanted.contains(&at) {
            let place = reader.commit.zip(part).map(|(commit, part)| Place {
                commit: commit.to_owned(),
                shown: u32::try_from(at - reader.opened + 1).unwrap_or(u32::MAX),
                part,
            });
            placed.insert(at, place);
        }
    }
    reader.close();
    Read {
        placed,
        merged: reader.merged,
    }
}

#[cfg(test)]
mod tests;
