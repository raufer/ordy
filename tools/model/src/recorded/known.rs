// SPDX-License-Identifier: MIT OR Apache-2.0
//! A reading where no root is given, measured against the fold: each recorded statement on which the reading and the fold differ, by the classes in which they differ, and the one table of how many statements of each recorded file linking differs in so, which only shrinks. The model's own reading differs in none: it is held equal to the fold.

use std::collections::{BTreeMap, BTreeSet};

use super::expected::Gives;
use super::fold::{Failing, Folded, Policy, folded};
use super::text::Recording;
use super::tree::Tree;

/// One class of difference between what a reading gives a statement and
/// what the fold says that it must give. Each names one small recorded
/// statement that differs so, which [`Class::shown`] gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    /// The file's own module name: the reading reads the file under
    /// another name than the fold gives it, or under one where the fold
    /// gives none. `first-EEF`, `c/p/r.py`: a file in a folder `p` with
    /// no `__init__.py`, beside two places whose package `p` extends its
    /// path and holds a file of that name; no order gives the file a
    /// module name, and the reading reads it as `p.r`.
    OwnName,
    /// An edge that some allowed order gives is missed: the fold gives
    /// an edge to a file, certain or possible, and the reading none.
    /// `first-EEM`, `d/u1.py`: `import p`, where two places hold a
    /// package `p` that extends its path and the third a module `p`;
    /// with the third place first Python loads the module, and the
    /// reading gives no edge to it.
    Missed,
    /// Certain though some order does not give it: the reading's edge is
    /// certain where the fold's is possible. `first-EER`, `d/u3.py`:
    /// `import p.onlya`, where two places hold a package `p` that extends
    /// its path and the third a regular package; with the third place
    /// first the name fails in that package, and the reading's edge to
    /// `a/p/onlya.py` is certain.
    CertainOnSome,
    /// Certain though no order gives it: the reading gives a certain
    /// edge where the fold gives none. `own-under-iM.iM.oE`,
    /// `c/ns/rc.py`: `from . import sub` in the third place's folder
    /// `ns`, where each of the two `__init__.py` of `ns` stands beside a
    /// module `sub` and the third place holds a package `sub`; every
    /// order loads one of the two modules, and the reading gives a
    /// certain edge to the package's file.
    CertainOnNone,
    /// Possible though no order gives it: the reading gives a possible
    /// edge where the fold gives none. `first-EEF`, `d/u2.py`:
    /// `import p.x`, where two places hold a package `p` that extends its
    /// path, each with a module `x`, and the third a folder `p` with one;
    /// every order loads the `x` beside the `__init__.py` that runs, and
    /// the reading gives a possible edge to the folder's too.
    PossibleOnNone,
    /// Possible though every order gives it: the reading's edge is
    /// possible where the fold's is certain. `under-i0.oE.oE`,
    /// `d/u2.py`: `import ns.sub.x`, where one `__init__.py` bears the
    /// name `ns`; every order runs it, and the reading's edge to it is
    /// possible.
    PossibleOnEvery,
    /// No missing import though every order fails closed: the fold
    /// writes a missing import, and the reading writes none and names no
    /// external package. `under-iM.iM.oE`, `d/u2.py`: `import ns.sub.x`,
    /// where each of the two `__init__.py` of `ns` stands beside a module
    /// `sub` and the third place holds a package `sub` with a module
    /// `x`; every order fails under one of the two modules, and the
    /// reading gives possible edges into the package and writes nothing.
    Unwritten,
    /// A missing import where some order finds the module: the reading
    /// writes a missing import, and on the fold some order writes none
    /// and names no external package. `under-iM.iF.oE`, `d/u4.py`:
    /// `import ns.sub.onlyb`, where the first place holds `sub` as a
    /// module, the second as a folder with `onlyb.py`, and the third as
    /// a package that extends its path; two orders load that file
    /// through the package, and the reading writes the missing import.
    MissingThoughFound,
    /// An external package for a missing import, or the reverse: every
    /// order fails, and the reading writes the one where the fold writes
    /// the other. `under-iM.i0.oE`, `d/u3.py`: `import ns.sub.onlya`,
    /// where the first place holds `sub` as a module and the third as a
    /// package that extends its path; every order fails, two of them
    /// under the package, where a folder outside the codebase may hold
    /// the part, and the reading writes a missing import.
    Swapped,
}

impl Class {
    /// Returns one small recorded statement that differs in this class,
    /// the one that the class's doc describes: the family of its recorded
    /// file, its tree and the file asked.
    #[must_use]
    pub const fn shown(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::OwnName => ("first", "first-EEF", "c/p/r.py"),
            Self::Missed => ("first", "first-EEM", "d/u1.py"),
            Self::CertainOnSome => ("first", "first-EER", "d/u3.py"),
            Self::CertainOnNone => ("own-under-2-b", "own-under-iM.iM.oE", "c/ns/rc.py"),
            Self::PossibleOnNone => ("first", "first-EEF", "d/u2.py"),
            Self::PossibleOnEvery => ("under-1", "under-i0.oE.oE", "d/u2.py"),
            Self::Unwritten => ("under-2-held", "under-iM.iM.oE", "d/u2.py"),
            Self::MissingThoughFound => ("under-2-held", "under-iM.iF.oE", "d/u4.py"),
            Self::Swapped => ("under-2-held", "under-iM.i0.oE", "d/u3.py"),
        }
    }

    /// Every class, in the order of the table.
    pub const ALL: [Self; 9] = [
        Self::OwnName,
        Self::Missed,
        Self::CertainOnSome,
        Self::CertainOnNone,
        Self::PossibleOnNone,
        Self::PossibleOnEvery,
        Self::Unwritten,
        Self::MissingThoughFound,
        Self::Swapped,
    ];
}

/// The table of known differences: for each class, each recorded file,
/// by its family's name, of which linking, where no root is given,
/// differs so from the fold with the own project first
/// ([`Policy::OwnFirst`]), with how many of its statements differ so; a
/// file that a class does not name has none. One statement may differ in
/// several classes. The table only shrinks: [`outside`] names a count
/// that rises above it and an entry that linking no longer reaches, and
/// linking is held to it. The model's own reading has no such table: it
/// is the fold on every recorded statement.
pub const KNOWN: &[(Class, &[(&str, usize)])] = &[
    (
        Class::OwnName,
        &[
            ("first", 2),
            ("own-under-2-a", 25),
            ("own-under-2-b", 25),
            ("own-under-2-c", 25),
            ("anywhere", 1),
        ],
    ),
    (
        Class::Missed,
        &[
            ("first", 35),
            ("under-0", 40),
            ("under-1", 16),
            ("under-2-held", 42),
            ("under-2-bare", 16),
            ("under-3", 40),
            ("own-first", 35),
            ("own-under-0-a", 22),
            ("own-under-1-b", 10),
            ("own-under-2-a", 50),
            ("own-under-2-b", 9),
            ("own-under-2-c", 9),
            ("own-under-3-a", 34),
            ("anywhere", 14),
        ],
    ),
    (
        Class::CertainOnSome,
        &[
            ("first", 33),
            ("under-0", 36),
            ("under-1", 19),
            ("under-2-held", 36),
            ("under-2-bare", 19),
            ("under-3", 36),
            ("own-first", 33),
            ("own-under-0-a", 19),
            ("own-under-1-b", 13),
            ("own-under-2-a", 51),
            ("own-under-2-b", 2),
            ("own-under-2-c", 8),
            ("own-under-3-a", 31),
            ("anywhere", 11),
        ],
    ),
    (
        Class::CertainOnNone,
        &[
            ("own-under-2-a", 6),
            ("own-under-2-b", 11),
            ("own-under-2-c", 15),
        ],
    ),
    (
        Class::PossibleOnNone,
        &[
            ("first", 21),
            ("under-0", 4),
            ("under-1", 4),
            ("under-2-held", 124),
            ("under-2-bare", 6),
            ("under-3", 4),
            ("hand", 2),
            ("own-first", 10),
            ("own-under-0-a", 20),
            ("own-under-1-b", 5),
            ("own-under-2-a", 177),
            ("own-under-2-b", 180),
            ("own-under-2-c", 78),
            ("own-under-3-a", 59),
            ("own-under-3-b", 51),
            ("anywhere", 13),
        ],
    ),
    (
        Class::PossibleOnEvery,
        &[
            ("first", 15),
            ("under-1", 58),
            ("under-2-held", 2),
            ("hand", 2),
            ("own-under-0-a", 15),
            ("own-under-1-b", 41),
            ("own-under-2-a", 58),
            ("own-under-2-b", 52),
            ("own-under-2-c", 50),
            ("own-under-3-a", 57),
            ("own-under-3-b", 51),
            ("anywhere", 2),
        ],
    ),
    (
        Class::Unwritten,
        &[
            ("first", 2),
            ("under-2-held", 8),
            ("own-under-2-a", 25),
            ("own-under-2-b", 37),
            ("own-under-2-c", 24),
            ("anywhere", 2),
        ],
    ),
    (
        Class::MissingThoughFound,
        &[
            ("under-2-held", 2),
            ("own-under-2-b", 1),
            ("own-under-2-c", 1),
        ],
    ),
    (
        Class::Swapped,
        &[
            ("under-2-held", 8),
            ("own-under-2-a", 30),
            ("own-under-2-b", 8),
            ("own-under-2-c", 8),
            ("own-under-3-a", 18),
        ],
    ),
];

/// Returns how many statements of the recorded file of the family
/// `family` the table `table` counts in `class`: none where it names no
/// such file there.
#[must_use]
pub fn counted(table: &[(Class, &[(&str, usize)])], class: Class, family: &str) -> usize {
    let rows = table.iter().filter(|(of, _)| *of == class);
    let mut counts = rows.flat_map(|(_, files)| files.iter());
    let named = counts.find(|(name, _)| *name == family);
    named.map_or(0, |(_, count)| *count)
}

/// Returns, in one line each, where `measured`, what measuring a reading
/// against the recorded file of the family `family` found, is outside
/// the table `table`: a class in which more statements differ than the
/// table counts, so that its count rises, and an entry that is stale,
/// the reading differing so in fewer statements than it counts.
#[must_use]
pub fn outside(
    table: &[(Class, &[(&str, usize)])],
    family: &str,
    measured: &Measured,
) -> Vec<String> {
    let counts = measured.counts();
    let mut outside = Vec::new();
    for class in Class::ALL {
        let differ = counts.get(&class).copied().unwrap_or(0);
        let known = counted(table, class, family);
        let how = match differ.cmp(&known) {
            std::cmp::Ordering::Equal => continue,
            std::cmp::Ordering::Greater => "the count rises",
            std::cmp::Ordering::Less => "the entry is stale",
        };
        outside.push(format!(
            "{family}, {class:?}: the reading differs in {differ} and the table counts {known}: {how}"
        ));
    }
    outside
}

/// One statement on which a reading differs from the fold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Differing {
    /// The tree's name.
    pub tree: String,
    /// The file asked.
    pub file: String,
    /// Each class in which the reading differs there.
    pub classes: BTreeSet<Class>,
}

/// What measuring a reading against the fold of a recording found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Measured {
    /// How many statements were measured: one for each tree and each file
    /// asked.
    pub statements: usize,
    /// Each statement on which the reading differs, in the recording's
    /// order.
    pub differing: Vec<Differing>,
    /// Each statement on which the reading differs in a way that is of no
    /// class, and each that has no reading or no fold, said in one line.
    pub unclassed: Vec<String>,
}

impl Measured {
    /// Returns how many statements differ in each class; a class in which
    /// none differs is not among them.
    #[must_use]
    pub fn counts(&self) -> BTreeMap<Class, usize> {
        let mut counts = BTreeMap::new();
        for class in self.differing.iter().flat_map(|one| &one.classes) {
            let count: &mut usize = counts.entry(*class).or_default();
            *count = count.saturating_add(1);
        }
        counts
    }
}

/// Tells what `reading` and `fold` differ in by what a failing statement
/// writes, into `classes`, and returns, in one line, what of it is of no
/// class: each missing import and each external package that one of the
/// two has and the other lacks, save what a class names. An external
/// package for a missing import, or the reverse, names the missing
/// imports of the one that the other lacks with the external packages of
/// the other that the one lacks; a missing import where some order finds
/// the module names the reading's missing imports that the fold lacks,
/// where the fold does not fail on every order; and no missing import
/// though every order fails closed names the fold's missing imports,
/// where the reading writes nothing.
fn written(reading: &Gives, fold: &Folded, classes: &mut BTreeSet<Class>) -> Option<String> {
    let must = &fold.gives;
    let lacks = |of: &BTreeSet<String>, than: &BTreeSet<String>| -> BTreeSet<String> {
        of.difference(than).cloned().collect()
    };
    let mut missing_more = lacks(&reading.missing, &must.missing);
    let mut missing_less = lacks(&must.missing, &reading.missing);
    let mut external_more = lacks(&reading.external, &must.external);
    let mut external_less = lacks(&must.external, &reading.external);
    if !missing_more.is_empty() && !external_less.is_empty() {
        classes.insert(Class::Swapped);
        missing_more.clear();
        external_less.clear();
    }
    if !external_more.is_empty() && !missing_less.is_empty() {
        classes.insert(Class::Swapped);
        external_more.clear();
        missing_less.clear();
    }
    if !missing_more.is_empty() && fold.fails != Failing::OnEvery {
        classes.insert(Class::MissingThoughFound);
        missing_more.clear();
    }
    if !missing_less.is_empty() && reading.external.is_empty() && reading.missing.is_empty() {
        classes.insert(Class::Unwritten);
        missing_less.clear();
    }
    let unnamed = [&missing_more, &missing_less, &external_more, &external_less];
    unnamed.iter().any(|part| !part.is_empty()).then(|| {
        format!(
            "of no class: the missing imports {missing_more:?} and the external packages {external_more:?} of the reading, which the fold lacks, and the missing imports {missing_less:?} and the external packages {external_less:?} of the fold, which the reading lacks; the fold fails {:?}",
            fold.fails
        )
    })
}

/// Returns the classes in which `reading` differs from `fold`, and, in
/// one line each, what it differs in that is of no class: every part of
/// what the two write of a failing statement that neither is the same in
/// both nor is what a class names.
#[must_use]
pub fn differs(reading: &Gives, fold: &Folded) -> (BTreeSet<Class>, Vec<String>) {
    let must = &fold.gives;
    let mut classes = BTreeSet::new();
    if reading.module != must.module {
        classes.insert(Class::OwnName);
    }
    let edges = [
        &reading.certain,
        &reading.possible,
        &must.certain,
        &must.possible,
    ];
    let targets: BTreeSet<&String> = edges.into_iter().flatten().collect();
    for target in targets {
        let read = (
            reading.certain.contains(target),
            reading.possible.contains(target),
        );
        let owed = (
            must.certain.contains(target),
            must.possible.contains(target),
        );
        let class = match (read, owed) {
            ((false, false), _) => Class::Missed,
            ((true, _), (false, true)) => Class::CertainOnSome,
            ((true, _), (false, false)) => Class::CertainOnNone,
            ((false, true), (false, false)) => Class::PossibleOnNone,
            ((false, true), (true, _)) => Class::PossibleOnEvery,
            ((true, _), (true, _)) | ((false, true), (false, true)) => continue,
        };
        classes.insert(class);
    }
    let beyond = written(reading, fold, &mut classes);
    (classes, beyond.into_iter().collect())
}

/// Measures `read` against the fold of `recording` under `policy`: for
/// each tree, `read` gives what each file asked gives where no root is
/// given, and each is held to what [`folded`] says that a reading must
/// give.
pub fn measure(
    recording: &Recording,
    policy: &Policy,
    mut read: impl FnMut(&Tree) -> BTreeMap<String, Gives>,
) -> Measured {
    let mut measured = Measured::default();
    for recorded in &recording.trees {
        let tree = &recorded.tree;
        let gives = read(tree);
        for file in &tree.asked {
            measured.statements = measured.statements.saturating_add(1);
            let (Some(reading), Some(fold)) = (gives.get(file), folded(recorded, file, policy))
            else {
                let line = format!("{} {file}: no reading, or no fold", tree.name);
                measured.unclassed.push(line);
                continue;
            };
            let (classes, beyond) = differs(reading, &fold);
            for line in beyond {
                measured.unclassed.push(format!(
                    "{} {file}: {line}; the reading gives {reading:?}, and the fold {fold:?}",
                    tree.name
                ));
            }
            if !classes.is_empty() {
                measured.differing.push(Differing {
                    tree: tree.name.clone(),
                    file: file.clone(),
                    classes,
                });
            }
        }
    }
    measured
}
