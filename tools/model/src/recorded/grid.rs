// SPDX-License-Identifier: MIT OR Apache-2.0
//! The grid of trees: one name held in each of three places as each of five things, at the first part and inside an outer package, one tree for each class under renaming of the places.
//!
//! The places are the roots `a`, `b` and `c`; a fourth root, `d`, holds
//! the files that ask, and stands last on every order. Every order of the
//! three is recorded, so a tree that only renames the places of another
//! says nothing more: of each class the grid makes the one whose places
//! hold their things in the order of [`KINDS`].

use super::tree::{Assigned, Text, Tree};

/// What a place holds of the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A package whose `__init__.py` extends its path.
    Extends,
    /// A regular package: an empty `__init__.py`.
    Regular,
    /// A module.
    Module,
    /// A folder with no `__init__.py`.
    Folder,
    /// Nothing of the name.
    Nothing,
}

/// The five things, each with the letter that a tree's name spells it by.
const KINDS: [(Kind, char); 5] = [
    (Kind::Extends, 'E'),
    (Kind::Regular, 'R'),
    (Kind::Module, 'M'),
    (Kind::Folder, 'F'),
    (Kind::Nothing, '0'),
];

/// The three places.
const PLACES: [&str; 3] = ["a", "b", "c"];

/// The statements asked of a first part `p`, each in a file of `d`.
const OF_A_FIRST_PART: [&str; 7] = [
    "import p",
    "import p.x",
    "import p.onlya",
    "import p.onlyb",
    "import p.onlyc",
    "import p.zz",
    "from p import x",
];

/// The statements asked of a part `sub` inside `ns`, each in a file of `d`.
const OF_A_PART_INSIDE: [&str; 8] = [
    "import ns.sub",
    "import ns.sub.x",
    "import ns.sub.onlya",
    "import ns.sub.onlyb",
    "import ns.sub.onlyc",
    "import ns.sub.zz",
    "from ns import sub",
    "from ns.sub import x",
];

/// Returns each choice of three of `count` things with repetition, as
/// their places in the list, least first: one for each class under
/// renaming of the three places.
fn classes(count: usize) -> Vec<[usize; 3]> {
    let mut classes = Vec::new();
    for first in 0..count {
        for second in first..count {
            for third in second..count {
                classes.push([first, second, third]);
            }
        }
    }
    classes
}

/// Puts into `files` what the place `place` holds of `name` under
/// `folder`: for a module its file; for a folder and for either package
/// the modules `x` and `only<place>`, and for a package its `__init__.py`.
fn hold(files: &mut Vec<(String, Text)>, folder: &str, name: &str, kind: Kind, place: &str) {
    let init = match kind {
        Kind::Nothing => return,
        Kind::Module => {
            files.push((format!("{folder}/{name}.py"), Text::Nothing));
            return;
        }
        Kind::Folder => None,
        Kind::Regular => Some(Text::Nothing),
        Kind::Extends => Some(Text::Path(Assigned::Plain)),
    };
    files.extend(init.map(|text| (format!("{folder}/{name}/__init__.py"), text)));
    files.push((format!("{folder}/{name}/x.py"), Text::Nothing));
    files.push((format!("{folder}/{name}/only{place}.py"), Text::Nothing));
}

/// Returns the tree `name` of `files`, with a file of `d` for each of
/// `statements` and then the files `relative`, each of which is asked.
fn tree(
    name: String,
    mut files: Vec<(String, Text)>,
    statements: &[&str],
    relative: Vec<String>,
) -> Tree {
    let mut asked = Vec::new();
    for (number, statement) in statements.iter().enumerate() {
        let path = format!("d/u{}.py", number.saturating_add(1));
        files.extend(Text::read(statement).map(|text| (path.clone(), text)));
        asked.push(path);
    }
    asked.extend(relative);
    files.sort();
    Tree {
        name,
        roots: PLACES.iter().map(|place| (*place).to_owned()).collect(),
        last: vec!["d".to_owned()],
        projects: Vec::new(),
        files,
        asked,
    }
}

/// Returns the grid's trees of a first part: `p` held in each place as one
/// of the five things, save the tree that holds nothing of it. A place that
/// holds `p` as a folder or as a package also holds, inside it, a file
/// that asks `from . import x`.
#[must_use]
pub fn first() -> Vec<Tree> {
    let mut trees = Vec::new();
    for class in classes(KINDS.len()) {
        let kinds: Vec<(Kind, char)> = class
            .iter()
            .filter_map(|at| KINDS.get(*at))
            .copied()
            .collect();
        if kinds.iter().all(|(kind, _)| *kind == Kind::Nothing) {
            continue;
        }
        let mut files = Vec::new();
        let mut relative = Vec::new();
        for (place, (kind, _)) in PLACES.iter().zip(&kinds) {
            hold(&mut files, place, "p", *kind, place);
            if matches!(kind, Kind::Extends | Kind::Regular | Kind::Folder) {
                let path = format!("{place}/p/r.py");
                files.extend(Text::read("from . import x").map(|text| (path.clone(), text)));
                relative.push(path);
            }
        }
        let letters: String = kinds.iter().map(|(_, letter)| *letter).collect();
        trees.push(tree(
            format!("first-{letters}"),
            files,
            &OF_A_FIRST_PART,
            relative,
        ));
    }
    trees
}

/// Returns the grid's trees of a part inside an outer package whose name
/// `inits` `__init__.py` bear: each place holds a folder `ns` with a
/// module of its own, in `inits` of the places an `__init__.py` that
/// extends its path, and `sub` inside it as one of the five things.
#[must_use]
pub fn under(inits: usize) -> Vec<Tree> {
    let states: Vec<(bool, Kind, char)> = [true, false]
        .into_iter()
        .flat_map(|init| {
            KINDS
                .iter()
                .map(move |(kind, letter)| (init, *kind, *letter))
        })
        .collect();
    let mut trees = Vec::new();
    for class in classes(states.len()) {
        let held: Vec<(bool, Kind, char)> = class
            .iter()
            .filter_map(|at| states.get(*at))
            .copied()
            .collect();
        if held.iter().filter(|(init, ..)| *init).count() != inits {
            continue;
        }
        let mut files = Vec::new();
        let mut spelled = Vec::new();
        for (place, (init, kind, letter)) in PLACES.iter().zip(&held) {
            let folder = format!("{place}/ns");
            files.push((format!("{folder}/own{place}.py"), Text::Nothing));
            if *init {
                files.push((format!("{folder}/__init__.py"), Text::Path(Assigned::Plain)));
            }
            hold(&mut files, &folder, "sub", *kind, place);
            spelled.push(format!("{}{letter}", if *init { 'i' } else { 'o' }));
        }
        let name = format!("under-{}", spelled.join("."));
        trees.push(tree(name, files, &OF_A_PART_INSIDE, Vec::new()));
    }
    trees
}
