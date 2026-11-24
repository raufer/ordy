// SPDX-License-Identifier: MIT OR Apache-2.0
//! Puts in their order what a graph keeps of the outside of its files: the edges into external packages, and the missing imports.

use std::collections::BTreeSet;

use super::builder::Builder;
use super::error::BuildError;
use super::freeze::rank;
use crate::name::{after_dots, first_part, is_missing_name, is_one_part};
use crate::snapshot::EXTERNALS;

/// Returns whether the dotted `name` is one of `given`, the names that
/// give something, in their order.
fn gives(given: &[(&str, Option<u32>)], name: &str) -> bool {
    given
        .binary_search_by(|(held, _)| (*held).cmp(name))
        .is_ok()
}

/// The external packages' import roots in order, and the edges into them:
/// each by its file, its package and the byte of its hop word, in order.
type Entering<'given> = (Vec<&'given str>, Vec<(u32, u32, u8)>);

impl Builder {
    /// Returns the external packages' import roots in order, and the edges
    /// into them in theirs, each once; none where the packages are more
    /// than a snapshot holds. An import root is one part that is none of
    /// `given`, the names that give something.
    pub(super) fn entering(
        &self,
        files: &[Option<u32>],
        given: &[(&str, Option<u32>)],
    ) -> Result<Option<Entering<'_>>, BuildError> {
        let stranger = self
            .entering
            .iter()
            .filter(|(path, _, _)| rank(files, *path).is_none())
            .map(|(path, _, _)| self.paths.text(*path))
            .min();
        if let Some(path) = stranger {
            return Err(BuildError::External {
                path: path.to_owned(),
            });
        }
        let roots: BTreeSet<&str> = self.entering.iter().map(|(_, root, _)| &**root).collect();
        let roots: Vec<&str> = roots.into_iter().collect();
        let no_root = roots
            .iter()
            .find(|root| !is_one_part(root) || gives(given, root));
        if let Some(package) = no_root {
            return Err(BuildError::ImportRoot {
                package: (*package).to_owned(),
            });
        }
        if roots.len() > EXTERNALS {
            return Ok(None);
        }
        let mut edges: Vec<(u32, u32, u8)> = self
            .entering
            .iter()
            .filter_map(|(path, root, loads)| {
                let package = roots.binary_search(&&**root).ok()?;
                Some((
                    rank(files, *path)?,
                    u32::try_from(package).ok()?,
                    loads.byte(),
                ))
            })
            .collect();
        edges.sort_unstable();
        edges.dedup();
        Ok(Some((roots, edges)))
    }

    /// Returns the missing imports in order, each once: by their file,
    /// their name and the byte of their hop word. A name from the top is
    /// none of `given`, the names that give something, and its first part
    /// is one of them.
    pub(super) fn missed(
        &self,
        files: &[Option<u32>],
        paths: &[&str],
        given: &[(&str, Option<u32>)],
    ) -> Result<Vec<(u32, &str, u8)>, BuildError> {
        let stranger = self
            .missing
            .iter()
            .filter(|(path, _, _)| rank(files, *path).is_none())
            .map(|(path, _, _)| self.paths.text(*path))
            .min();
        if let Some(path) = stranger {
            return Err(BuildError::Missing {
                path: path.to_owned(),
            });
        }
        let mut missing: Vec<(u32, &str, u8)> = self
            .missing
            .iter()
            .filter_map(|(path, name, loads)| Some((rank(files, *path)?, &**name, loads.byte())))
            .collect();
        missing.sort_unstable();
        let fits = |name: &str| {
            let from_the_top = !after_dots(name).1;
            is_missing_name(name)
                && !(from_the_top && (gives(given, name) || !gives(given, first_part(name))))
        };
        if let Some((file, name, _)) = missing.iter().find(|(_, name, _)| !fits(name)) {
            let path = usize::try_from(*file).ok().and_then(|at| paths.get(at));
            return Err(BuildError::MissingName {
                path: path.copied().unwrap_or_default().to_owned(),
                name: (*name).to_owned(),
            });
        }
        missing.dedup();
        Ok(missing)
    }
}
