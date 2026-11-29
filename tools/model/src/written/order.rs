// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's search order: the roots in the order in which they are tried for a name that the file writes, each with the projects that give it (2.36 of `docs/spec/graph.md`).

use super::codebase::{Codebase, TOP};
use super::names::under;
use super::roots::{Found, Rooted};

/// One place in which a part is looked up: a root or a package's folder,
/// with each project that gives the root that it stands under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Place {
    /// The folder.
    pub(super) folder: String,
    /// Each project that gives its root, by its place among the projects,
    /// with the root's place among the roots that the project gives: a
    /// root that two projects give is each one's own, where its own order of
    /// roots has it (2.36, 2.48).
    pub(super) givers: Vec<(usize, usize)>,
}

impl Place {
    /// Returns the place of this place's root among the roots that
    /// `project` gives, or `None` where the project does not give it.
    pub(super) fn place_in(&self, project: usize) -> Option<usize> {
        let given = self.givers.iter().find(|(giver, _)| *giver == project);
        given.map(|(_, place)| *place)
    }
}

/// The search order of one file (2.36).
pub(super) struct Order {
    /// The roots, each once, in the order in which they are tried.
    pub(super) places: Vec<Place>,
    /// The file's own project, where a project holds the file.
    pub(super) own: Option<usize>,
    /// Whether the roots were given, so that the order is the whole search
    /// order of every file.
    pub(super) given: bool,
}

/// Returns each root that `rooted` gives, in its order (1.17).
fn given_by(rooted: &Rooted) -> Vec<&String> {
    match rooted {
        Rooted::Stated { root, more, .. } => std::iter::once(root).chain(more).collect(),
        Rooted::Inferred { root, .. } | Rooted::PassedOver { root, .. } => vec![root],
    }
}

/// Returns the search order of the file `from` in `codebase` (2.36): the
/// roots that its own project gives, the deepest project that it stands
/// under, and then every other root in the codebase's order, each once,
/// with each project that gives it; or the roots in the order given, read
/// as one project's.
pub(super) fn order(from: &str, codebase: &Codebase) -> Order {
    let mut places: Vec<Place> = Vec::new();
    let mut tried = |folder: &String, project: usize, at: usize| match places
        .iter_mut()
        .find(|place| place.folder == *folder)
    {
        Some(place) if place.place_in(project).is_none() => place.givers.push((project, at)),
        Some(_) => {}
        None => places.push(Place {
            folder: folder.clone(),
            givers: vec![(project, at)],
        }),
    };
    match &codebase.found {
        Found::Given(folders) => {
            for (at, folder) in folders.iter().enumerate() {
                tried(folder, 0, at);
            }
            Order {
                places,
                own: Some(0),
                given: true,
            }
        }
        Found::Projects(projects) => {
            let depth = |folder: &String| if folder == TOP { 0 } else { folder.len() + 1 };
            let own = projects
                .iter()
                .enumerate()
                .filter(|(_, (folder, _))| under(folder, from).is_some())
                .max_by_key(|(_, (folder, _))| depth(folder))
                .map(|(at, _)| at);
            let mine = own.and_then(|at| Some((at, projects.get(at)?)));
            let all = projects.iter().enumerate();
            for (project, (_, rooted)) in mine.into_iter().chain(all) {
                for (at, root) in given_by(rooted).into_iter().enumerate() {
                    tried(root, project, at);
                }
            }
            Order {
                places,
                own,
                given: false,
            }
        }
    }
}
