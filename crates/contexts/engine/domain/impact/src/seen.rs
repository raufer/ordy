// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a recording shows that a change touches: which uses of each touched path the change touches, by whom, and the edges of the mechanism `recorded` that they join to the walk.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Base, Certainty, FileId, Graph, Head, Set};

use crate::change::tests;
use crate::recording::{Actor, Recording, Use, Used};
use crate::walk::followed;

/// The path under which a recording holds the uses of an actor that listed
/// every path at once.
const WHOLE: &str = "**";

/// The path of the top folder, as a recording writes it.
const TOP: &str = ".";

/// How a change touches a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Touch {
    /// Both sides hold the path, with other bytes or as another kind of
    /// entry.
    Edited,
    /// The head holds the path and the base does not.
    Added,
    /// The base holds the path and the head does not.
    Removed,
}

/// The paths that a change touches, of every kind of file, each with how,
/// and the folders whose entries it touches.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Touches {
    /// Each path that the change touches, with how.
    pub(crate) paths: BTreeMap<String, Touch>,
    /// Each folder whose entries the change touches, with the paths added or
    /// removed that touch them.
    pub(crate) folders: BTreeMap<String, BTreeSet<String>>,
}

impl Touches {
    /// Returns the paths that a change touches as `paths` says, and the
    /// folders whose entries it touches: of a path added or removed, its
    /// folder, and each folder above it up to the first that the other side
    /// holds, as `held` says whether the side that lacks the path holds a
    /// folder; the top, `.`, both hold, and `held` is not asked of it.
    #[must_use]
    pub fn new(
        paths: impl IntoIterator<Item = (String, Touch)>,
        held: impl Fn(&str, Touch) -> bool,
    ) -> Self {
        let paths: BTreeMap<String, Touch> = paths.into_iter().collect();
        let mut folders: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (path, touch) in &paths {
            if *touch == Touch::Edited {
                continue;
            }
            let mut at = path.as_str();
            loop {
                let folder = at.rsplit_once('/').map_or(TOP, |(folder, _)| folder);
                folders
                    .entry(folder.to_owned())
                    .or_default()
                    .insert(path.clone());
                if folder == TOP || held(folder, *touch) {
                    break;
                }
                at = folder;
            }
        }
        Self { paths, folders }
    }

    /// Returns each path that the change touches, with how, in the order of
    /// the paths.
    pub fn paths(&self) -> impl Iterator<Item = (&str, Touch)> {
        self.paths
            .iter()
            .map(|(path, touch)| (path.as_str(), *touch))
    }
}

/// The head's tests, each with its file on the base where the base holds it.
type Suite<'a> = [(&'a str, Option<FileId<Base>>)];

/// Returns whether a change that touches a path as `touch` touches its use
/// `used`, `opened` saying whether an actor opened or loaded the path:
/// opening and loading by its contents and its existence; checking by its
/// existence, and by its contents too where nobody opened or loaded the
/// path, as `path` says. Listing is touched by a folder's entries, and is
/// asked apart.
fn is_touched(touch: Touch, used: Use, path: &Used<'_>) -> bool {
    let opened = !path.of(Use::Opened).is_empty() || !path.of(Use::Loaded).is_empty();
    match used {
        Use::Opened | Use::Loaded => true,
        Use::Checked => !opened || !matches!(touch, Touch::Edited),
        Use::Listed => false,
    }
}

/// Who a recorded use joins to the walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum By {
    /// A file of the base, a test or a file of the codebase.
    File(FileId<Base>),
    /// A folder's tests, by the folder's place in [`Seen::folders`].
    Folder(usize),
}

/// What a recording shows of one change against one base: the edges that it
/// joins to the walk, the touched paths that the base holds no file at with
/// who used them, and what the run as a whole touched.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    /// For each file of the base, who the recording shows loading it, or
    /// using it where the change touches the use: each an edge of the
    /// mechanism `recorded` into the file.
    pub(crate) into: BTreeMap<FileId<Base>, Vec<By>>,
    /// Each touched path, or folder whose entries are touched, that the base
    /// holds no file at, with who made a use of it that the change touches,
    /// and whether it is a list, of a folder or of every path, in the order
    /// of the paths.
    pub(crate) beyond: Vec<(String, Vec<By>, bool)>,
    /// For each folder actor, its path and the files of the base that are
    /// the head's tests beneath it.
    pub(crate) folders: Vec<(String, Vec<FileId<Base>>)>,
    /// Each touched path whose use by the run as a whole the change touches.
    pub(crate) ran: BTreeSet<String>,
    /// The files of the base that the run as a whole loaded.
    pub(crate) run_loads: Vec<FileId<Base>>,
    /// Each touched path that a touched use explains: one by an actor that
    /// owes a test, a list of the whole tree apart.
    pub(crate) explained: BTreeSet<String>,
    /// How many loads of a file of the base by a test or a folder that
    /// joins the walk no static edge explains, as [`Seen::unmodelled`]
    /// counts them.
    pub(crate) unmodelled: usize,
}

impl Seen {
    /// Returns what `recording` shows of the change that `touches` says,
    /// against the base `base` of the head `head`: each actor read as a file
    /// of the base, a folder as the head's tests beneath it that the base
    /// holds, and the run apart; an actor that the base does not hold joins
    /// nothing. `reached` says whether a test of the head reaches a file of
    /// the base.
    pub(crate) fn of(
        recording: &Recording,
        touches: &Touches,
        (base, head): (&Graph<'_, Base>, &Graph<'_, Head>),
        reached: &dyn Fn(FileId<Base>) -> bool,
    ) -> Self {
        let suite: Vec<(&str, Option<FileId<Base>>)> = tests(head)
            .map(|(_, path)| (path, base.file(path)))
            .collect();
        let mut seen = Self::default();
        let actors = &recording.recorded().actors;
        let who: Vec<Option<Who>> = actors
            .iter()
            .map(|actor| seen.read(actor, (base, &suite), reached))
            .collect();
        let actor = |place: &u32| {
            let at = usize::try_from(*place).ok()?;
            Some((who.get(at).copied().flatten()?, actors.get(at)?))
        };
        let who = |place: &u32| actor(place).map(|(who, _)| who);
        let mut loads: Vec<(By, FileId<Base>)> = Vec::new();
        for used in recording.paths() {
            let Some(to) = base.file(used.path) else {
                continue;
            };
            for place in used.of(Use::Loaded) {
                match actor(place) {
                    Some((Who::By(by, _), Actor::Test(_) | Actor::Folder(_))) => {
                        seen.into.entry(to).or_default().push(by);
                        loads.push((by, to));
                    }
                    Some((Who::By(by, _), Actor::File(_) | Actor::Run)) => {
                        seen.into.entry(to).or_default().push(by);
                    }
                    Some((Who::Run, _)) => seen.run_loads.push(to),
                    None => {}
                }
            }
        }
        seen.unmodelled = seen.unmodelled(&loads, base);
        for (path, touch) in touches.paths() {
            let mut users: Vec<Who> = Vec::new();
            if let Some(used) = recording.used(path) {
                for used_as in [Use::Opened, Use::Checked] {
                    if is_touched(touch, used_as, &used) {
                        users.extend(used.of(used_as).iter().filter_map(who));
                    }
                }
                if base.file(path).is_none() {
                    users.extend(used.of(Use::Loaded).iter().filter_map(who));
                }
            }
            seen.joined((path, false), &users, base);
            if users.iter().any(Who::owes) {
                seen.explained.insert(path.to_owned());
            }
        }
        for (folder, paths) in &touches.folders {
            let listed = recording
                .used(folder)
                .map_or(&[][..], |used| used.of(Use::Listed));
            let users: Vec<Who> = listed.iter().filter_map(who).collect();
            seen.joined((folder, true), &users, base);
            if users.iter().any(Who::owes) {
                seen.explained.extend(paths.iter().cloned());
            }
        }
        if touches.paths().any(|(_, touch)| touch != Touch::Edited) {
            let listed = recording
                .used(WHOLE)
                .map_or(&[][..], |used| used.of(Use::Listed));
            let users: Vec<Who> = listed.iter().filter_map(who).collect();
            seen.joined((WHOLE, true), &users, base);
        }
        seen.beyond.sort_by(|(one, ..), (other, ..)| one.cmp(other));
        seen
    }

    /// Returns `actor` as the walk reads it, the head's tests being `suite`,
    /// each with its file on the base where the base holds it: none for a
    /// test that is no test of the head or that the base does not hold, or
    /// a file that the base does not hold; a folder is held in
    /// [`Seen::folders`].
    fn read(
        &mut self,
        actor: &Actor,
        (base, suite): (&Graph<'_, Base>, &Suite<'_>),
        reached: &dyn Fn(FileId<Base>) -> bool,
    ) -> Option<Who> {
        match actor {
            Actor::Run => Some(Who::Run),
            Actor::Test(path) => {
                let (_, file) = suite.iter().find(|(test, _)| test == path)?;
                Some(Who::By(By::File((*file)?), true))
            }
            Actor::File(path) => {
                let file = base.file(path)?;
                Some(Who::By(By::File(file), reached(file)))
            }
            Actor::Folder(folder) => {
                let beneath: Vec<&(&str, Option<FileId<Base>>)> = suite
                    .iter()
                    .filter(|(test, _)| {
                        let rest = test.strip_prefix(folder.as_str());
                        folder == TOP || rest.is_some_and(|rest| rest.starts_with('/'))
                    })
                    .collect();
                let tests = beneath.iter().filter_map(|(_, file)| *file).collect();
                self.folders.push((folder.clone(), tests));
                Some(Who::By(
                    By::Folder(self.folders.len() - 1),
                    !beneath.is_empty(),
                ))
            }
        }
    }

    /// Returns how many of `loads`, each a file of `base` that a test or a
    /// folder loaded as the recording shows, no static edge explains: no
    /// chain of edges of `base`, certain or possible, by the mechanisms and
    /// hop words that the walk follows, goes from the test, or from a test
    /// beneath the folder, to the file. A folder with no test beneath it
    /// explains none of its loads. The count widens nothing (section 4 of
    /// `docs/spec/impact.md`).
    fn unmodelled(&self, loads: &[(By, FileId<Base>)], base: &Graph<'_, Base>) -> usize {
        let loaded: BTreeSet<FileId<Base>> = loads.iter().map(|(_, to)| *to).collect();
        let loaded: Vec<FileId<Base>> = loaded.into_iter().collect();
        let columns: Vec<Set<Base>> = loaded
            .iter()
            .map(|file| Set::of_files([*file], []))
            .collect();
        let closure = base
            .view(Certainty::Possible, &followed())
            .closure(&columns);
        let explained = |(by, to): &&(By, FileId<Base>)| {
            let from = match by {
                By::File(file) => std::slice::from_ref(file),
                By::Folder(at) => self.folders.get(*at).map_or(&[][..], |(_, tests)| tests),
            };
            loaded
                .binary_search(to)
                .is_ok_and(|column| from.iter().any(|file| closure.reaches(*file, column)))
        };
        loads.iter().filter(|load| !explained(load)).count()
    }

    /// Joins to the walk a use of `path` that the change touches by each of
    /// `users`, `listed` whether it is a list: an edge into the file of the
    /// base at `path`, or a path that the base holds no file at; the run's
    /// apart.
    fn joined(&mut self, (path, listed): (&str, bool), users: &[Who], base: &Graph<'_, Base>) {
        let by: Vec<By> = users
            .iter()
            .filter_map(|user| match user {
                Who::By(by, _) => Some(*by),
                Who::Run => None,
            })
            .collect();
        if users.contains(&Who::Run) {
            self.ran.insert(path.to_owned());
        }
        if by.is_empty() {
            return;
        }
        match base.file(path) {
            Some(file) if !listed => self.into.entry(file).or_default().extend(by),
            Some(_) | None => self.beyond.push((path.to_owned(), by, listed)),
        }
    }
}

/// An actor as the walk reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    /// One who joins the walk, and whether a test of the head is owed by
    /// what it uses: a test of the head, a folder with a test beneath it, or
    /// a file that a test reaches.
    By(By, bool),
    /// The run as a whole, which owes every test.
    Run,
}

impl Who {
    /// Returns whether what the actor uses owes a test.
    const fn owes(&self) -> bool {
        match self {
            Self::By(_, owes) => *owes,
            Self::Run => true,
        }
    }
}
