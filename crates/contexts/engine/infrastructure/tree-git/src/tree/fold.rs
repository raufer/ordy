// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which spellings of a name a repository holds to be one name.

use std::borrow::Cow;

/// The name of a repository's own folder, which no path of a working tree
/// holds as a part: by these bytes, and in any case of its letters where
/// the repository ignores case, as git itself passes it over.
pub(super) const OWN: &[u8] = b".git";

/// The name of the file in which a folder states its own exclude rules:
/// by these bytes, and in any case of its letters where the repository
/// ignores case, as a disk that folds case gives it to git.
const RULES: &[u8] = b".gitignore";

/// Says which spellings of a name the repository holds to be one name, as
/// its `core.ignoreCase` and `core.precomposeUnicode` state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Fold {
    /// Whether two names that differ by the case of ASCII letters are one.
    pub(super) case: bool,
    /// Whether a name and its precomposed form are one.
    pub(super) composed: bool,
}

impl Fold {
    /// Returns whether no two spellings are held to be one name.
    pub(super) const fn none(self) -> bool {
        !self.case && !self.composed
    }

    /// Returns whether `name` names a repository's own folder.
    pub(super) fn own(self, name: &[u8]) -> bool {
        name == OWN || (self.case && name.eq_ignore_ascii_case(OWN))
    }

    /// Returns the one of `names`, a folder's names, that is the file of
    /// its own exclude rules: the name by its exact bytes, or, where the
    /// folder lists none and the repository ignores case, the first in
    /// their order that is the name in another case.
    pub(super) fn rules_among(self, names: &[Vec<u8>]) -> Option<&[u8]> {
        let exactly = names.iter().find(|name| name.as_slice() == RULES);
        let listed = exactly.or_else(|| {
            let in_any_case = |name: &&Vec<u8>| self.case && name.eq_ignore_ascii_case(RULES);
            names.iter().find(in_any_case)
        });
        listed.map(Vec::as_slice)
    }

    /// Returns the name `name` as the repository holds it: precomposed,
    /// where the repository precomposes names, and in its own case.
    fn held(self, name: &[u8]) -> Cow<'_, [u8]> {
        if self.composed
            && !name.is_ascii()
            && let Ok(text) = std::str::from_utf8(name)
            && let Cow::Owned(composed) = gix::utils::str::precompose(text.into())
        {
            return Cow::Owned(composed.into_bytes());
        }
        Cow::Borrowed(name)
    }

    /// Returns what every spelling of the name `name` folds to.
    pub(super) fn key(self, name: &[u8]) -> Vec<u8> {
        let mut key = self.held(name).into_owned();
        if self.case {
            key.make_ascii_lowercase();
        }
        key
    }

    /// Returns what every spelling of the path `path` folds to, part by
    /// part.
    pub(super) fn path_key(self, path: &[u8]) -> Cow<'_, [u8]> {
        if self.none() {
            return Cow::Borrowed(path);
        }
        let parts: Vec<Vec<u8>> = path
            .split(|byte| *byte == b'/')
            .map(|part| self.key(part))
            .collect();
        Cow::Owned(parts.join(&b'/'))
    }

    /// Returns the path `path` as the repository holds it, part by part:
    /// what its exclude rules are asked with, as git asks them.
    pub(super) fn path_held(self, path: &[u8]) -> Cow<'_, [u8]> {
        if !self.composed || path.is_ascii() {
            return Cow::Borrowed(path);
        }
        let parts: Vec<Cow<'_, [u8]>> = path
            .split(|byte| *byte == b'/')
            .map(|part| self.held(part))
            .collect();
        Cow::Owned(parts.join(&b'/'))
    }
}
