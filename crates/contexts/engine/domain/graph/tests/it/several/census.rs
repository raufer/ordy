// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the codebases drawn under projects exercise of the one rule over the allowed orders: one count for each of its consequences, taken from the reference model's lookup and reading, so that a draw that stops reaching one turns the comparison red.

use std::collections::{BTreeMap, BTreeSet};

use model::Imported;
use model::graph::Certainty;
use model::written::{AsRead, Given, Looked, Way, look_up, module_name};

use crate::written::modelled::asked;
use crate::written::{Layout, Projects, Written};

/// How many consequences are counted.
pub(crate) const COUNTS: usize = 19;

/// What each count is of, in the order of [`counted`].
pub(crate) const NAMES: [&str; COUNTS] = [
    "imports read with the projects in any order",
    "imports to which the orders that count give several outcomes",
    "imports that fail on some orders alone",
    "imports that fail open on some orders and closed on others",
    "imports whose name the places hold as different things",
    "imports of a file for which an allowed order does not count",
    "imports of a file with no module name",
    "imports written in an `__init__.py`",
    "imports with a file that several outcomes all load",
    "possible edges",
    "edges into an external package",
    "missing imports",
    "names that the `__init__.py` files of a namespace package bear",
    "names that several projects hold",
    "codebases in which one project gives two roots",
    "codebases in which two projects give one root",
    "codebases in which one project stands inside another",
    "codebases in which two roots are each given by several projects",
    "edges that are possible since an import of the package's file binds the name",
];

/// Returns whether `path` stands under `folder`, the top holding every
/// path.
fn holds(folder: &str, path: &str) -> bool {
    let inside = |rest: &str| rest.starts_with('/');
    folder == "." || path.strip_prefix(folder).is_some_and(inside)
}

/// Returns the file at `path` under the root `root`.
fn under(root: &str, path: &str) -> String {
    if root == "." {
        path.to_owned()
    } else {
        format!("{root}/{path}")
    }
}

/// What one import of a drawn codebase is counted from.
struct Asked<'drawn> {
    /// The codebase, as the model takes it.
    codebase: &'drawn model::Codebase,
    /// Its projects.
    projects: &'drawn Projects,
    /// Its roots.
    roots: &'drawn [String],
    /// The dotted name that the import is looked up by.
    name: &'drawn str,
    /// Each outcome of it.
    looked: Vec<Looked>,
}

impl Asked<'_> {
    /// Returns whether `file` binds `__path__` at its top level.
    fn extends(&self, file: &str) -> bool {
        let bound = (file.to_owned(), "__path__".to_owned());
        self.codebase.binds.contains(&bound)
    }

    /// Returns whether at least two roots hold an `__init__.py` at the
    /// path of `prefix` under them, and at least two projects each give
    /// one of those roots.
    fn through(&self, prefix: &str) -> bool {
        let init = format!("{prefix}/__init__.py");
        let bears = |root: &&String| self.codebase.files.contains(&under(root, &init));
        let bearing: Vec<&String> = self.roots.iter().filter(bears).collect();
        let gives =
            |(_, roots): &&(String, Vec<String>)| bearing.iter().any(|root| roots.contains(root));
        bearing.len() > 1 && self.projects.iter().filter(gives).count() > 1
    }

    /// Returns each file that `looked` loads, named or on the way.
    fn loaded(looked: &Looked) -> Vec<&String> {
        let named = match &looked.gives {
            Given::File(file) => Some(file),
            Given::Package | Given::Nothing => None,
        };
        looked.on_the_way.iter().chain(named).collect()
    }

    /// Returns whether, on the outcome `looked`, the name passes through
    /// a namespace package of which several roots hold an `__init__.py`:
    /// a prefix gives an `__init__.py` that extends its path, no prefix
    /// before it gives a regular package or a module, and several roots
    /// that several projects give hold an `__init__.py` of that prefix.
    fn passes(&self, looked: &Looked) -> bool {
        let loaded = Self::loaded(looked);
        let parts: Vec<&str> = self.name.split('.').collect();
        for count in 1..=parts.len() {
            let prefix: Vec<&str> = parts.iter().take(count).copied().collect();
            let prefix = prefix.join("/");
            let at = |ending: &str| {
                let held = |root: &String| under(root, &format!("{prefix}{ending}"));
                let file = |file: &&&String| self.roots.iter().any(|root| held(root) == ***file);
                loaded.iter().find(file).copied()
            };
            match (at("/__init__.py"), at(".py")) {
                (Some(init), _) if self.extends(init) => {
                    if self.through(&prefix) {
                        return true;
                    }
                }
                (Some(_), _) | (None, Some(_)) => return false,
                (None, None) => {}
            }
        }
        false
    }

    /// Returns whether the outcomes take one part for a module on one
    /// order and for a package on another: two of the files that they
    /// load are a module and an `__init__.py` of one name.
    fn held_as_different_things(&self) -> bool {
        let mut kinds: BTreeMap<&str, BTreeSet<bool>> = BTreeMap::new();
        for file in self.looked.iter().flat_map(Self::loaded) {
            let (stem, init) = match file.strip_suffix("/__init__.py") {
                Some(folder) => (folder, true),
                None => (file.strip_suffix(".py").unwrap_or(file), false),
            };
            let name = stem.rsplit('/').next().unwrap_or(stem);
            kinds.entry(name).or_default().insert(init);
        }
        kinds.values().any(|kinds| kinds.len() > 1)
    }
}

/// Returns whether some order that is allowed for the file at `path` does
/// not count for it: a file beside its project's folder, which every
/// allowed order counts for, is given another file, or none, for the
/// module name of `path` on one outcome.
fn does_not_always_count(projects: &Projects, path: &str, codebase: &model::Codebase) -> bool {
    let Some(module) = module_name(path, codebase) else {
        return false;
    };
    let depth = |folder: &str| if folder == "." { 0 } else { folder.len() };
    let folders = projects.iter().map(|(folder, _)| folder.as_str());
    let own = folders
        .filter(|folder| holds(folder, path))
        .max_by_key(|folder| depth(folder));
    let Some(own) = own else {
        return false;
    };
    let beside = under(own, "census.py");
    let looked = look_up(&module, &beside, codebase);
    let itself = Given::File(path.to_owned());
    looked.iter().any(|looked| looked.gives != itself)
}

/// Adds to `census` what the projects of a drawn codebase are: whether
/// one of them gives two roots, whether two give one root, and whether
/// one stands inside another.
fn of_the_layout(census: &mut [usize; COUNTS], projects: &Projects) {
    let two = |(_, roots): &(String, Vec<String>)| roots.len() > 1;
    let givers = |root: &String| {
        let gives = |(_, roots): &&(String, Vec<String>)| roots.contains(root);
        projects.iter().filter(gives).count()
    };
    let roots = projects.iter().flat_map(|(_, roots)| roots);
    let inside = |(folder, _): &(String, Vec<String>)| {
        let around = |(outer, _): &(String, Vec<String>)| outer != folder && holds(outer, folder);
        projects.iter().any(around)
    };
    census[14] += usize::from(projects.iter().any(two));
    let shared: BTreeSet<&String> = roots.filter(|root| givers(root) > 1).collect();
    census[15] += usize::from(!shared.is_empty());
    census[17] += usize::from(shared.len() > 1);
    census[16] += usize::from(projects.iter().any(inside));
}

/// Returns how many edges of `as_read`, the model's reading of
/// `codebase`, are possible where a reading that takes no import as
/// binding a name reads them as certain: the edges that are possible
/// since an import of the package's file binds the name that a `from`
/// statement imports to another thing than the module, on an order that
/// counts (2.24, 2.52).
fn possible_by_an_import(codebase: &model::Codebase, as_read: &AsRead) -> usize {
    let mut unbound = codebase.clone();
    for (_, import) in &mut unbound.imports {
        import.binds = None;
    }
    let certain: BTreeSet<model::graph::Edge> = model::written::read(&unbound)
        .edges
        .into_iter()
        .filter(|edge| edge.certainty == Certainty::Certain)
        .collect();
    let possible = as_read.edges.iter().filter(|edge| {
        let sure = model::graph::Edge {
            certainty: Certainty::Certain,
            ..(*edge).clone()
        };
        edge.certainty == Certainty::Possible && certain.contains(&sure)
    });
    possible.count()
}

/// Adds to `census` what `drawn`, read by the model as `as_read` from
/// `codebase`, holds of each consequence, in the order of [`NAMES`].
pub(crate) fn counted(
    census: &mut [usize; COUNTS],
    drawn: &Written,
    codebase: &model::Codebase,
    as_read: &AsRead,
) {
    let Layout::Projects(projects) = &drawn.layout else {
        return;
    };
    let possible = |edge: &&model::graph::Edge| edge.certainty == Certainty::Possible;
    let of = |way: Way| as_read.borne.values().filter(move |borne| borne.way == way);
    census[9] += as_read.edges.iter().filter(possible).count();
    census[10] += as_read.external.len();
    census[11] += as_read.missing.len();
    census[12] += of(Way::NamespacePackage).count();
    census[13] += of(Way::SeveralProjects).count();
    of_the_layout(census, projects);
    census[18] += possible_by_an_import(codebase, as_read);
    for (path, import) in &codebase.imports {
        let Some(module) = asked(&import.imported, path, codebase) else {
            continue;
        };
        let name = match &import.imported {
            Imported::Name { name, .. } => format!("{module}.{name}"),
            Imported::Module { .. } | Imported::Star { .. } => module.clone(),
        };
        let asked = Asked {
            codebase,
            projects,
            roots: &drawn.roots,
            name: &name,
            looked: look_up(&name, path, codebase),
        };
        let fails = |looked: &&Looked| looked.gives == Given::Nothing;
        let open = |looked: &&Looked| fails(looked) && (looked.outside.is_some() || !looked.first);
        let (outcomes, failing) = (
            asked.looked.len(),
            asked.looked.iter().filter(fails).count(),
        );
        let opened = asked.looked.iter().filter(open).count();
        let mut common = asked.looked.iter().map(Asked::loaded);
        let first: Vec<&String> = common.next().unwrap_or_default();
        let all = common.fold(first, |all, loaded| {
            all.into_iter()
                .filter(|file| loaded.contains(file))
                .collect()
        });
        census[0] += usize::from(asked.looked.iter().any(|looked| asked.passes(looked)));
        census[1] += usize::from(outcomes > 1);
        census[2] += usize::from(failing > 0 && failing < outcomes);
        census[3] += usize::from(failing == outcomes && opened > 0 && opened < outcomes);
        census[4] += usize::from(asked.held_as_different_things());
        census[5] += usize::from(does_not_always_count(projects, path, codebase));
        census[6] += usize::from(module_name(path, codebase).is_none());
        census[7] += usize::from(path.ends_with("__init__.py"));
        census[8] += usize::from(outcomes > 1 && !all.is_empty());
    }
}
