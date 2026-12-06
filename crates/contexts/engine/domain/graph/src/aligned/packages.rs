// SPDX-License-Identifier: MIT OR Apache-2.0
//! The external packages of two graphs paired by their names (7.10 of `docs/spec/rules.md`).

use super::paired::Alignment;
use crate::id::{Base, ExternalId, Head};

/// The external packages of a base and a head paired: a package of the
/// base and one of the head where their names are the same, or where one
/// name is the other followed by more dotted parts and neither graph names
/// the other's package (7.10 of `docs/spec/rules.md`).
///
/// A package may be paired with more than one of the other graph's, as a
/// base's `google` with a head's `google.cloud` and `google.auth`, where
/// the head's codebase gained a namespace package `google`.
///
/// # Examples
///
/// ```
/// use ordy_graph::{Alignment, Base, Builder, Graph, Head, Kind, Loads};
///
/// let frozen = |packages: &[&str]| {
///     let mut builder = Builder::default();
///     builder.file("app.py", Kind::Source);
///     for package in packages {
///         if let Some((namespace, _)) = package.split_once('.') {
///             builder.package(namespace);
///         }
///         builder.external("app.py", package, Loads::AtImport, None);
///     }
///     builder.freeze()
/// };
/// let (old, new) = (frozen(&["google", "httpx"])?, frozen(&["google.cloud", "httpx"])?);
/// let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(&old), Graph::of(&new));
///
/// let packages = Alignment::of(base, head).packages();
/// let google = base.external("google").ok_or("the base names google")?;
///
/// let cloud = head.external("google.cloud").ok_or("the head names google.cloud")?;
/// assert_eq!(packages.heads(google).collect::<Vec<_>>(), [cloud]);
/// assert!(packages.one_to_one());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Packages {
    /// Each pair, the place of the base's package and of the head's, in
    /// the order of the base's and then the head's.
    by_base: Vec<(u32, u32)>,
    /// Each pair, the place of the head's package and of the base's, in
    /// the order of the head's and then the base's.
    by_head: Vec<(u32, u32)>,
}

impl Packages {
    /// Returns the head's packages paired with `package`, a package of the
    /// base, in the order of their names.
    pub fn heads(&self, package: ExternalId<Base>) -> impl Iterator<Item = ExternalId<Head>> + '_ {
        paired_with(&self.by_base, package.index()).map(ExternalId::new)
    }

    /// Returns the base's packages paired with `package`, a package of the
    /// head, in the order of their names.
    pub fn bases(&self, package: ExternalId<Head>) -> impl Iterator<Item = ExternalId<Base>> + '_ {
        paired_with(&self.by_head, package.index()).map(ExternalId::new)
    }

    /// Returns whether `base` and `head` are paired.
    #[must_use]
    pub fn pairs(&self, base: ExternalId<Base>, head: ExternalId<Head>) -> bool {
        self.by_base
            .binary_search(&(base.index(), head.index()))
            .is_ok()
    }

    /// Returns whether no package of either graph is paired with two of
    /// the other's.
    #[must_use]
    pub fn one_to_one(&self) -> bool {
        let single = |pairs: &[(u32, u32)]| {
            pairs
                .iter()
                .zip(pairs.iter().skip(1))
                .all(|(one, next)| one.0 != next.0)
        };
        single(&self.by_base) && single(&self.by_head)
    }
}

/// Returns the second place of each pair of `pairs`, in their order, whose
/// first place is `first`.
fn paired_with(pairs: &[(u32, u32)], first: u32) -> impl Iterator<Item = u32> + '_ {
    let from = pairs.partition_point(|(at, _)| *at < first);
    pairs
        .get(from..)
        .unwrap_or_default()
        .iter()
        .take_while(move |(at, _)| *at == first)
        .map(|(_, second)| *second)
}

/// Returns the place of `name` in `names`, a list in the order of its
/// texts' bytes.
fn place_of(names: &[&str], name: &str) -> Option<u32> {
    let at = names.binary_search(&name).ok()?;
    u32::try_from(at).ok()
}

impl Alignment<'_, '_> {
    /// Returns the external packages of the base and the head paired: by
    /// one merge of their names where the names are the same, and, for
    /// each package of one graph whose name the other does not name, by the
    /// names of the other's that extend it or that it extends: a pair that
    /// is not of one name is of a base's name that the head lacks and a
    /// head's that the base lacks, and so is found from the base's side.
    #[must_use]
    pub fn packages(&self) -> Packages {
        let (base, head) = (self.base, self.head);
        let olds: Vec<&str> = base
            .externals()
            .map(|package| base.external_name(package).unwrap_or_default())
            .collect();
        let news: Vec<&str> = head
            .externals()
            .map(|package| head.external_name(package).unwrap_or_default())
            .collect();
        let mut by_base = Vec::new();
        for (at, old) in olds.iter().enumerate() {
            let Ok(at) = u32::try_from(at) else {
                continue;
            };
            if let Some(to) = place_of(&news, old) {
                by_base.push((at, to));
                continue;
            }
            extended(&olds, &news, old, |to| by_base.push((at, to)));
        }
        by_base.sort_unstable();
        by_base.dedup();
        let mut by_head: Vec<(u32, u32)> = by_base.iter().map(|(at, to)| (*to, *at)).collect();
        by_head.sort_unstable();
        Packages { by_base, by_head }
    }
}

/// Gives `pair` the place in `theirs` of each name that extends `name`, a
/// name of `ours` that `theirs` lacks, by more dotted parts, or that
/// `name` so extends, where `ours` lacks that name: the shorter names by
/// each dotted prefix of `name`, and the longer ones as the run of `theirs`
/// that starts with `name` and a dot.
fn extended(ours: &[&str], theirs: &[&str], name: &str, mut pair: impl FnMut(u32)) {
    let mut cut = name.len();
    while let Some(dot) = name.get(..cut).and_then(|head| head.rfind('.')) {
        cut = dot;
        let shorter = name.get(..dot).unwrap_or_default();
        if let (Some(at), None) = (place_of(theirs, shorter), place_of(ours, shorter)) {
            pair(at);
        }
    }
    let prefix = format!("{name}.");
    let from = theirs.partition_point(|other| *other < prefix.as_str());
    for (at, longer) in theirs.iter().enumerate().skip(from) {
        if !longer.starts_with(&prefix) {
            break;
        }
        if let (Ok(at), None) = (u32::try_from(at), place_of(ours, longer)) {
            pair(at);
        }
    }
}
