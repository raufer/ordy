// SPDX-License-Identifier: MIT OR Apache-2.0
//! A drawn codebase given to `link`, as files with their facts, and to the reference model, as its own codebase: the hop word of each statement, read by a table of this file from where it stands, and the names that each file binds.

use std::num::NonZeroU32;

use facts::{
    Body, Change, ContentId, Defined, Definition, Enclosure, Extent, Extractor, Facts, Header,
    Names, ParseStatus, Place, Within,
};
use model::graph::{IMPORT_STATEMENT, Loads};
use model::written::{Found, Given, Rooted, look_up, package, read};
use model::{Imported, Origin};
use ordy_graph::{Kind, LazyMode};

use super::{Layout, Stands, Statement, Written};

/// Returns the module that `imported`, written in the file at `path`,
/// names from the top: `a.b.c` for `import a.b.c`, `a.b` for `from a.b
/// import c`, and a relative name read from the file's package; none
/// where a relative name names nothing.
pub(crate) fn asked(imported: &Imported, path: &str, codebase: &model::Codebase) -> Option<String> {
    let origin = match imported {
        Imported::Module { module } => return Some(module.clone()),
        Imported::Name { origin, .. } | Imported::Star { origin } => origin,
    };
    match origin {
        Origin::Absolute { module } => Some(module.clone()),
        Origin::Relative { level, module } => {
            let package = package(path, codebase)?;
            let mut parts: Vec<&str> = package.split('.').collect();
            let dropped = usize::try_from(level.get()).ok()?.checked_sub(1)?;
            let kept = parts.len().checked_sub(dropped).filter(|kept| *kept > 0)?;
            parts.truncate(kept);
            parts.extend(module.as_deref());
            Some(parts.join("."))
        }
    }
}

/// The place of a drawn list of lazy modules, and of a use: the first
/// line.
const PLACE: Place = Place {
    line: NonZeroU32::MIN,
    column: NonZeroU32::MIN,
};

/// Returns the innermost of `chain` as its index among `enclosures`, to
/// which each body and guard of the chain is added once, after the one
/// that it stands in; none for a chain of nothing.
fn enclosed(enclosures: &mut Vec<Enclosure>, chain: Vec<Within>) -> Option<u32> {
    let mut inside = None;
    for within in chain {
        let enclosure = Enclosure { within, inside };
        let held = enclosures.iter().position(|held| *held == enclosure);
        let at = held.unwrap_or_else(|| {
            enclosures.push(enclosure);
            enclosures.len().saturating_sub(1)
        });
        inside = u32::try_from(at).ok();
    }
    inside
}

impl Statement {
    /// Returns the import as a file's facts hold it, with what it stands
    /// in among `enclosures`.
    fn as_facts(&self, enclosures: &mut Vec<Enclosure>) -> facts::Import {
        let origin = |origin: &Origin| match origin {
            Origin::Absolute { module } => facts::Origin::Absolute {
                module: module.clone(),
            },
            Origin::Relative { level, module } => facts::Origin::Relative {
                level: *level,
                module: module.clone(),
            },
        };
        let alias = self.alias.map(str::to_owned);
        let imported = match &self.imported {
            Imported::Module { module } => facts::Imported::Module {
                module: module.clone(),
                alias,
            },
            Imported::Name { origin: from, name } => facts::Imported::Name {
                origin: origin(from),
                name: name.clone(),
                alias,
            },
            Imported::Star { origin: from } => facts::Imported::Star {
                origin: origin(from),
            },
        };
        facts::Import {
            imported,
            place: Place {
                line: self.line,
                column: NonZeroU32::MIN,
            },
            within: enclosed(enclosures, self.stands.within()),
            lazy: self.lazy,
            used_while_loading: self.used.then_some(PLACE),
        }
    }

    /// Returns the hop word of the statement, as 2.6 of the graph page
    /// reads where it stands: for types only in the body of an `if
    /// TYPE_CHECKING:`; else later in a function or a method; else at
    /// import, or later where its bound name is not used while its module
    /// loads and it is lazy: written `lazy`, or made lazy by the run's
    /// mode or its file's list, outside a class body, the `try` clause
    /// and a star import, which Python keeps eager.
    fn loads(&self) -> Loads {
        match self.stands {
            Stands::TypeChecking
            | Stands::FunctionUnderTypeChecking
            | Stands::TypeCheckingInFunction => Loads::ForTypes,
            Stands::Function | Stands::Method | Stands::ClassInFunction => Loads::Later,
            Stands::Top | Stands::If | Stands::With | Stands::Class | Stands::Try => {
                let kept_eager = matches!(self.stands, Stands::Class | Stands::Try)
                    || matches!(self.imported, Imported::Star { .. });
                let lazy = self.lazy || (self.made_lazy && !kept_eager);
                if lazy && !self.used {
                    Loads::Later
                } else {
                    Loads::AtImport
                }
            }
        }
    }

    /// Returns the import as the model takes it, with its hop word and the
    /// line on which its statement starts.
    pub(crate) fn as_modelled(&self) -> model::Import {
        model::Import {
            imported: self.imported.clone(),
            loads: self.loads(),
            statement: None,
            line: self.line,
        }
    }

    /// Returns the name that the import binds in its module, where it
    /// stands where a statement binds one: its alias, else the first part
    /// of `import a.b`, else the name imported.
    fn binds(&self) -> Option<&str> {
        let written = match &self.imported {
            Imported::Module { module } => module.split('.').next(),
            Imported::Name { name, .. } => Some(name.as_str()),
            Imported::Star { .. } => None,
        };
        self.stands
            .binds_in_the_module()
            .then_some(self.alias.or(written))
            .flatten()
    }
}

/// Returns the root `root` and those after it, `more`, as one project
/// gives them: stated where there are several, and inferred where there
/// is one, by `stated` and `inferred`.
fn rooted<R>(
    roots: &[&str],
    stated: impl Fn(String, Vec<String>) -> R,
    inferred: impl Fn(String) -> R,
) -> Option<R> {
    let (first, more) = roots.split_first()?;
    let more: Vec<String> = more.iter().map(|root| (*root).to_owned()).collect();
    Some(if more.is_empty() {
        inferred((*first).to_owned())
    } else {
        stated((*first).to_owned(), more)
    })
}

impl Written {
    /// Returns what is found of the codebase's roots, as the model holds
    /// it: the roots given, or each project with the roots that it gives.
    pub(crate) fn found(&self) -> Found {
        let stated = |root, more| Rooted::Stated {
            root,
            more,
            dropped: Vec::new(),
        };
        let inferred = |root| Rooted::Inferred {
            root,
            dropped: Vec::new(),
        };
        match self.layout {
            Layout::Given(roots) => {
                Found::Given(roots.iter().map(|root| (*root).to_owned()).collect())
            }
            Layout::Projects(projects) => Found::Projects(
                projects
                    .iter()
                    .filter_map(|(folder, roots)| {
                        Some(((*folder).to_owned(), rooted(roots, stated, inferred)?))
                    })
                    .collect(),
            ),
        }
    }

    /// Returns what is found of the codebase's roots, as `link` takes it.
    pub(crate) fn found_to_link(&self) -> ordy_graph::Found {
        let stated = |root, more| ordy_graph::Rooted::Stated {
            root,
            more,
            dropped: Vec::new(),
        };
        let inferred = |root| ordy_graph::Rooted::Inferred {
            root,
            dropped: Vec::new(),
        };
        match self.layout {
            Layout::Given(roots) => {
                ordy_graph::Found::Given(roots.iter().map(|root| (*root).to_owned()).collect())
            }
            Layout::Projects(projects) => ordy_graph::Found::Projects(
                projects
                    .iter()
                    .filter_map(|(folder, roots)| {
                        Some(((*folder).to_owned(), rooted(roots, stated, inferred)?))
                    })
                    .collect(),
            ),
        }
    }

    /// Marks each import that the run's lazy mode, or its file's list of
    /// lazy modules, makes lazy: under the mode `all` every one, and else
    /// one whose module, from the top, its file lists.
    pub(super) fn mark_lazy(&mut self) {
        let bare = self.defined();
        let all = self.lazy == LazyMode::All;
        for ((path, imports), listed) in self.paths.iter().zip(&mut self.imports).zip(&self.listed)
        {
            for import in imports {
                let module = asked(&import.imported, path, &bare);
                let listed = listed.as_ref().zip(module);
                import.made_lazy =
                    all || listed.is_some_and(|(list, module)| list.contains(&module));
            }
        }
    }

    /// Returns each file's facts, in the order of the paths: its imports,
    /// and its definitions that stand in no function or method, whose
    /// bodies' names a file's facts leave out.
    pub(crate) fn facts(&self) -> Vec<Facts> {
        let in_function = |within: &[Within]| {
            within.iter().any(|around| {
                matches!(
                    around,
                    Within::Body(Body::Function { .. } | Body::Method { .. })
                )
            })
        };
        let definitions = |file: usize, enclosures: &mut Vec<Enclosure>| {
            let drawn = self.definitions.get(file).map(Vec::as_slice);
            drawn
                .unwrap_or_default()
                .iter()
                .filter(|(_, stands)| !in_function(&stands.within()))
                .map(|(name, stands)| Definition {
                    defined: Defined::Assignment,
                    name: (*name).to_owned(),
                    place: PLACE,
                    within: enclosed(enclosures, stands.within()),
                })
                .collect()
        };
        let lists = |file: usize| {
            let listed = self.listed.get(file).cloned().flatten();
            let set = |names| Names {
                place: PLACE,
                guards: Vec::new(),
                change: Change::Sets,
                names,
                extent: Extent::Whole,
            };
            listed.map(set).into_iter().collect()
        };
        self.imports
            .iter()
            .enumerate()
            .map(|(file, imports)| {
                let mut enclosures = Vec::new();
                let imports = imports
                    .iter()
                    .map(|import| import.as_facts(&mut enclosures))
                    .collect();
                let definitions = definitions(file, &mut enclosures);
                Facts {
                    header: Header {
                        extractor: Extractor::new(1),
                        content: ContentId::of(b""),
                        parse: ParseStatus::Valid,
                        caps: Vec::new(),
                    },
                    enclosures,
                    definitions,
                    imports,
                    lazy_modules: lists(file),
                    all: Vec::new(),
                }
            })
            .collect()
    }

    /// Returns the kind drawn for the file at `path`: a test file under a
    /// folder `b`, and a source file otherwise.
    pub(crate) fn kind(path: &str) -> Kind {
        if path.contains("b/") {
            Kind::Test
        } else {
            Kind::Source
        }
    }

    /// Returns the codebase with no import, as the model takes it: its
    /// files, what is found of its roots, and each name that a file binds
    /// at its top level by a definition, `__path__` among them, by which
    /// an `__init__.py` extends its path.
    fn defined(&self) -> model::Codebase {
        let binds = self.paths.iter().zip(&self.definitions);
        let binds = binds.flat_map(|(path, definitions)| {
            let bound = definitions
                .iter()
                .filter(|(_, stands)| stands.binds_in_the_module());
            bound.map(move |(name, _)| (path.clone(), (*name).to_owned()))
        });
        model::Codebase {
            files: self.paths.clone(),
            found: self.found(),
            imports: Vec::new(),
            binds: binds.collect(),
        }
    }

    /// Returns the codebase as the model takes it: each import with its
    /// hop word, and each name that a file binds at its top level, by a
    /// definition or by an import other than one that names the module of
    /// that name in the file's own package: one that, read alone in the
    /// codebase with its definitions, gives an edge by an import
    /// statement to a file that the name of that module gives the file.
    pub(crate) fn modelled(&self) -> model::Codebase {
        let mut codebase = self.defined();
        let mut binds = Vec::new();
        for (path, imports) in self.paths.iter().zip(&self.imports) {
            for import in imports {
                let own = import.binds().filter(|bound| {
                    let module = package(path, &codebase).map_or_default(|package| {
                        look_up(&format!("{package}.{bound}"), path, &codebase)
                    });
                    let module: Vec<&String> = module
                        .iter()
                        .flat_map(|looked| match &looked.gives {
                            Given::File(file) => std::slice::from_ref(file),
                            Given::Several(files) => files.as_slice(),
                            Given::Package | Given::Nothing => &[],
                        })
                        .collect();
                    let named = named(&codebase, path, &import.as_modelled());
                    !named.iter().any(|file| module.contains(&file))
                });
                binds.extend(own.map(|bound| (path.clone(), bound.to_owned())));
            }
        }
        codebase.imports = self
            .paths
            .iter()
            .zip(&self.imports)
            .flat_map(|(path, imports)| {
                imports
                    .iter()
                    .map(move |import| (path.clone(), import.as_modelled()))
            })
            .collect();
        codebase.binds.extend(binds);
        codebase
    }
}

/// Returns the files that `import`, written in `file`, names by the model:
/// the target of each edge by an import statement that the model reads
/// from that import alone.
fn named(codebase: &model::Codebase, file: &str, import: &model::Import) -> Vec<String> {
    let alone = model::Codebase {
        imports: vec![(file.to_owned(), import.clone())],
        ..codebase.clone()
    };
    read(&alone)
        .edges
        .into_iter()
        .filter(|edge| edge.mechanism == IMPORT_STATEMENT)
        .map(|edge| edge.to)
        .collect()
}
