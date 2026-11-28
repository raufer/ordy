// SPDX-License-Identifier: MIT OR Apache-2.0
//! Puts the names in their order: what each dotted name gives, and each file's module name among them.

use super::builder::Builder;
use super::error::BuildError;
use super::freeze::{rank, twice};
use crate::name::{is_dotted, parent};

/// The dotted names that give something, in order, each once for each file
/// that it gives, in the files' order, or once with none for a package
/// with no file; and for each file, in the order of the paths, the place
/// among them of its module name with the file itself, or none.
pub(super) type Names<'given> = (Vec<(&'given str, Option<u32>)>, Vec<Option<u32>>);

impl Builder {
    /// Returns what the dotted names give, and each file's module name
    /// among them. A file's module name gives the file.
    pub(super) fn names(
        &self,
        files: &[Option<u32>],
        paths: &[&str],
    ) -> Result<Names<'_>, BuildError> {
        let by_file = self.own(files, paths)?;
        let stranger = self
            .given
            .iter()
            .filter_map(|(name, path)| Some((&**name, (*path)?)))
            .filter(|(_, path)| rank(files, *path).is_none())
            .map(|(name, path)| (name, self.paths.text(path)))
            .min();
        if let Some((module, path)) = stranger {
            return Err(BuildError::Gives {
                module: module.to_owned(),
                path: path.to_owned(),
            });
        }
        let said = self
            .given
            .iter()
            .map(|(name, path)| (&**name, path.and_then(|path| rank(files, path))));
        let own = by_file.iter().map(|(file, name)| (*name, Some(*file)));
        let mut given: Vec<(&str, Option<u32>)> = said.chain(own).collect();
        given.sort_unstable();
        given.dedup();
        // A name with a file stands after the same name with none, and
        // gives no package with no file.
        let files: Vec<bool> = (0..given.len())
            .map(|at| given.get(at + 1).zip(given.get(at)))
            .map(|pair| pair.is_some_and(|(next, here)| here.1.is_none() && next.0 == here.0))
            .collect();
        let mut files = files.into_iter();
        given.retain(|_| !files.next().unwrap_or_default());
        let held = |name: &str| given.binary_search_by(|(held, _)| (*held).cmp(name));
        let orphan = given
            .iter()
            .map(|(name, _)| *name)
            .find(|name| parent(name).is_some_and(|parent| held(parent).is_err()));
        if let Some(module) = orphan {
            return Err(BuildError::Unparented {
                module: module.to_owned(),
            });
        }
        let mut places = vec![None; paths.len()];
        for (file, name) in by_file {
            let place = given.binary_search(&(name, Some(file))).ok();
            let slot = usize::try_from(file).ok().and_then(|at| places.get_mut(at));
            if let Some(slot) = slot {
                *slot = place.and_then(|place| u32::try_from(place).ok());
            }
        }
        Ok((given, places))
    }

    /// Returns each file that was given a module name, with that name, in
    /// the order of the files.
    fn own(&self, files: &[Option<u32>], paths: &[&str]) -> Result<Vec<(u32, &str)>, BuildError> {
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
        let own = self.modules.iter().map(|(_, name)| &**name);
        let given = self.given.iter().map(|(name, _)| &**name);
        if let Some(module) = own.chain(given).filter(|name| !is_dotted(name)).min() {
            return Err(BuildError::EmptyPart {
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
        Ok(by_file)
    }
}
