// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's `pyproject.toml` states of its roots, read from its tables as text (1.23 to 1.31 of `docs/spec/graph.md`).
//!
//! The model reads no file: the file's tables are given as [`Value`]s, and
//! the paths that the tree holds beside them.

use std::collections::BTreeMap;

use super::codebase::TOP;
use super::roots::States;

/// A value of a project's file, as its tables give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// A text.
    Text(String),
    /// A list.
    List(Vec<Value>),
    /// A table, by its keys.
    Table(BTreeMap<String, Value>),
    /// A value of another kind: a number, a boolean, a date.
    Other,
}

/// What a project's file states of its roots, as this version reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// These folders, each a path from the tree's top, in their order (1.29).
    Roots(Vec<String>),
    /// Nothing that 1.25 to 1.28 read: the root is inferred (1.18).
    Nothing,
    /// A form that this version does not read: the root is inferred, and
    /// an answer says that the file was not read for its roots (1.31).
    NotRead,
    /// The file cannot be read (1.30).
    Unread,
}

impl Reading {
    /// Returns what the project states, as the roots are found from it:
    /// the folders read, nothing where nothing is read or the form is not
    /// read, and unread where the file cannot be read.
    #[must_use]
    pub fn states(&self) -> States {
        match self {
            Self::Roots(folders) => States::Roots(folders.clone()),
            Self::Nothing | Self::NotRead => States::Nothing,
            Self::Unread => States::Unread,
        }
    }
}

/// The backend of a file that names none, as pip and uv build it (1.23).
const SETUPTOOLS: &str = "setuptools.build_meta";

/// Returns the value at `keys` of `table`, one key a level down.
fn at<'v>(table: &'v BTreeMap<String, Value>, keys: &[&str]) -> Option<&'v Value> {
    let (last, above) = keys.split_last()?;
    let mut table = table;
    for key in above {
        match table.get(*key) {
            Some(Value::Table(inner)) => table = inner,
            Some(_) | None => return None,
        }
    }
    table.get(*last)
}

/// Returns the folder that `path` names from the project's `folder`, a path from the tree's top (1.24); none where `path` begins with `/` or climbs above the top.
fn placed(folder: &str, path: &str) -> Option<String> {
    if path.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = if folder == TOP {
        Vec::new()
    } else {
        folder.split('/').collect()
    };
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(if parts.is_empty() {
        TOP.to_owned()
    } else {
        parts.join("/")
    })
}

/// Returns the path of `name` in `folder`.
fn joined(folder: &str, name: &str) -> String {
    if folder == TOP {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// Returns the texts of `value`, a list of texts; none where it is anything else.
fn texts(value: &Value) -> Option<Vec<&str>> {
    let Value::List(items) = value else {
        return None;
    };
    items
        .iter()
        .map(|item| match item {
            Value::Text(text) => Some(text.as_str()),
            Value::List(_) | Value::Table(_) | Value::Other => None,
        })
        .collect()
}

/// Returns the reading of `folders`, each the folder that a key named or none where it named one above the top: unread where any is none, not read where there is none, an empty list being a form that this version does not read, and else the folders, each once at its first place.
fn stating(folders: Vec<Option<String>>) -> Reading {
    let Some(folders) = folders.into_iter().collect::<Option<Vec<String>>>() else {
        return Reading::Unread;
    };
    let mut kept: Vec<String> = Vec::new();
    for folder in folders {
        if !kept.contains(&folder) {
            kept.push(folder);
        }
    }
    if kept.is_empty() {
        Reading::NotRead
    } else {
        Reading::Roots(kept)
    }
}

/// Returns the reading of `folders` in the order of their paths.
fn sorted(mut folders: Vec<Option<String>>) -> Reading {
    folders.sort();
    stating(folders)
}

/// Returns what the one folder at `keys` states, read from the project's `folder` (1.28).
fn one(folder: &str, file: &BTreeMap<String, Value>, keys: &[&str]) -> Reading {
    match at(file, keys) {
        None => Reading::Nothing,
        Some(Value::Text(path)) => stating(vec![placed(folder, path)]),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => Reading::Unread,
    }
}

/// Returns what setuptools' list of `names` states: the project's `folder`, where it lists a name; not read, where it is empty; unread, where it is no list of texts.
fn listing(folder: &str, names: &Value) -> Reading {
    texts(names).map_or(Reading::Unread, |names| {
        if names.is_empty() {
            Reading::NotRead
        } else {
            stating(vec![Some(folder.to_owned())])
        }
    })
}

/// Returns what a project of setuptools states (1.25, 1.31).
fn setuptools(folder: &str, file: &BTreeMap<String, Value>, paths: &[String]) -> Reading {
    let beside = |name: &str| paths.contains(&joined(folder, name));
    if beside("setup.py") || beside("setup.cfg") {
        return Reading::NotRead;
    }
    if let Some(dirs) = at(file, &["tool", "setuptools", "package-dir"]) {
        let Value::Table(dirs) = dirs else {
            return Reading::Unread;
        };
        if dirs.values().any(|dir| !matches!(dir, Value::Text(_))) {
            return Reading::Unread;
        }
        if dirs.keys().any(|name| !name.is_empty()) {
            return Reading::NotRead;
        }
        if let Some(Value::Text(root)) = dirs.get("") {
            return stating(vec![placed(folder, root)]);
        }
    }
    match at(file, &["tool", "setuptools", "packages"]) {
        Some(Value::Table(packages)) => match packages.get("find") {
            Some(Value::Table(find)) => match find.get("where") {
                None => stating(vec![Some(folder.to_owned())]),
                Some(wheres) => texts(wheres).map_or(Reading::Unread, |wheres| {
                    stating(wheres.iter().map(|path| placed(folder, path)).collect())
                }),
            },
            Some(_) | None => Reading::Unread,
        },
        Some(names) => listing(folder, names),
        None => match at(file, &["tool", "setuptools", "py-modules"]) {
            None => Reading::Nothing,
            Some(names) => listing(folder, names),
        },
    }
}

/// The keys of hatchling's tables that place files in a way that this version does not read (1.31).
const HATCH_NOT_READ: [&[&str]; 6] = [
    &["tool", "hatch", "build", "sources"],
    &["tool", "hatch", "build", "only-include"],
    &["tool", "hatch", "build", "dev-mode-exact"],
    &["tool", "hatch", "build", "targets", "wheel", "sources"],
    &["tool", "hatch", "build", "targets", "wheel", "only-include"],
    &[
        "tool",
        "hatch",
        "build",
        "targets",
        "wheel",
        "dev-mode-dirs",
    ],
];

/// Returns what a project of hatchling states (1.26, 1.31).
fn hatchling(folder: &str, file: &BTreeMap<String, Value>) -> Reading {
    if HATCH_NOT_READ.iter().any(|keys| at(file, keys).is_some()) {
        return Reading::NotRead;
    }
    if let Some(dirs) = at(file, &["tool", "hatch", "build", "dev-mode-dirs"]) {
        return texts(dirs).map_or(Reading::Unread, |dirs| {
            sorted(dirs.iter().map(|path| placed(folder, path)).collect())
        });
    }
    match at(
        file,
        &["tool", "hatch", "build", "targets", "wheel", "packages"],
    ) {
        None => Reading::Nothing,
        Some(packages) => texts(packages).map_or(Reading::Unread, |packages| {
            if packages.is_empty() {
                return stating(vec![Some(folder.to_owned())]);
            }
            let above = |package: &str| {
                let package = package.trim_end_matches('/');
                placed(
                    folder,
                    package.rsplit_once('/').map_or("", |(above, _)| above),
                )
            };
            sorted(packages.iter().map(|package| above(package)).collect())
        }),
    }
}

/// Returns what a project of flit-core states (1.27, 1.31): the folder, `src` or the project's own, under which the module that it names stands, as a folder or as a file ending in `.py`.
fn flit(folder: &str, file: &BTreeMap<String, Value>, paths: &[String]) -> Reading {
    let name = match at(file, &["tool", "flit", "module", "name"]) {
        None => return Reading::Nothing,
        Some(Value::Text(name)) => name,
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return Reading::Unread,
    };
    if name.split('.').any(str::is_empty) {
        return Reading::Unread;
    }
    let module = name.replace('.', "/");
    let holds = |root: &str| {
        let place = joined(root, &module);
        paths.iter().any(|path| {
            *path == format!("{place}.py")
                || path
                    .strip_prefix(&place)
                    .is_some_and(|rest| rest.starts_with('/'))
        })
    };
    let src = joined(folder, "src");
    match (holds(&src), holds(folder)) {
        (true, false) => stating(vec![Some(src)]),
        (false, true) => stating(vec![Some(folder.to_owned())]),
        (true, true) | (false, false) => Reading::NotRead,
    }
}

/// Returns what a project of poetry-core states (1.28): the folder that each table of its `packages` names under `from`, the project's own where it names none, in the order of their paths.
fn poetry(folder: &str, file: &BTreeMap<String, Value>) -> Reading {
    let Some(packages) = at(file, &["tool", "poetry", "packages"]) else {
        return Reading::Nothing;
    };
    let Value::List(items) = packages else {
        return Reading::Unread;
    };
    if items.is_empty() {
        return Reading::Nothing;
    }
    let mut folders = Vec::new();
    for item in items {
        let Value::Table(item) = item else {
            return Reading::Unread;
        };
        folders.push(match item.get("from") {
            None => Some(folder.to_owned()),
            Some(Value::Text(path)) => placed(folder, path),
            Some(Value::List(_) | Value::Table(_) | Value::Other) => return Reading::Unread,
        });
    }
    sorted(folders)
}

/// Returns what the project at `folder` states of its roots, read from `file`, the table of its `pyproject.toml`, or none where the file is no TOML; `paths` are the paths of every file that the tree holds, from its top (1.23 to 1.31).
///
/// The backend is the file's `build-system.build-backend`, setuptools'
/// where it names none; the keys of that backend's own table are read and
/// no others.
#[must_use]
pub fn stated(folder: &str, file: Option<&Value>, paths: &[String]) -> Reading {
    let Some(Value::Table(file)) = file else {
        return Reading::Unread;
    };
    let backend = match at(file, &["build-system", "build-backend"]) {
        None => SETUPTOOLS,
        Some(Value::Text(backend)) => backend.as_str(),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return Reading::Unread,
    };
    match backend {
        "setuptools.build_meta" | "setuptools.build_meta:__legacy__" => {
            setuptools(folder, file, paths)
        }
        "hatchling.build" => hatchling(folder, file),
        "flit_core.buildapi" => flit(folder, file, paths),
        "uv_build" => one(
            folder,
            file,
            &["tool", "uv", "build-backend", "module-root"],
        ),
        "poetry.core.masonry.api" => poetry(folder, file),
        "pdm.backend" => one(folder, file, &["tool", "pdm", "build", "package-dir"]),
        _ => Reading::NotRead,
    }
}
