// SPDX-License-Identifier: MIT OR Apache-2.0
//! Small codebases of two to four projects, drawn as the reference model draws those that it reads on every order of their roots: the projects' names and the order in which the codebase lists them, how they are rooted, what each root holds of one first part and of one part under it, and one import statement for each file that asks.

use std::num::NonZeroU32;

use fastrand::Rng;
use model::{Imported, Origin};
use ordy_graph::LazyMode;

use super::{Layout, Projects, Stands, Statement, Written};

/// What a root holds of a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holds {
    /// Nothing.
    Nothing,
    /// A folder with no `__init__.py`.
    Folder,
    /// A module.
    Module,
    /// A regular package.
    Regular,
    /// A package whose `__init__.py` extends its path.
    Extends,
}

/// What a root holds of the first part, by its weights.
const FIRST: [Holds; 12] = [
    Holds::Nothing,
    Holds::Folder,
    Holds::Folder,
    Holds::Module,
    Holds::Module,
    Holds::Regular,
    Holds::Regular,
    Holds::Regular,
    Holds::Extends,
    Holds::Extends,
    Holds::Extends,
    Holds::Extends,
];

/// What a package of the first part holds of the part under it, by its
/// weights.
const UNDER: [Holds; 12] = [
    Holds::Nothing,
    Holds::Nothing,
    Holds::Nothing,
    Holds::Nothing,
    Holds::Folder,
    Holds::Folder,
    Holds::Module,
    Holds::Module,
    Holds::Regular,
    Holds::Regular,
    Holds::Extends,
    Holds::Extends,
];

/// Returns `import <module>`.
fn module(module: &str) -> Imported {
    Imported::Module {
        module: module.to_owned(),
    }
}

/// Returns `from <module> import <name>`, a star for the name `*`.
fn name(module: &str, name: &str) -> Imported {
    let origin = Origin::Absolute {
        module: module.to_owned(),
    };
    if name == "*" {
        return Imported::Star { origin };
    }
    Imported::Name {
        origin,
        name: name.to_owned(),
    }
}

/// Returns `from <dots><module> import <name>`, of `level` dots.
fn relative(level: u32, module: &str, name: &str) -> Imported {
    Imported::Name {
        origin: Origin::Relative {
            level: NonZeroU32::new(level).unwrap_or(NonZeroU32::MIN),
            module: (!module.is_empty()).then(|| module.to_owned()),
        },
        name: name.to_owned(),
    }
}

/// Returns one statement of a file that stands at the top of a root, of
/// a codebase of `roots` roots.
fn at_the_top(rng: &mut Rng, roots: usize) -> Imported {
    let only = format!("only{}", rng.usize(0..roots));
    let under = format!("p.s.y{}", rng.usize(0..roots));
    match rng.usize(0..14) {
        0 => module("p"),
        1 => module("p.x"),
        2 => module("p.s"),
        3 => module("p.s.x"),
        4 => module(&format!("p.{only}")),
        5 => module("p.zz"),
        6 => name("p", "x"),
        7 => name("p", "s"),
        8 => name("p.s", "x"),
        9 => name("p", "zz"),
        10 => name("p", &only),
        11 => module("zz"),
        12 => name("p", "*"),
        _ => module(&under),
    }
}

/// Returns one statement of a file that stands inside the first part.
fn inside(rng: &mut Rng) -> Imported {
    match rng.usize(0..5) {
        0 => relative(1, "", "x"),
        1 => relative(1, "s", "x"),
        2 => relative(2, "", "p"),
        3 => relative(1, "", "s"),
        _ => relative(1, "", "zz"),
    }
}

/// The files of a codebase while it is drawn: each with its one import,
/// where it asks, and with the names that it binds by an assignment.
#[derive(Default)]
struct Files {
    /// Each file: its path, its import and its names.
    held: Vec<(String, Option<Imported>, Vec<&'static str>)>,
}

impl Files {
    /// Adds the file at `path`, which asks `asks` and binds `binds`.
    fn file(&mut self, path: String, asks: Option<Imported>, binds: Vec<&'static str>) {
        self.held.push((path, asks, binds));
    }

    /// Puts into this codebase what the root `root`, the one at the place
    /// `at` of `roots`, holds: the first part `p` as one of the five
    /// things, what stands in it, the part `s` under it as one of the
    /// five, and the files that ask, at the top of the root, inside the
    /// packages and in an `__init__.py`, which one in four binds `x`.
    fn fill(&mut self, rng: &mut Rng, root: &str, at: usize, roots: usize) {
        let holds = rng.choice(FIRST).unwrap_or(Holds::Nothing);
        self.file(
            format!("{root}/u0.py"),
            Some(at_the_top(rng, roots)),
            vec![],
        );
        if rng.bool() {
            self.file(
                format!("{root}/u1.py"),
                Some(at_the_top(rng, roots)),
                vec![],
            );
        }
        let package = format!("{root}/p");
        match holds {
            Holds::Nothing => return,
            Holds::Module => return self.file(format!("{package}.py"), None, vec![]),
            Holds::Folder => {}
            Holds::Regular | Holds::Extends => {
                let asks = match rng.usize(0..8) {
                    0 | 1 => Some(relative(1, "", "x")),
                    2 => Some(module("p")),
                    _ => None,
                };
                let mut binds = Vec::new();
                binds.extend((holds == Holds::Extends).then_some("__path__"));
                binds.extend((rng.usize(0..4) == 0).then_some("x"));
                self.file(format!("{package}/__init__.py"), asks, binds);
            }
        }
        self.file(format!("{package}/only{at}.py"), None, vec![]);
        if rng.usize(0..3) > 0 {
            self.file(format!("{package}/x.py"), None, vec![]);
        }
        if rng.usize(0..3) == 0 {
            self.file(format!("{package}/r.py"), Some(inside(rng)), vec![]);
        }
        let under = rng.choice(UNDER).unwrap_or(Holds::Nothing);
        let below = format!("{package}/s");
        match under {
            Holds::Nothing => return,
            Holds::Module => return self.file(format!("{below}.py"), None, vec![]),
            Holds::Folder => {}
            Holds::Regular | Holds::Extends => {
                let binds = (under == Holds::Extends).then_some("__path__");
                self.file(
                    format!("{below}/__init__.py"),
                    None,
                    binds.into_iter().collect(),
                );
            }
        }
        self.file(format!("{below}/y{at}.py"), None, vec![]);
        if rng.usize(0..4) > 0 {
            self.file(format!("{below}/x.py"), None, vec![]);
        }
        if rng.usize(0..4) == 0 {
            let dots = if rng.bool() { 2 } else { 1 };
            self.file(
                format!("{below}/t.py"),
                Some(relative(dots, "", "x")),
                vec![],
            );
        }
    }
}

/// Returns the projects of one drawn codebase: two to four under names
/// drawn from four, each giving its own folder as its root, save that in
/// four of eight one project gives two roots, in an order of its own,
/// two projects give one root, one project stands inside another, or
/// two projects each give both their folders, each in a drawn order;
/// listed in a drawn order.
fn projects(rng: &mut Rng) -> Projects {
    let mut names = ["pa", "pb", "pc", "pd"];
    rng.shuffle(&mut names);
    let count = rng.choice([2, 3, 3, 4]).unwrap_or(2);
    let own = |name: &str| (name.to_owned(), vec![name.to_owned()]);
    let mut projects: Projects = names.iter().take(count).map(|name| own(name)).collect();
    let [first, ..] = names;
    let layout = rng.usize(0..8);
    if let Some(project) = projects.first_mut().filter(|_| layout == 0) {
        let mut roots = vec![format!("{first}/src"), format!("{first}/lib")];
        rng.shuffle(&mut roots);
        project.1 = roots;
    }
    if let [one, two, ..] = projects.as_mut_slice()
        && layout == 3
    {
        let mut both = vec![one.0.clone(), two.0.clone()];
        rng.shuffle(&mut both);
        one.1.clone_from(&both);
        rng.shuffle(&mut both);
        two.1 = both;
    }
    if let Some(project) = projects.get_mut(1) {
        if layout == 1 {
            project.1.insert(rng.usize(0..2), first.to_owned());
        }
        if layout == 2 {
            *project = own(&format!("{first}/inner"));
        }
    }
    rng.shuffle(&mut projects);
    projects
}

/// Returns one codebase drawn from `rng`: the projects of [`projects`],
/// each root holding what [`Files::fill`] draws, every statement at the
/// top level of its file.
pub(crate) fn small(rng: &mut Rng) -> Written {
    let layout = Layout::Projects(projects(rng));
    let roots = layout.roots();
    let mut files = Files::default();
    for (at, root) in roots.iter().enumerate() {
        files.fill(rng, root, at, roots.len());
    }
    files.held.sort();
    let statement = |imported: &Imported| Statement {
        imported: imported.clone(),
        alias: None,
        stands: Stands::Top,
        line: NonZeroU32::MIN.saturating_add(1),
        lazy: false,
        used: false,
        made_lazy: false,
    };
    let top = |name: &&'static str| (*name, Stands::Top);
    Written {
        paths: files.held.iter().map(|file| file.0.clone()).collect(),
        imports: files
            .held
            .iter()
            .map(|file| file.1.iter().map(statement).collect())
            .collect(),
        definitions: files
            .held
            .iter()
            .map(|file| file.2.iter().map(top).collect())
            .collect(),
        listed: vec![None; files.held.len()],
        layout,
        roots,
        lazy: LazyMode::Normal,
    }
}
