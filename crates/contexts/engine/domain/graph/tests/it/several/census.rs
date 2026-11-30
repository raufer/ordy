// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the codebases drawn under projects exercise of the reading of a name that several files bear: one count for each reading that turns on a rule, taken from the reference model's lookup, so that a draw that stops reaching a rule turns the comparison red.

use std::collections::BTreeSet;

use model::Imported;
use model::graph::Certainty;
use model::written::{AsRead, Given, Looked, Way, look_up};

use crate::written::modelled::asked;
use crate::written::{Layout, Written};

/// How many readings are counted.
pub(crate) const COUNTS: usize = 14;

/// The least that 600 draws must hold of each count, in the order of
/// [`counted`].
pub(crate) const FLOORS: [usize; COUNTS] = [
    100, 400, 600, 230, 130, 600, 50, 75, 30, 20, 120, 160, 45, 125,
];

/// The projects of a drawn codebase, each with its roots.
type Projects = &'static [(&'static str, &'static [&'static str])];

/// Returns whether `path` stands under `folder`, the top holding every
/// path.
fn holds(folder: &str, path: &str) -> bool {
    let inside = |rest: &str| rest.starts_with('/');
    folder == "." || path.strip_prefix(folder).is_some_and(inside)
}

/// Returns the folder of the own project of `path` among `projects`: the
/// deepest that it stands under.
fn own(projects: Projects, path: &str) -> Option<&'static str> {
    let depth = |folder: &str| if folder == "." { 0 } else { folder.len() };
    let folders = projects.iter().map(|(folder, _)| *folder);
    folders
        .filter(|folder| holds(folder, path))
        .max_by_key(|folder| depth(folder))
}

/// Returns the folder that holds the file at `path`.
fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Returns the path of `file` from `folder`, where the folder holds it.
fn inside<'file>(folder: &str, file: &'file str) -> Option<&'file str> {
    file.strip_prefix(folder)?.strip_prefix('/')
}

/// Returns the files that `looked` gives: one, several, or none.
/// Returns the file of each prefix of the name that `looked` met on the
/// way, each as a list of one.
fn each(looked: &Looked) -> Vec<Vec<String>> {
    let alone = |file: &String| vec![file.clone()];
    looked.on_the_way.iter().map(alone).collect()
}

fn given(looked: &Looked) -> &[String] {
    match &looked.gives {
        Given::File(file) => std::slice::from_ref(file),
        Given::Package | Given::Nothing => &[],
    }
}

/// What one import of a drawn codebase is counted from.
struct Asked<'drawn> {
    /// The codebase, as the model takes it.
    codebase: &'drawn model::Codebase,
    /// Its projects.
    projects: Projects,
    /// The file that holds the import.
    path: &'drawn str,
    /// The dotted name that the import is looked up by, and each reading
    /// of it.
    looked: Vec<Looked>,
}

impl Asked<'_> {
    /// Returns whether `file` binds `name` at its top level.
    fn binds(&self, file: &str, name: &str) -> bool {
        let bound = (file.to_owned(), name.to_owned());
        self.codebase.binds.contains(&bound)
    }

    /// Returns whether the import's reading turns on its file's own
    /// project standing inside another: a file of the enclosing project
    /// would read the name otherwise.
    fn turns_on_the_inner_project(&self, name: &str) -> bool {
        let Some(folder) = own(self.projects, self.path) else {
            return false;
        };
        let around = |outer: &&str| *outer != "." && *outer != folder && holds(outer, folder);
        let folders = self.projects.iter().map(|(folder, _)| *folder);
        let outer: Vec<&str> = folders.filter(around).collect();
        outer.iter().any(|outer| {
            let beside = format!("{outer}/census.py");
            look_up(name, &beside, self.codebase) != self.looked
        })
    }

    /// Returns whether the import is read once in each of several
    /// projects, and one reading gives a file under a root that two
    /// projects give.
    fn reads_a_copy_under_a_root_of_two_projects(&self) -> bool {
        let givers = |root: &str| {
            let gives = |(_, roots): &&(&str, &[&str])| roots.contains(&root);
            self.projects.iter().filter(gives).count()
        };
        let roots = self.projects.iter().flat_map(|(_, roots)| roots.iter());
        let shared: BTreeSet<&str> = roots.copied().filter(|root| givers(root) > 1).collect();
        let under = |file: &String| shared.iter().any(|root| holds(root, file));
        self.looked.len() > 1
            && self
                .looked
                .iter()
                .any(|looked| given(looked).iter().any(under))
    }

    /// Returns whether a reading gives a file in a portion that holds none
    /// of the `__init__.py` of a package on the way, one of which extends
    /// its path: a module found only since the package is a namespace
    /// package.
    fn reaches_another_portion(&self) -> bool {
        self.looked.iter().any(|looked| {
            let Given::File(file) = &looked.gives else {
                return false;
            };
            each(looked).iter().any(|inits| {
                inits.iter().any(|init| self.binds(init, "__path__"))
                    && inits
                        .iter()
                        .all(|init| inside(folder_of(init), file).is_none())
            })
        })
    }

    /// Returns whether the one reading takes a file of the portion of the
    /// one `__init__.py` that extends a package on the way, where the
    /// importing file's own project holds a file of the same name under
    /// that package and the file taken is another project's.
    fn takes_the_first_portion_over_its_own(&self) -> bool {
        let [looked] = self.looked.as_slice() else {
            return false;
        };
        let (Given::File(file), Some(mine)) = (&looked.gives, own(self.projects, self.path)) else {
            return false;
        };
        each(looked).iter().any(|inits| {
            let [init] = inits.as_slice() else {
                return false;
            };
            let folder = folder_of(init);
            let package = folder.rsplit('/').next();
            let (Some(tail), Some(package)) = (inside(folder, file), package) else {
                return false;
            };
            let twin = format!("/{package}/{tail}");
            let other = |held: &&String| *held != file && held.ends_with(&twin);
            let of_mine = |held: &&String| own(self.projects, held) == Some(mine);
            self.binds(init, "__path__")
                && own(self.projects, file) != Some(mine)
                && self
                    .codebase
                    .files
                    .iter()
                    .filter(other)
                    .any(|held| of_mine(&held))
        })
    }
}

/// Returns whether the missing import `name` of `file` is written for a
/// part that a namespace package lacks: the longest prefix that gives
/// something gives a package with no file, or an `__init__.py` that
/// extends its path.
fn lacking_in_a_namespace_package(codebase: &model::Codebase, file: &str, name: &str) -> bool {
    let mut prefix = name;
    while let Some((shorter, _)) = prefix.rsplit_once('.') {
        prefix = shorter;
        let readings = look_up(prefix, file, codebase);
        let Some(held) = readings
            .iter()
            .find(|looked| looked.gives != Given::Nothing)
        else {
            continue;
        };
        let extends = |init: &String| {
            codebase
                .binds
                .contains(&(init.clone(), "__path__".to_owned()))
        };
        return held.gives == Given::Package || given(held).iter().any(extends);
    }
    false
}

/// Adds to `census` what `drawn`, read by the model as `as_read` from
/// `codebase`, holds of each reading, in this order: the names that the
/// `__init__.py` files of a namespace package bear; those that a regular
/// package or a module of several places bears; the possible edges to an
/// `__init__.py` of a namespace package; the imports read once in each of
/// several places; the imports of an `__init__.py` that meet the several
/// of its own package; the edges into an external package of a dotted
/// name; the imports whose reading turns on their file's project standing
/// inside another; those read in a copy under a root that two projects
/// give; those that reach a portion with none of the `__init__.py`; the
/// missing imports of a part that a namespace package lacks under a
/// regular package; the imports that take the first portion's file over
/// their own project's; those read once in each of several portions of a
/// package that several `__init__.py` bear; `from a.b import c` naming a
/// namespace package's files since one of them makes `c`; and `from a.b
/// import c` naming a module of a package that several `__init__.py`
/// bear.
pub(crate) fn counted(
    census: &mut [usize; COUNTS],
    drawn: &Written,
    codebase: &model::Codebase,
    as_read: &AsRead,
) {
    let Layout::Projects(projects) = drawn.layout else {
        return;
    };
    let of = |way: Way| as_read.borne.values().filter(move |borne| borne.way == way);
    let inits: BTreeSet<&String> = of(Way::NamespacePackage)
        .flat_map(|borne| borne.files.iter())
        .collect();
    let to_an_init = |edge: &&model::graph::Edge| {
        edge.certainty == Certainty::Possible && inits.contains(&edge.to)
    };
    census[0] += of(Way::NamespacePackage).count();
    census[1] += of(Way::SeveralProjects).count();
    census[2] += as_read.edges.iter().filter(to_an_init).count();
    let dotted = |edge: &&model::written::External| edge.package.contains('.');
    census[5] += as_read.external.iter().filter(dotted).count();
    let lacking = |missing: &&model::written::Missing| {
        !missing.name.starts_with('.')
            && lacking_in_a_namespace_package(codebase, &missing.file, &missing.name)
    };
    census[9] += as_read.missing.iter().filter(lacking).count();
    for (path, import) in &codebase.imports {
        let Some(module) = asked(&import.imported, path, codebase) else {
            continue;
        };
        let name = match &import.imported {
            Imported::Name { name, .. } => format!("{module}.{name}"),
            Imported::Module { .. } | Imported::Star { .. } => module.clone(),
        };
        let looked = look_up(&name, path, codebase);
        let asked = Asked {
            codebase,
            projects,
            path,
            looked,
        };
        let several = |files: &Vec<String>| files.len() > 1;
        let among = |files: &Vec<String>| several(files) && files.contains(path);
        let meets = |looked: &Looked| each(looked).iter().any(among);
        let apart = asked.looked.len() > 1;
        census[3] += usize::from(apart);
        census[4] += usize::from(asked.looked.iter().any(meets));
        census[6] += usize::from(asked.turns_on_the_inner_project(&name));
        census[7] += usize::from(asked.reads_a_copy_under_a_root_of_two_projects());
        census[8] += usize::from(asked.reaches_another_portion());
        census[10] += usize::from(asked.takes_the_first_portion_over_its_own());
        let through = |looked: &Looked| each(looked).iter().any(several);
        census[11] += usize::from(apart && asked.looked.iter().any(through));
        let Imported::Name { name: imported, .. } = &import.imported else {
            continue;
        };
        let package = look_up(&module, path, codebase);
        let makes = |init: &String| asked.binds(init, imported) || asked.binds(init, "__getattr__");
        let lacks = |looked: &Looked| looked.outside.as_deref() == Some(name.as_str());
        let made = package.iter().flat_map(given).any(makes);
        census[12] += usize::from(asked.looked.iter().any(lacks) && made);
        let borne_by_several = package.iter().any(|looked| given(looked).len() > 1);
        let a_module = |looked: &Looked| matches!(looked.gives, Given::File(_));
        census[13] += usize::from(borne_by_several && asked.looked.iter().any(a_module));
    }
}
