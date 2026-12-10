// SPDX-License-Identifier: MIT OR Apache-2.0
//! The missing imports whose file would stand at a path that the repository's own ignore rules ignore, kept beside a builder's content and not frozen (2.68 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use super::builder::Builder;
use crate::edge::Loads;

/// A missing import whose file would stand at a path that the
/// repository's own ignore rules ignore, with that path (2.68 of
/// `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ignored {
    /// The path of the file whose statements write it.
    pub file: String,
    /// Its name, as the graph keeps it.
    pub name: String,
    /// The hop word of where its statements stand.
    pub loads: Loads,
    /// The first path, in the order of the paths, at which the file of its
    /// missing part would stand and that the rules ignore.
    pub at: String,
}

impl Builder {
    /// Gives that the missing import of the file at `path`, named `name`
    /// at the hop word `loads`, has its file at `at`, a path that the
    /// repository's own ignore rules ignore. One given twice keeps the
    /// first path in the order of the paths.
    pub fn ignored_at(&mut self, path: &str, name: &str, loads: Loads, at: &str) {
        self.ignoring.push(Ignored {
            file: path.to_owned(),
            name: name.to_owned(),
            loads,
            at: at.to_owned(),
        });
    }

    /// Returns each missing import given as one whose file would stand at
    /// an ignored path, once, with the first such path, in the order of
    /// its file, its name and its hop word.
    #[must_use]
    pub fn ignored(&self) -> Vec<Ignored> {
        let mut first: BTreeMap<(&str, &str, Loads), &str> = BTreeMap::new();
        for given in &self.ignoring {
            let kept = first
                .entry((&given.file, &given.name, given.loads))
                .or_insert(&given.at);
            if given.at.as_str() < *kept {
                *kept = &given.at;
            }
        }
        first
            .into_iter()
            .map(|((file, name, loads), at)| Ignored {
                file: file.to_owned(),
                name: name.to_owned(),
                loads,
                at: at.to_owned(),
            })
            .collect()
    }
}
