// SPDX-License-Identifier: MIT OR Apache-2.0
//! Puts in their order what a graph keeps of the outside of its files: the edges into external packages, and the missing imports.

use std::collections::BTreeSet;

use super::builder::Builder;
use super::error::BuildError;
use super::freeze::rank;
use crate::line;
use crate::name::{after_dots, first_part, is_dotted, is_missing_name, is_one_part};
use crate::snapshot::EXTERNALS;

/// Returns whether the dotted `name` is one of `given`, the names that
/// give something, in their order.
fn gives(given: &[(&str, Option<u32>)], name: &str) -> bool {
    given
        .binary_search_by(|(held, _)| (*held).cmp(name))
        .is_ok()
}

/// The external packages' names in order, and the edges into them:
/// each by its file, its package and the byte of its hop word, in order,
/// with the number that keeps its line.
type Entering<'given> = (Vec<&'given str>, Vec<(u32, u32, u8, u32)>);

/// The missing imports: each by its file, its name and the byte of its
/// hop word, in order, with the number that keeps its line and the byte
/// of how it fails.
type Missed<'given> = Vec<(u32, &'given str, u8, u32, u8)>;

impl Builder {
    /// Returns the external packages' names in order, and the edges into
    /// them in theirs, each once, with the least line that it was given
    /// with, a line before none; none where the packages are more than a
    /// snapshot holds. A package's name is none of `given`, the names
    /// that give something: one part, or several parts of which the first
    /// is one of them.
    pub(super) fn entering(
        &self,
        files: &[Option<u32>],
        given: &[(&str, Option<u32>)],
    ) -> Result<Option<Entering<'_>>, BuildError> {
        let stranger = self
            .entering
            .iter()
            .filter(|edge| rank(files, edge.path).is_none())
            .map(|edge| self.paths.text(edge.path))
            .min();
        if let Some(path) = stranger {
            return Err(BuildError::External {
                path: path.to_owned(),
            });
        }
        let roots: BTreeSet<&str> = self.entering.iter().map(|edge| &*edge.name).collect();
        let roots: Vec<&str> = roots.into_iter().collect();
        let named = |name: &str| {
            let rooted = is_one_part(name) || gives(given, first_part(name));
            is_dotted(name) && rooted && !gives(given, name)
        };
        let no_root = roots.iter().find(|name| !named(name));
        if let Some(package) = no_root {
            return Err(BuildError::ImportRoot {
                package: (*package).to_owned(),
            });
        }
        if roots.len() > EXTERNALS {
            return Ok(None);
        }
        let mut edges: Vec<(u32, u32, u8, u32)> = self
            .entering
            .iter()
            .filter_map(|edge| {
                let package = roots.binary_search(&&*edge.name).ok()?;
                Some((
                    rank(files, edge.path)?,
                    u32::try_from(package).ok()?,
                    edge.loads.byte(),
                    line::word(edge.line),
                ))
            })
            .collect();
        edges.sort_unstable_by_key(|(file, package, loads, line)| {
            (*file, *package, *loads, line::rank(*line))
        });
        edges.dedup_by_key(|(file, package, loads, _)| (*file, *package, *loads));
        Ok(Some((roots, edges)))
    }

    /// Returns the missing imports in order, each once: by their file,
    /// their name and the byte of their hop word, with the least line that
    /// each was given with by a giving that is not caught, or, where each
    /// is caught, by any, a line before none (2.35 of `docs/spec/graph.md`),
    /// and how its givings fail joined, as [`Fails::byte`](crate::Fails::byte)
    /// says. The first part of a name from the top is one of `given`, the
    /// names that give something.
    pub(super) fn missed(
        &self,
        files: &[Option<u32>],
        paths: &[&str],
        given: &[(&str, Option<u32>)],
    ) -> Result<Missed<'_>, BuildError> {
        let stranger = self
            .missing
            .iter()
            .filter(|(import, _)| rank(files, import.path).is_none())
            .map(|(import, _)| self.paths.text(import.path))
            .min();
        if let Some(path) = stranger {
            return Err(BuildError::Missing {
                path: path.to_owned(),
            });
        }
        let mut missing: Missed<'_> = self
            .missing
            .iter()
            .filter_map(|(import, fails)| {
                Some((
                    rank(files, import.path)?,
                    &*import.name,
                    import.loads.byte(),
                    line::word(import.line),
                    fails.byte(),
                ))
            })
            .collect();
        // A giving that is not caught, whose byte holds 1, sorts first.
        missing.sort_unstable_by_key(|(file, name, loads, line, fails)| {
            (*file, *name, *loads, fails & 1 == 0, line::rank(*line))
        });
        let fits = |name: &str| {
            let from_the_top = !after_dots(name).1;
            is_missing_name(name) && (!from_the_top || gives(given, first_part(name)))
        };
        if let Some((file, name, ..)) = missing.iter().find(|(_, name, ..)| !fits(name)) {
            let path = usize::try_from(*file).ok().and_then(|at| paths.get(at));
            return Err(BuildError::MissingName {
                path: path.copied().unwrap_or_default().to_owned(),
                name: (*name).to_owned(),
            });
        }
        // Of the givings of one missing import, the first keeps its line,
        // and takes the bytes of how the others fail.
        missing.dedup_by(|later, kept| {
            let same = (later.0, later.1, later.2) == (kept.0, kept.1, kept.2);
            if same {
                kept.4 |= later.4;
            }
            same
        });
        Ok(missing)
    }
}
