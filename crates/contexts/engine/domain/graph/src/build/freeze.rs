// SPDX-License-Identifier: MIT OR Apache-2.0
//! Freezes a builder's content: puts it in its order, refuses what makes no graph, and has the snapshot written.
//!
//! The files are numbered in the order of their paths, the labels in the
//! order of their texts, and the units and the module names stand in the
//! order of their names. Each fault is looked for over the content in that
//! order, so the same content freezes to the same bytes, or is refused in
//! the same way, whatever order it was given in.

use super::builder::{Builder, Given};
use super::error::BuildError;
use crate::edge::{Manner, identity};
use crate::kind::Kind;
use crate::name::is_dotted;
use crate::snapshot::{Arc, Content, Snapshot, written};

/// Returns the place of the text at `number` among the texts that `ranks`
/// counts; none where it counts no such text.
fn rank(ranks: &[Option<u32>], number: u32) -> Option<u32> {
    let at = usize::try_from(number).ok()?;
    ranks.get(at).copied().flatten()
}

/// Returns the first two neighbours of `sorted` that `same` holds to be one.
fn twice<T: Copy>(sorted: &[T], same: impl Fn(T, T) -> bool) -> Option<(T, T)> {
    sorted.windows(2).find_map(|pair| match pair {
        [first, second] if same(*first, *second) => Some((*first, *second)),
        _ => None,
    })
}

impl Builder {
    /// Returns the snapshot of the graph that was given: its files in the
    /// order of their paths, its edges, its units and its module names in
    /// theirs, each edge that was given twice once, and certain where it
    /// was given as certain.
    ///
    /// # Errors
    ///
    /// Returns what makes no graph, the first of these that the content
    /// holds: [`BuildError::Kinds`], a file of both kinds;
    /// [`BuildError::Edge`], an edge whose end is no file;
    /// [`BuildError::Named`], two units of one name; [`BuildError::Unit`],
    /// a unit that holds a path that is no file; [`BuildError::Shared`], a
    /// file in two units; [`BuildError::Module`], a module name given to a
    /// path that is no file; [`BuildError::EmptyPart`], a module name that
    /// is empty or has an empty part; [`BuildError::Modules`], a file
    /// given two module names; [`BuildError::Ambiguous`], two files given one module
    /// name; and [`BuildError::TooLarge`], more than a snapshot counts.
    pub fn freeze(self) -> Result<Snapshot, BuildError> {
        if self.full {
            return Err(BuildError::TooLarge);
        }
        let files = self.files()?;
        let (paths, kinds) = self.ordered(&files);
        let (labels, edges) = self.arcs(&files)?;
        let units = self.listed(&files, &paths)?;
        let modules = self.named(&files, &paths)?;
        let content = Content {
            paths,
            kinds,
            labels,
            edges: edges.ok_or(BuildError::TooLarge)?,
            units,
            modules,
        };
        written(&content).ok_or(BuildError::TooLarge)
    }

    /// Returns what was given of the kind of the path at `number`.
    fn given(&self, number: u32) -> Given {
        usize::try_from(number)
            .ok()
            .and_then(|at| self.kinds.get(at))
            .copied()
            .unwrap_or(Given::Nothing)
    }

    /// Returns, for each path given, its place among the files in the
    /// order of their paths; none for a path that is no file.
    fn files(&self) -> Result<Vec<Option<u32>>, BuildError> {
        let numbers = 0..u32::try_from(self.paths.len()).unwrap_or(u32::MAX);
        let both = numbers
            .filter(|number| self.given(*number) == Given::Both)
            .map(|number| self.paths.text(number))
            .min();
        if let Some(path) = both {
            return Err(BuildError::Kinds {
                path: path.to_owned(),
            });
        }
        let is_file = |number| match self.given(number) {
            Given::One(_) => true,
            Given::Nothing | Given::Both => false,
        };
        Ok(self.paths.ranks(is_file))
    }

    /// Returns the files' paths in order, and the kind of each.
    fn ordered(&self, files: &[Option<u32>]) -> (Vec<&str>, Vec<Kind>) {
        let count = files.iter().flatten().count();
        let mut paths = vec![""; count];
        let mut kinds = vec![Kind::Source; count];
        for number in 0..u32::try_from(self.paths.len()).unwrap_or(u32::MAX) {
            let (Some(at), Given::One(kind)) = (rank(files, number), self.given(number)) else {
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
    /// certain; no edges where the labels are more than the two bytes of
    /// an edge's mechanism tell apart.
    fn arcs(&self, files: &[Option<u32>]) -> Result<(Vec<&str>, Option<Vec<Arc>>), BuildError> {
        let stranger = self
            .edges
            .iter()
            .flat_map(|edge| [edge.from, edge.to])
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
            .map(|edge| {
                let manner = Manner {
                    certainty: edge.certainty,
                    loads: edge.loads,
                    mechanism: u16::try_from(rank(&ranks, edge.label)?).ok()?,
                };
                Some(Arc {
                    from: rank(files, edge.from)?,
                    to: rank(files, edge.to)?,
                    manner: manner.word(),
                })
            })
            .collect();
        let edges = edges.map(|mut edges| {
            edges.sort_unstable();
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

    /// Returns the module names in order, each with the file that it names.
    fn named<'given>(
        &'given self,
        files: &[Option<u32>],
        paths: &[&str],
    ) -> Result<Vec<(&'given str, u32)>, BuildError> {
        let stranger = self
            .modules
            .iter()
            .filter(|(path, _)| rank(files, *path).is_none())
            .map(|(path, _)| self.paths.text(*path))
            .min();
        if let Some(path) = stranger {
            return Err(BuildError::Module {
                path: path.to_owned(),
            });
        }
        let hollow = self
            .modules
            .iter()
            .filter(|(_, name)| !is_dotted(name))
            .map(|(path, name)| (self.paths.text(*path), &**name))
            .min();
        if let Some((path, module)) = hollow {
            return Err(BuildError::EmptyPart {
                path: path.to_owned(),
                module: module.to_owned(),
            });
        }
        let mut by_file: Vec<(u32, &str)> = self
            .modules
            .iter()
            .filter_map(|(path, name)| Some((rank(files, *path)?, &**name)))
            .collect();
        by_file.sort_unstable();
        by_file.dedup();
        if let Some(((file, _), _)) = twice(&by_file, |first, second| first.0 == second.0) {
            let path = usize::try_from(file).ok().and_then(|at| paths.get(at));
            return Err(BuildError::Modules {
                path: path.copied().unwrap_or_default().to_owned(),
            });
        }
        let mut by_name: Vec<(&str, u32)> = by_file
            .into_iter()
            .map(|(file, name)| (name, file))
            .collect();
        by_name.sort_unstable();
        if let Some(((module, _), _)) = twice(&by_name, |first, second| first.0 == second.0) {
            return Err(BuildError::Ambiguous {
                module: module.to_owned(),
            });
        }
        Ok(by_name)
    }
}
