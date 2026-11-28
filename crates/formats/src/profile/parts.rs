// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots that a profile was read under, with the stated roots dropped and the projects passed over, and what its import statements name outside the codebase: each part as a reader holds it, its JSON value, and how it is read.
//!
//! `projects.rs` holds the list by project, which is read here among the
//! roots, and `held.rs` what holds across the lists of a part once each
//! is read.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

use super::held;
use super::listed::Bounded;
use super::projects::{Project, by_project};
use super::read::{ProfileError, count, object, refuse};

/// How a root was found (9.1 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RootSource {
    /// It was given.
    Given,
    /// A project's file states it.
    Stated {
        /// The path of the file that states it.
        file: String,
    },
    /// It was inferred from a project's files.
    Inferred,
}

/// A root that the graph was read under, with how it was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsedRoot {
    /// The root, the path of a folder from the top, or `.` for the top.
    pub folder: String,
    /// How it was found.
    pub source: RootSource,
}

/// Why a project was passed over (9.2 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its file is of a form that this version does not read, as these words of what read it say which thing makes it one.
    Form {
        /// The words that say which thing, cut as an output cuts a text.
        detail: String,
    },
    /// Its file is invalid, as these words of what read it say.
    Invalid {
        /// The words that say why, cut as an output cuts a text.
        detail: String,
    },
}

impl Why {
    /// The word of a file of a form that is not read.
    pub const FORM: &'static str = "form";
    /// The word of an invalid file.
    pub const INVALID: &'static str = "invalid";
}

/// A project passed over, by its file, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassedOver {
    /// The path of the project's `pyproject.toml`.
    pub file: String,
    /// Why it was passed over.
    pub why: Why,
}

/// A root that a project's file states, dropped: the codebase holds no file at the path judged for it, and the project keeps its other stated roots (9.3 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedRoot {
    /// The root, the path of a folder from the top.
    pub folder: String,
    /// The path of the `pyproject.toml` that states it.
    pub file: String,
    /// The path judged for the root, where it is not the root itself: a path under the root.
    pub judged: Option<String>,
}

/// The roots that the graph was read under, the stated roots dropped, and the projects passed over (section 9 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roots {
    /// The roots, in the codebase's order (1.7 of `docs/spec/graph.md`).
    pub used: Bounded<UsedRoot>,
    /// The stated roots dropped, in the order of their files' paths and then in the order stated.
    pub dropped: Bounded<DroppedRoot>,
    /// The projects passed over, in the order of their files' paths.
    pub passed_over: Bounded<PassedOver>,
    /// Each project with what it gave, the top first and then in the order of the projects' folders.
    pub by_project: Bounded<Project>,
}

/// An external package, by its import root, with how many statements name it and whether it is of the standard library (10.2 and 10.5 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// The import root.
    pub name: String,
    /// How many statements name it: one or more.
    pub statements: u64,
    /// Whether its import root is of the standard library, as whoever wrote the profile says.
    pub standard_library: bool,
}

impl Package {
    /// The key under which a package says whether it is of the standard library.
    pub const STANDARD_LIBRARY: &'static str = "standard_library";
}

/// How much of what the statements name outside the codebase is of the standard library (10.9 of `docs/spec/profile.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StandardLibrary {
    /// How many of the external packages are of the standard library: of every package, and not of those named alone.
    pub packages: u64,
    /// How many statements name an external package of the standard library, a statement that names several of them counted once.
    pub statements: u64,
}

/// What the codebase's statements name outside it (10.2 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct External {
    /// How many statements name an external package.
    pub statements: u64,
    /// How many of the packages are of the standard library, and how many statements name one.
    pub standard_library: StandardLibrary,
    /// The external packages, the one that the most statements name first, and those named by as many in the order of their names, whichever are of the standard library.
    pub packages: Bounded<Package>,
}

/// The codebase's missing imports, counted two ways (10.3 of `docs/spec/profile.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Missing {
    /// How many statements write a missing import.
    pub statements: u64,
    /// How many missing imports the codebase as read keeps, one for each file, name and hop word.
    pub names: u64,
}

/// What the codebase's import statements name that is no file of it (section 10 of `docs/spec/profile.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Imports {
    /// The external packages that they name.
    pub external: External,
    /// The missing imports.
    pub missing: Missing,
}

/// Returns `root`, a root that the graph was read under, as a JSON value: its `folder`, its `source`, and its `file` where it is stated.
pub(super) fn used_value(root: &UsedRoot) -> Value {
    let mut fields = Map::new();
    fields.insert("folder".to_owned(), json!(root.folder));
    let (source, file) = match &root.source {
        RootSource::Given => ("given", None),
        RootSource::Stated { file } => ("stated", Some(file)),
        RootSource::Inferred => ("inferred", None),
    };
    fields.insert("source".to_owned(), json!(source));
    if let Some(file) = file {
        fields.insert("file".to_owned(), json!(file));
    }
    Value::Object(fields)
}

/// Returns `dropped`, a root dropped, as a JSON value: its `folder`, its `file`, and its `judged` where it has one.
pub(super) fn dropped_value(dropped: &DroppedRoot) -> Value {
    let mut fields = Map::new();
    fields.insert("folder".to_owned(), json!(dropped.folder));
    fields.insert("file".to_owned(), json!(dropped.file));
    if let Some(judged) = &dropped.judged {
        fields.insert("judged".to_owned(), json!(judged));
    }
    Value::Object(fields)
}

/// Writes `why` into `fields`: its word under `why`, and its words under `detail`.
pub(super) fn why_into(fields: &mut Map<String, Value>, why: &Why) {
    let (word, detail) = match why {
        Why::Form { detail } => (Why::FORM, detail),
        Why::Invalid { detail } => (Why::INVALID, detail),
    };
    fields.insert("why".to_owned(), json!(word));
    fields.insert("detail".to_owned(), json!(detail));
}

impl Roots {
    /// Returns the part as a JSON value: `used`, `dropped`, `passed_over` and `by_project`.
    pub(crate) fn value(&self) -> Value {
        let passed_over = self.passed_over.value("projects", |passed| {
            let mut fields = Map::new();
            fields.insert("file".to_owned(), json!(passed.file));
            why_into(&mut fields, &passed.why);
            Value::Object(fields)
        });
        let mut fields = Map::new();
        fields.insert("used".to_owned(), self.used.value("roots", used_value));
        fields.insert(
            "dropped".to_owned(),
            self.dropped.value("roots", dropped_value),
        );
        fields.insert("passed_over".to_owned(), passed_over);
        fields.insert(
            "by_project".to_owned(),
            self.by_project.value("projects", Project::value),
        );
        Value::Object(fields)
    }
}

impl Imports {
    /// Returns the part as a JSON value: `external` and `missing`.
    pub(crate) fn value(&self) -> Value {
        let packages = self.external.packages.value("names", |package| {
            json!({
                "name": package.name,
                "statements": package.statements,
                Package::STANDARD_LIBRARY: package.standard_library
            })
        });
        let library = self.external.standard_library;
        json!({
            "external": {
                "statements": self.external.statements,
                "packages": packages,
                Package::STANDARD_LIBRARY: {
                    "packages": library.packages,
                    "statements": library.statements
                }
            },
            "missing": { "statements": self.missing.statements, "names": self.missing.names }
        })
    }
}

/// What a bounded list must hold, said once for every reader of one.
const BOUNDED: &str = "`count`, how many items it names, the lesser of `total` and 100; `total`, how many there are; `truncated`, whether `total` is more than `count`; and the items";

/// Returns the items under `key` of `part`, a bounded list, each read by `item`, held together.
pub(super) fn bounded<T>(
    part: &Map<String, Value>,
    key: &str,
    field: &'static str,
    item: impl Fn(&Map<String, Value>) -> Option<T>,
) -> Result<Bounded<T>, ProfileError> {
    let refused = || refuse(field, BOUNDED);
    let whole = |key: &str| part.get(key).and_then(Value::as_u64).ok_or_else(refused);
    let items = part
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(refused)?
        .iter()
        .map(|each| each.as_object().and_then(&item))
        .collect::<Option<Vec<T>>>()
        .ok_or_else(refused)?;
    let truncated = part
        .get("truncated")
        .and_then(Value::as_bool)
        .ok_or_else(refused)?;
    Bounded::read(whole("count")?, whole("total")?, items)
        .filter(|list| list.truncated() == truncated)
        .ok_or_else(refused)
}

/// Returns what stands at `key` of `fields`: `Ok(None)` where nothing does, `Ok(Some)` with a text that is not empty, and `Err` where anything else does, an empty text, another kind or `null` among it.
pub(super) fn optional(fields: &Map<String, Value>, key: &str) -> Result<Option<String>, ()> {
    fields.get(key).map_or(Ok(None), |value| {
        value
            .as_str()
            .filter(|text| !text.is_empty())
            .map(|text| Some(text.to_owned()))
            .ok_or(())
    })
}

/// Returns the text at `key` of `fields`, where it is a text that is not empty.
fn text(fields: &Map<String, Value>, key: &str) -> Option<String> {
    fields
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// Returns whether `judged` is a path under `folder`, both from the folder's top, `.` for the top: each part after the folder's is a name, none empty and none `.` or `..`.
fn under(folder: &str, judged: &str) -> bool {
    let rest = if folder == "." {
        Some(judged)
    } else {
        judged
            .strip_prefix(folder)
            .and_then(|rest| rest.strip_prefix('/'))
    };
    rest.is_some_and(|rest| rest.split('/').all(|part| !matches!(part, "" | "." | "..")))
}

/// Returns the root dropped that `fields` state, with the path judged for it where they give one: none where they lack a folder or a file, or give a path judged that is no text, is empty or is no path under the folder, the folder itself among them.
pub(super) fn dropped_root(fields: &Map<String, Value>) -> Option<DroppedRoot> {
    let folder = text(fields, "folder")?;
    let judged = optional(fields, "judged").ok()?;
    let file = text(fields, "file")?;
    judged
        .as_ref()
        .is_none_or(|judged| under(&folder, judged))
        .then_some(DroppedRoot {
            folder,
            file,
            judged,
        })
}

/// Returns the root that `fields` state, with how it was found: none where they lack a folder, give another source, or give a `file` where the source is not `stated` or none where it is.
pub(super) fn used_root(fields: &Map<String, Value>) -> Option<UsedRoot> {
    let folder = text(fields, "folder")?;
    let file = optional(fields, "file").ok()?;
    let source = match (fields.get("source").and_then(Value::as_str)?, file) {
        ("given", None) => RootSource::Given,
        ("stated", Some(file)) => RootSource::Stated { file },
        ("inferred", None) => RootSource::Inferred,
        _ => return None,
    };
    Some(UsedRoot { folder, source })
}

/// Returns why `fields` say a project was passed over, with the words that its `why` calls for: none where they give another `why` or lack the `detail`.
pub(super) fn why(fields: &Map<String, Value>) -> Option<Why> {
    let detail = text(fields, "detail");
    match fields.get("why").and_then(Value::as_str)? {
        Why::FORM => Some(Why::Form { detail: detail? }),
        Why::INVALID => Some(Why::Invalid { detail: detail? }),
        _ => None,
    }
}

/// Returns the roots that `fields` state: those used, each a folder once with its source; the stated roots dropped, each with its file; the projects passed over, each with why, in the order of their files' paths, each once; and each project with what it gave, held together with the three.
pub(super) fn roots(fields: &Map<String, Value>) -> Result<Roots, ProfileError> {
    let used = bounded(
        object(fields, "used", "roots.used")?,
        "roots",
        "roots.used",
        used_root,
    )?;
    let once = used.items().iter().enumerate().all(|(place, root)| {
        used.items()
            .iter()
            .skip(place + 1)
            .all(|other| other.folder != root.folder)
    });
    if !once {
        return Err(refuse("roots.used", "roots each named once"));
    }
    let dropped = bounded(
        object(fields, "dropped", "roots.dropped")?,
        "roots",
        "roots.dropped",
        dropped_root,
    )?;
    let in_order = dropped
        .items()
        .windows(2)
        .all(|pair| matches!(pair, [before, after] if before.file <= after.file));
    if !in_order {
        return Err(refuse(
            "roots.dropped",
            "roots dropped in the order of their files' paths",
        ));
    }
    let passed_over = bounded(
        object(fields, "passed_over", "roots.passed_over")?,
        "projects",
        "roots.passed_over",
        |passed| {
            Some(PassedOver {
                file: text(passed, "file")?,
                why: why(passed)?,
            })
        },
    )?;
    let ordered = passed_over
        .items()
        .windows(2)
        .all(|pair| matches!(pair, [before, after] if before.file < after.file));
    if !ordered {
        return Err(refuse(
            "roots.passed_over",
            "projects in the order of their files' paths, each once",
        ));
    }
    let roots = Roots {
        used,
        dropped,
        passed_over,
        by_project: by_project(object(fields, "by_project", "roots.by_project")?)?,
    };
    held::roots(&roots)?;
    Ok(roots)
}

/// Returns what `fields` state of the statements' imports outside the codebase: the statements that name external packages and each package with its own count and whether it is of the standard library, the one that the most statements name first, and the missing imports counted two ways.
pub(super) fn imports(fields: &Map<String, Value>) -> Result<Imports, ProfileError> {
    let external = object(fields, "external", "imports.external")?;
    let statements = count(external, "statements", "imports.external.statements")?;
    let packages = bounded(
        object(external, "packages", "imports.external.packages")?,
        "names",
        "imports.external.packages",
        |package| {
            let name = text(package, "name")?;
            let named = package.get("statements").and_then(Value::as_u64)?;
            let standard_library = package
                .get(Package::STANDARD_LIBRARY)
                .and_then(Value::as_bool)?;
            (1..=statements).contains(&named).then_some(Package {
                name,
                statements: named,
                standard_library,
            })
        },
    )?;
    let ordered = packages.items().windows(2).all(|pair| match pair {
        [before, after] => (after.statements, &before.name) < (before.statements, &after.name),
        _ => true,
    });
    let names: BTreeSet<&str> = packages
        .items()
        .iter()
        .map(|package| package.name.as_str())
        .collect();
    if !ordered || names.len() != packages.items().len() {
        return Err(refuse(
            "imports.external.packages",
            "packages each once, the one that the most statements name first and those named by as many in the order of their names, none named by more statements than `statements`",
        ));
    }
    let library = object(
        external,
        Package::STANDARD_LIBRARY,
        "imports.external.standard_library",
    )?;
    let standard_library = StandardLibrary {
        packages: count(
            library,
            "packages",
            "imports.external.standard_library.packages",
        )?,
        statements: count(
            library,
            "statements",
            "imports.external.standard_library.statements",
        )?,
    };
    let missing = object(fields, "missing", "imports.missing")?;
    let missing = Missing {
        statements: count(missing, "statements", "imports.missing.statements")?,
        names: count(missing, "names", "imports.missing.names")?,
    };
    let imports = Imports {
        external: External {
            statements,
            standard_library,
            packages,
        },
        missing,
    };
    held::imports(&imports)?;
    Ok(imports)
}
