// SPDX-License-Identifier: MIT OR Apache-2.0
//! Puts in their order what a graph keeps of the outside of its files: the edges into external packages, and the missing imports.

use std::collections::BTreeSet;

use super::builder::Builder;
use super::error::BuildError;
use super::freeze::rank;

/// The most external packages that a snapshot holds: 65,536.
const MOST: usize = 1 << 16;

/// The external packages' import roots in order, and the edges into them:
/// each by its file, its package and the byte of its hop word, in order.
type Entering<'given> = (Vec<&'given str>, Vec<(u32, u32, u8)>);

impl Builder {
    /// Returns the external packages' import roots in order, and the edges
    /// into them in theirs, each once; none where the packages are more
    /// than a snapshot holds.
    pub(super) fn entering(
        &self,
        files: &[Option<u32>],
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
        if roots.len() > MOST {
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
    /// their name and the byte of their hop word.
    pub(super) fn missed(&self, files: &[Option<u32>]) -> Result<Vec<(u32, &str, u8)>, BuildError> {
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
        missing.dedup();
        Ok(missing)
    }
}
