// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a codebase holds in each folder, and what one part of a dotted name is in the places where it is looked up, by what it is in each (2.19, 2.20 and 2.38 to 2.50 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use facts::{Defined, Facts, Guard, Within};

use super::codebase::{Codebase, TOP};
use super::names::writable;
use super::order::{Givers, Order, Place, Searched, orders};

/// The name that an `__init__.py` binds where it extends its path (2.37).
const PATH: &str = "__path__";

/// What a folder holds under one name: the three things that a part may
/// be there (2.19).
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    /// The `__init__.py` of the folder of that name.
    init: Option<usize>,
    /// The module of that name.
    module: Option<usize>,
    /// The folder of that name, under which a file stands.
    folder: Option<u32>,
}

/// What a part is in one place (2.19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// A package whose `__init__.py` does not extend its path.
    Regular(usize),
    /// A package whose `__init__.py` extends its path (2.37).
    Extends(usize),
    /// A module, which is no package.
    Module(usize),
    /// A folder with no `__init__.py`, under which a file stands.
    Folder,
}

/// What a part is in one place, with the place of its own folder.
type Standing = (Place, Stands);

/// How far the order of a namespace package's portions is known (2.40,
/// 2.43 to 2.46).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum First {
    /// Its first place stands first on every path: it is the portion of
    /// the one `__init__.py` that decided the part, or, for folders with
    /// no `__init__.py`, the one inside such a first portion.
    Decided,
    /// Which portion stands first is not known: several `__init__.py`
    /// bear the name of the package, or of a namespace package around it,
    /// and Python runs one of them by the order of its path, which is not
    /// taken.
    NotKnown,
    /// No `__init__.py` decides: the places stand in the search order.
    Searched,
}

/// One part of a dotted name, as one reading takes it (2.20, 2.38, 2.41 to 2.48).
#[derive(Clone, Debug)]
pub(super) struct Part {
    /// Where the next part is looked up: a regular package's folder, a
    /// namespace package's portions in their order, and nowhere for a
    /// module.
    pub(super) places: Rc<[Place]>,
    /// The files that the part gives, by their places in the codebase's
    /// list.
    pub(super) files: Rc<[usize]>,
    /// Whether the part is a namespace package.
    pub(super) namespace: bool,
    /// How far the order of its places is known.
    pub(super) first: First,
    /// Whether a folder outside the codebase may hold a part that it
    /// lacks: it is a namespace package, and so is each package above it,
    /// up to the first part of the name (2.26). Inside a regular package
    /// every portion stands in that package's one folder, and none does.
    pub(super) reaches_outside: bool,
}

impl Part {
    /// Returns the roots as what a first part is looked up in: `places`,
    /// a file's search order.
    pub(super) fn roots(places: Rc<[Place]>) -> Self {
        Self {
            places,
            files: Rc::from([]),
            namespace: false,
            first: First::Searched,
            reaches_outside: true,
        }
    }
}

/// The files and the folders of a codebase, and each file's search order:
/// what a dotted name is looked up in.
pub(super) struct Lookup<'given> {
    /// Each file's place in the codebase's list, by its path: the first
    /// place of a path given twice.
    files: BTreeMap<&'given str, usize>,
    /// For each folder under which a file stands, the top first, what it
    /// holds under each name.
    folders: Vec<BTreeMap<&'given str, Held>>,
    /// Whether each file, by its place, binds `__path__` at its top level
    /// by an assignment (2.37).
    extends: Vec<bool>,
    /// The codebase's roots, in their order.
    roots: Vec<String>,
    /// The search orders: one where roots are given, and else one for
    /// each project that holds a file.
    orders: Vec<Order>,
    /// Each file's search order, by the file's place.
    own: Vec<usize>,
    /// Who gives each root.
    givers: Givers,
}

/// Returns whether the file of `facts` binds `__path__` at its top level
/// by an assignment, plain, annotated or augmented, outside the body of a
/// function, of a class and of an `if TYPE_CHECKING:` (2.37).
fn extends(facts: &Facts) -> bool {
    facts.definitions.iter().any(|definition| {
        definition.name == PATH
            && definition.defined == Defined::Assignment
            && !facts.within(definition.within).iter().any(|around| {
                matches!(around, Within::Body(_) | Within::Guard(Guard::TypeChecking))
            })
    })
}

/// The folders of a codebase while they are numbered: each folder's
/// number by its path, the top's under the empty path, and what each
/// holds.
#[derive(Default)]
struct Folders<'given> {
    /// Each folder's number, by its path.
    numbers: BTreeMap<&'given str, u32>,
    /// What each folder holds under each name.
    held: Vec<BTreeMap<&'given str, Held>>,
}

impl<'given> Folders<'given> {
    /// Returns what the folder numbered `folder` holds under `name`, to be
    /// changed.
    fn held(&mut self, folder: u32, name: &'given str) -> Option<&mut Held> {
        let at = usize::try_from(folder).ok()?;
        Some(self.held.get_mut(at)?.entry(name).or_default())
    }

    /// Puts the file at `path`, the file `place` of the codebase, in its
    /// folders: each folder on its path under its name in the folder
    /// above, and the file as its folder's `__init__.py` or as a module.
    fn put(&mut self, path: &'given str, place: usize) {
        let (mut folder, mut above) = (0_u32, None);
        let mut rest = path;
        while let Some((name, after)) = rest.split_once('/') {
            let length = path.len() - after.len() - 1;
            let here = path.get(..length).unwrap_or_default();
            let fresh = u32::try_from(self.held.len()).unwrap_or(u32::MAX);
            let number = *self.numbers.entry(here).or_insert(fresh);
            if number == fresh {
                self.held.push(BTreeMap::new());
            }
            if let Some(held) = self.held(folder, name) {
                held.folder = Some(number);
            }
            above = Some((folder, name));
            folder = number;
            rest = after;
        }
        if rest == "__init__.py" {
            if let Some(held) = above.and_then(|(above, name)| self.held(above, name)) {
                held.init = Some(place);
            }
        } else if let Some(module) = rest.strip_suffix(".py").filter(|name| !name.is_empty())
            && let Some(held) = self.held(folder, module)
        {
            held.module = Some(place);
        }
    }
}

impl<'given> Lookup<'given> {
    /// Returns the lookup of `codebase`.
    pub(super) fn of(codebase: &Codebase<'given>) -> Self {
        let mut files = BTreeMap::new();
        let mut folders = Folders::default();
        folders.numbers.insert("", 0);
        folders.held.push(BTreeMap::new());
        for (place, file) in codebase.files.iter().enumerate() {
            if *files.entry(file.path).or_insert(place) == place {
                folders.put(file.path, place);
            }
        }
        let number = |root: &str| {
            let path = if root == TOP { "" } else { root };
            folders.numbers.get(path).copied()
        };
        let Searched {
            orders,
            own,
            givers,
        } = orders(codebase, &number);
        Self {
            files,
            extends: codebase
                .files
                .iter()
                .map(|file| extends(file.facts))
                .collect(),
            roots: codebase
                .found
                .roots()
                .into_iter()
                .map(|root| root.folder)
                .collect(),
            orders,
            own,
            givers,
            folders: folders.held,
        }
    }

    /// Returns the place in the codebase's list of the file at `path`:
    /// the first place of a path given twice.
    pub(super) fn first(&self, path: &str) -> Option<usize> {
        self.files.get(path).copied()
    }

    /// Returns the codebase's roots, in their order.
    pub(super) fn roots(&self) -> &[String] {
        &self.roots
    }

    /// Returns the search orders, each the order of one project's files,
    /// or the one order given.
    pub(super) fn orders(&self) -> &[Order] {
        &self.orders
    }

    /// Returns which of the search orders is that of the file at `place`
    /// in the codebase's list.
    pub(super) fn order_of(&self, place: usize) -> usize {
        self.own.get(place).copied().unwrap_or_default()
    }

    /// Returns the names that the folders of `places` hold, each once, in
    /// order: every part that may be something in one of them.
    pub(super) fn held_in(&self, places: &[Place]) -> BTreeSet<&'given str> {
        places
            .iter()
            .filter_map(|place| self.folders.get(usize::try_from(place.folder).ok()?))
            .flat_map(BTreeMap::keys)
            .copied()
            .collect()
    }

    /// Returns what `part` is in `place` (2.19): the package
    /// `part/__init__.py`, regular or one that extends its path; or else
    /// the module `part.py`; or else a folder under which a file stands;
    /// and none where the place holds none of them. With it stands the
    /// place of the part's own folder, under the same root.
    fn stands(&self, place: Place, part: &str) -> Option<Standing> {
        let held = self
            .folders
            .get(usize::try_from(place.folder).ok()?)?
            .get(part)?;
        let stands = if let Some(init) = held.init {
            if self.extends.get(init).copied().unwrap_or_default() {
                Stands::Extends(init)
            } else {
                Stands::Regular(init)
            }
        } else if let Some(module) = held.module {
            Stands::Module(module)
        } else {
            held.folder.map(|_| Stands::Folder)?
        };
        let folder = held.folder.unwrap_or(u32::MAX);
        let root = place.root;
        Some((Place { folder, root }, stands))
    }

    /// Returns the place of the root of `place` among the roots that
    /// `project` gives, or none where that project does not give it.
    fn place_in(&self, place: Place, project: u32) -> Option<u32> {
        let givers = self.givers.get(usize::try_from(place.root).ok()?)?;
        let given = givers.iter().find(|(giver, _)| *giver == project);
        given.map(|(_, at)| *at)
    }

    /// Returns, for each project that gives the root of one of `holders`,
    /// the one that the project's own roots give first, in their order, each
    /// once, in the projects' order (2.48): a root that two projects give
    /// counts for each, where its own order of roots has it.
    fn copies(&self, holders: &[Standing]) -> Vec<Standing> {
        let givers = |held: &Standing| {
            let root = usize::try_from(held.0.root).ok();
            root.and_then(|root| self.givers.get(root))
        };
        let projects: BTreeSet<u32> = holders
            .iter()
            .filter_map(givers)
            .flat_map(|givers| givers.iter().map(|(project, _)| *project))
            .collect();
        let mut copies: Vec<Standing> = Vec::new();
        for project in projects {
            let at = |held: &Standing| self.place_in(held.0, project);
            let own = holders.iter().copied().filter(|held| at(held).is_some());
            if let Some(first) = own.min_by_key(at)
                && !copies.contains(&first)
            {
                copies.push(first);
            }
        }
        copies
    }

    /// Returns the readings of a part that `holders` hold as a package or
    /// a module, none of them in a first portion that is known, `top`
    /// being the first of them in the order of the places and `within`
    /// what is known of that order (2.20, 2.44 to 2.48). The own project's first
    /// holder decides what the part is, or `top` where it holds none, and
    /// a package that extends its path is a namespace package over
    /// `seen`. A module or a regular package is read once, closed there;
    /// save where which portion stands first is not known, and then once
    /// for each holder, the own project's first; and save where the own
    /// project holds none, and then once for each project's own first.
    fn among(&self, order: &Order, within: First, seen: &[Standing], top: Standing) -> Vec<Part> {
        let holders: Vec<Standing> = seen.iter().copied().filter(holds).collect();
        let of_own = |held: &Standing| order.own.and_then(|own| self.place_in(held.0, own));
        let mine = || {
            holders
                .iter()
                .copied()
                .filter(|held| of_own(held).is_some())
        };
        let own = mine().min_by_key(of_own);
        let decides = own.unwrap_or(top);
        if matches!(decides.1, Stands::Extends(_)) {
            let package = namespace(seen, decides);
            return vec![if order.given { alone(package) } else { package }];
        }
        let each: Vec<Standing> = if within == First::NotKnown {
            let others = holders
                .iter()
                .copied()
                .filter(|held| of_own(held).is_none());
            mine().chain(others).collect()
        } else if own.is_none() {
            self.copies(&holders)
        } else {
            Vec::new()
        };
        match each.as_slice() {
            [] => vec![closed(decides)],
            [one] => vec![closed(*one)],
            _ => each.into_iter().map(closed).collect(),
        }
    }

    /// Returns what `part` is in the places of `within`, the roots or the
    /// package that the part before it gave, one part for each reading
    /// (2.19, 2.20, 2.38, 2.42 to 2.46). Where the first portion of `within` is
    /// known and holds a package or a module of the part, that one is
    /// taken, alone. Otherwise the readings are those of `among`; where
    /// no place holds a package or a module, the folders are one package
    /// with no file; and where no place holds anything, or the part is
    /// `__init__` or one that no import statement can write, there is no
    /// reading.
    pub(super) fn part_in(&self, order: &Order, within: &Part, part: &str) -> Vec<Part> {
        if part == "__init__" || !writable(part) {
            return Vec::new();
        }
        let held = |place: &Place| self.stands(*place, part);
        let seen: Vec<Standing> = within.places.iter().filter_map(held).collect();
        let lead = match (within.first, within.places.first()) {
            (First::Decided, Some(place)) => held(place),
            _ => None,
        };
        let mut taken = if let Some(lead) = lead.filter(holds) {
            vec![if matches!(lead.1, Stands::Extends(_)) {
                alone(namespace(&seen, lead))
            } else {
                closed(lead)
            }]
        } else if let Some(top) = seen.iter().copied().find(holds) {
            self.among(order, within.first, &seen, top)
        } else if seen.is_empty() {
            Vec::new()
        } else {
            // Folders inside a package stand in the order of its portions:
            // their first is known where that package's is and holds one.
            let unled = within.first == First::Decided && lead.is_none();
            let first = if unled { First::Searched } else { within.first };
            vec![folders(&seen, first)]
        };
        for part in &mut taken {
            part.reaches_outside = part.namespace && within.reaches_outside;
        }
        taken
    }
}

/// Returns whether `held` is a package or a module, and no folder with no
/// `__init__.py`.
fn holds(held: &Standing) -> bool {
    held.1 != Stands::Folder
}

/// Returns the part that closes its name in the one place of `held`
/// (2.20): a module, or a package read as its one folder.
fn closed(held: Standing) -> Part {
    let (place, stands) = held;
    let (places, files): (Rc<[Place]>, Rc<[usize]>) = match stands {
        Stands::Regular(init) | Stands::Extends(init) => (Rc::from([place]), Rc::from([init])),
        Stands::Module(module) => (Rc::from([]), Rc::from([module])),
        Stands::Folder => (Rc::from([place]), Rc::from([])),
    };
    Part {
        places,
        files,
        namespace: stands == Stands::Folder,
        first: First::Searched,
        reaches_outside: false,
    }
}

/// Returns the namespace package whose `__init__.py` in `decides` extends
/// its path (2.38): its portion there first, and then its portion in each
/// other place of `seen` where the part is a package or a folder with no
/// `__init__.py`, in their order. It gives each `__init__.py` of its
/// portions (2.41), and its own first portion is known where one
/// `__init__.py` bears its name.
fn namespace(seen: &[Standing], decides: Standing) -> Part {
    let mut places = Vec::new();
    let mut files = Vec::new();
    let others = seen.iter().copied().filter(|held| *held != decides);
    for (place, stands) in std::iter::once(decides).chain(others) {
        match stands {
            Stands::Regular(init) | Stands::Extends(init) => files.push(init),
            Stands::Folder => {}
            Stands::Module(_) => continue,
        }
        places.push(place);
    }
    Part {
        places: places.into(),
        first: if files.len() == 1 {
            First::Decided
        } else {
            First::NotKnown
        },
        files: files.into(),
        namespace: true,
        reaches_outside: false,
    }
}

/// Returns the namespace package `package` as it is where the one
/// `__init__.py` that decided it is known to run, as on a path that is
/// given or in a first portion that is known: it gives that file alone,
/// and its portion stands first (2.40, 2.43).
fn alone(mut package: Part) -> Part {
    package.files = package.files.iter().copied().take(1).collect();
    package.first = First::Decided;
    package
}

/// Returns the package with no file that the folders of `seen` are, none
/// of them a package or a module (2.20): one namespace package over them,
/// in the order of the places that they stand in, of which `first` says
/// what is known.
fn folders(seen: &[Standing], first: First) -> Part {
    Part {
        places: seen.iter().map(|held| held.0).collect(),
        files: Rc::from([]),
        namespace: true,
        first,
        reaches_outside: false,
    }
}
