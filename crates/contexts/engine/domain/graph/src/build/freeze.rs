// SPDX-License-Identifier: MIT OR Apache-2.0
//! Freezes a builder's content: puts it in its order, refuses what makes no graph, and has the snapshot written.
//!
//! The files are numbered in the order of their paths, the labels in the
//! order of their texts, and the units and the module names stand in the
//! order of their names. Each fault is looked for over the content in that
//! order, so the same content freezes to the same bytes, or is refused in
//! the same way, whatever order it was given in.

use super::builder::{Builder, Drawn, Stated};
use super::error::BuildError;
use crate::edge::{Manner, identity};
use crate::kind::Kind;
use crate::line;
use crate::snapshot::{Arc, Content, Snapshot, written};

/// Returns the place of the text at `number` among the texts that `ranks`
/// counts; none where it counts no such text.
pub(super) fn rank(ranks: &[Option<u32>], number: u32) -> Option<u32> {
    let at = usize::try_from(number).ok()?;
    ranks.get(at).copied().flatten()
}

/// Returns the first two neighbours of `sorted` that `same` holds to be one.
pub(super) fn twice<T: Copy>(sorted: &[T], same: impl Fn(T, T) -> bool) -> Option<(T, T)> {
    sorted.windows(2).find_map(|pair| match pair {
        [first, second] if same(*first, *second) => Some((*first, *second)),
        _ => None,
    })
}

impl Builder {
    /// Returns the snapshot of the graph that was given: its files in the
    /// order of their paths, its edges, its units and its module names in
    /// theirs, each edge that was given twice once, certain where it was
    /// given as certain, with the least line that it was given with as it
    /// is kept, or none.
    ///
    /// # Errors
    ///
    /// Returns what makes no graph, the first of these that the content
    /// holds: [`BuildError::Kinds`], a file of both kinds;
    /// [`BuildError::Edge`], an edge whose end is no file;
    /// [`BuildError::Named`], two units of one name; [`BuildError::Unit`],
    /// a unit that holds a path that is no file; [`BuildError::Shared`], a
    /// file in two units; [`BuildError::Module`], a module name given to a
    /// path that is no file; [`BuildError::EmptyPart`], a dotted name that
    /// is empty or has an empty part; [`BuildError::Modules`], a file
    /// given two module names; [`BuildError::Gives`], a dotted name said
    /// to give a path that is no file; [`BuildError::Unparented`], a
    /// dotted name whose parent gives nothing; [`BuildError::External`],
    /// an edge into an external package from a path that is no file;
    /// [`BuildError::ImportRoot`], an external package named by what
    /// names none; [`BuildError::Missing`], a missing import of a path that is
    /// no file; [`BuildError::MissingName`], a missing import whose name
    /// is none; and [`BuildError::TooLarge`], more than a snapshot counts.
    pub fn freeze(self) -> Result<Snapshot, BuildError> {
        if self.full {
            return Err(BuildError::TooLarge);
        }
        let files = self.files()?;
        let (paths, kinds) = self.ordered(&files);
        let (labels, edges) = self.arcs(&files)?;
        let units = self.listed(&files, &paths)?;
        let (modules, own) = self.names(&files, &paths)?;
        let outside = self.entering(&files, &modules)?;
        let missing = self.missed(&files, &paths, &modules)?;
        let (externals, entering) = outside.ok_or(BuildError::TooLarge)?;
        let content = Content {
            paths,
            kinds,
            labels,
            edges: edges.ok_or(BuildError::TooLarge)?,
            units,
            modules,
            own,
            externals,
            entering,
            missing,
        };
        written(&content).ok_or(BuildError::TooLarge)
    }

    /// Returns what was given of the kind of the path at `number`.
    fn stated(&self, number: u32) -> Stated {
        usize::try_from(number)
            .ok()
            .and_then(|at| self.kinds.get(at))
            .copied()
            .unwrap_or(Stated::Nothing)
    }

    /// Returns, for each path given, its place among the files in the
    /// order of their paths; none for a path that is no file.
    fn files(&self) -> Result<Vec<Option<u32>>, BuildError> {
        let numbers = 0..u32::try_from(self.paths.len()).unwrap_or(u32::MAX);
        let both = numbers
            .filter(|number| self.stated(*number) == Stated::Both)
            .map(|number| self.paths.text(number))
            .min();
        if let Some(path) = both {
            return Err(BuildError::Kinds {
                path: path.to_owned(),
            });
        }
        let is_file = |number| match self.stated(number) {
            Stated::One(_) => true,
            Stated::Nothing | Stated::Both => false,
        };
        Ok(self.paths.ranks(is_file))
    }

    /// Returns the files' paths in order, and the kind of each.
    fn ordered(&self, files: &[Option<u32>]) -> (Vec<&str>, Vec<Kind>) {
        let count = files.iter().flatten().count();
        let mut paths = vec![""; count];
        let mut kinds = vec![Kind::Source; count];
        for number in 0..u32::try_from(self.paths.len()).unwrap_or(u32::MAX) {
            let (Some(at), Stated::One(kind)) = (rank(files, number), self.stated(number)) else {
                continue;
            };
            let at = usize::try_from(at).unwrap_or(usize::MAX);
            if let (Some(path), Some(held)) = (paths.get_mut(at), kinds.get_mut(at)) {
                *path = self.paths.text(number);
                *held = kind;
            }
        }
        (paths, kinds)
    }

    /// Returns the labels in order, and the edges by their source, their
    /// target and their manner, each once and certain where it was given as
    /// certain, with the first line among those that it was given with as
    /// it is kept, a line before none; no edges where the labels are more
    /// than the two bytes of an edge's mechanism tell apart.
    fn arcs(&self, files: &[Option<u32>]) -> Result<(Vec<&str>, Option<Vec<Arc>>), BuildError> {
        let into = |edge: &Drawn| self.sets.paths(edge.to);
        let stranger = self
            .edges
            .iter()
            .flat_map(|edge| std::iter::once(edge.from).chain(into(edge).iter().copied()))
            .filter(|path| rank(files, *path).is_none())
            .map(|path| self.paths.text(path))
            .min();
        if let Some(path) = stranger {
            return Err(BuildError::Edge {
                path: path.to_owned(),
            });
        }
        let ranks = self.labels.ranks(|_| true);
        let mut labels = vec![""; ranks.len()];
        for (number, at) in ranks.iter().enumerate() {
            let at = at.and_then(|at| usize::try_from(at).ok());
            let number = u32::try_from(number).ok();
            if let (Some(slot), Some(number)) = (at.and_then(|at| labels.get_mut(at)), number) {
                *slot = self.labels.text(number);
            }
        }
        let edges: Option<Vec<Arc>> = self
            .edges
            .iter()
            .flat_map(|edge| into(edge).iter().map(move |to| (edge, *to)))
            .map(|(edge, to)| {
                let manner = Manner {
                    certainty: edge.certainty,
                    loads: edge.loads,
                    mechanism: u16::try_from(rank(&ranks, edge.label)?).ok()?,
                };
                Some(Arc {
                    from: rank(files, edge.from)?,
                    to: rank(files, to)?,
                    manner: manner.word(),
                    line: line::word(edge.line),
                })
            })
            .collect();
        let edges = edges.map(|mut edges| {
            // Of one edge, the certain giving stands before the possible
            // one, and of one certainty the least line first.
            edges.sort_unstable_by_key(|edge| {
                (edge.from, edge.to, edge.manner, line::rank(edge.line))
            });
            edges.dedup_by_key(|edge| (edge.from, edge.to, identity(edge.manner)));
            edges
        });
        Ok((labels, edges))
    }

    /// Returns the units by their names in order, each with its files in
    /// order.
    fn listed<'given>(
        &'given self,
        files: &[Option<u32>],
        paths: &[&str],
    ) -> Result<Vec<(&'given str, Vec<u32>)>, BuildError> {
        let mut units: Vec<(&str, &[u32])> = self
            .units
            .iter()
            .map(|(name, members)| (&**name, members.as_slice()))
            .collect();
        units.sort_unstable_by_key(|(name, _)| *name);
        if let Some(((unit, _), _)) = twice(&units, |first, second| first.0 == second.0) {
            return Err(BuildError::Named {
                unit: unit.to_owned(),
            });
        }
        let stranger = units
            .iter()
            .flat_map(|(unit, members)| members.iter().map(move |member| (*unit, *member)))
            .filter(|(_, member)| rank(files, *member).is_none())
            .map(|(unit, member)| (unit, self.paths.text(member)))
            .min();
        if let Some((unit, path)) = stranger {
            return Err(BuildError::Unit {
                unit: unit.to_owned(),
                path: path.to_owned(),
            });
        }
        let mut listed = Vec::with_capacity(units.len());
        let mut holders: Vec<(u32, &str)> = Vec::new();
        for (unit, members) in units {
            let mut members: Vec<u32> = members.iter().filter_map(|m| rank(files, *m)).collect();
            members.sort_unstable();
            members.dedup();
            holders.extend(members.iter().map(|member| (*member, unit)));
            listed.push((unit, members));
        }
        holders.sort_unstable();
        if let Some(((file, unit), (_, other))) =
            twice(&holders, |first, second| first.0 == second.0)
        {
            let path = usize::try_from(file).ok().and_then(|at| paths.get(at));
            return Err(BuildError::Shared {
                path: path.copied().unwrap_or_default().to_owned(),
                unit: unit.to_owned(),
                other: other.to_owned(),
            });
        }
        Ok(listed)
    }
}
