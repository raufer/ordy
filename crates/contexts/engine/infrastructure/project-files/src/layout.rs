// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each build backend's keys state of a project's roots (1.23 to 1.31 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use ports::Reading;

use crate::value::Value;

/// The folder that names the tree's top.
const TOP: &str = ".";

/// The backend of a file that names none, as pip and uv build it (1.23).
const SETUPTOOLS: &str = "setuptools.build_meta";

/// A table of a project's file.
type Table = BTreeMap<String, Value>;

/// Returns the value at `keys` of `table`, one key a level down.
fn at<'v>(table: &'v Table, keys: &[&str]) -> Option<&'v Value> {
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

/// Returns why a file cannot be read, where `keys` holds a value of another kind than is read.
fn misread(keys: &[&str]) -> Reading {
    Reading::Unread(format!(
        "`{}` holds a value of another kind than is read",
        keys.join(".")
    ))
}

/// Returns the folder that `path` names from the project's `folder`, a path from the tree's top (1.24); why not, where `path` begins with `/` or climbs above the top.
fn placed(folder: &str, path: &str) -> Result<String, String> {
    if path.starts_with('/') {
        return Err(format!(
            "the folder `{path}` is named from the system's root"
        ));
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
                if parts.pop().is_none() {
                    return Err(format!("the folder `{path}` is above the tree's top"));
                }
            }
            name => parts.push(name),
        }
    }
    Ok(if parts.is_empty() {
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

/// Returns the reading of `folders`, each the folder that a key named or why it names none: unread where any names none, not read where there is none, an empty list being a form that this version does not read, and else the folders, each once at its first place.
fn stating(folders: Vec<Result<String, String>>) -> Reading {
    let folders = match folders.into_iter().collect::<Result<Vec<String>, String>>() {
        Ok(folders) => folders,
        Err(why) => return Reading::Unread(why),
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
fn sorted(folders: Vec<Result<String, String>>) -> Reading {
    match folders.into_iter().collect::<Result<Vec<String>, String>>() {
        Ok(mut folders) => {
            folders.sort();
            stating(folders.into_iter().map(Ok).collect())
        }
        Err(why) => Reading::Unread(why),
    }
}

/// Returns what the one folder at `keys` states, read from the project's `folder` (1.28).
fn one(folder: &str, file: &Table, keys: &[&str]) -> Reading {
    match at(file, keys) {
        None => Reading::Nothing,
        Some(Value::Text(path)) => stating(vec![placed(folder, path)]),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => misread(keys),
    }
}

/// Returns what setuptools' list at `keys`, `names`, states: the project's `folder`, where it lists a name; not read, where it is empty; unread, where it is no list of texts.
fn listing(folder: &str, keys: &[&str], names: &Value) -> Reading {
    match texts(names) {
        None => misread(keys),
        Some(names) if names.is_empty() => Reading::NotRead,
        Some(_) => stating(vec![Ok(folder.to_owned())]),
    }
}

/// Returns what a project of setuptools states (1.25, 1.31).
fn setuptools(folder: &str, file: &Table, paths: &[String]) -> Reading {
    let beside = |name: &str| paths.contains(&joined(folder, name));
    if beside("setup.py") || beside("setup.cfg") {
        return Reading::NotRead;
    }
    let dirs_at = ["tool", "setuptools", "package-dir"];
    if let Some(dirs) = at(file, &dirs_at) {
        let Value::Table(dirs) = dirs else {
            return misread(&dirs_at);
        };
        if dirs.values().any(|dir| !matches!(dir, Value::Text(_))) {
            return misread(&dirs_at);
        }
        if dirs.keys().any(|name| !name.is_empty()) {
            return Reading::NotRead;
        }
        if let Some(Value::Text(root)) = dirs.get("") {
            return stating(vec![placed(folder, root)]);
        }
    }
    let packages_at = ["tool", "setuptools", "packages"];
    let where_at = ["tool", "setuptools", "packages", "find", "where"];
    match at(file, &packages_at) {
        Some(Value::Table(packages)) => match packages.get("find") {
            Some(Value::Table(find)) => match find.get("where") {
                None => stating(vec![Ok(folder.to_owned())]),
                Some(wheres) => texts(wheres).map_or_else(
                    || misread(&where_at),
                    |wheres| stating(wheres.iter().map(|path| placed(folder, path)).collect()),
                ),
            },
            Some(_) | None => misread(&["tool", "setuptools", "packages", "find"]),
        },
        Some(names) => listing(folder, &packages_at, names),
        None => {
            let modules_at = ["tool", "setuptools", "py-modules"];
            at(file, &modules_at).map_or(Reading::Nothing, |names| {
                listing(folder, &modules_at, names)
            })
        }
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
fn hatchling(folder: &str, file: &Table) -> Reading {
    if HATCH_NOT_READ.iter().any(|keys| at(file, keys).is_some()) {
        return Reading::NotRead;
    }
    let dirs_at = ["tool", "hatch", "build", "dev-mode-dirs"];
    if let Some(dirs) = at(file, &dirs_at) {
        return texts(dirs).map_or_else(
            || misread(&dirs_at),
            |dirs| sorted(dirs.iter().map(|path| placed(folder, path)).collect()),
        );
    }
    let packages_at = ["tool", "hatch", "build", "targets", "wheel", "packages"];
    match at(file, &packages_at) {
        None => Reading::Nothing,
        Some(packages) => match texts(packages) {
            None => misread(&packages_at),
            Some(packages) if packages.is_empty() => stating(vec![Ok(folder.to_owned())]),
            Some(packages) => {
                let above = |package: &str| {
                    let package = package.trim_end_matches('/');
                    placed(
                        folder,
                        package.rsplit_once('/').map_or("", |(above, _)| above),
                    )
                };
                sorted(packages.iter().map(|package| above(package)).collect())
            }
        },
    }
}

/// Returns what a project of flit-core states (1.27, 1.31): the folder, `src` or the project's own, under which the module that it names stands, as a folder or as a file ending in `.py`.
fn flit(folder: &str, file: &Table, paths: &[String]) -> Reading {
    let name_at = ["tool", "flit", "module", "name"];
    let name = match at(file, &name_at) {
        None => return Reading::Nothing,
        Some(Value::Text(name)) => name,
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return misread(&name_at),
    };
    if name.split('.').any(str::is_empty) {
        return misread(&name_at);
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
        (true, false) => stating(vec![Ok(src)]),
        (false, true) => stating(vec![Ok(folder.to_owned())]),
        (true, true) | (false, false) => Reading::NotRead,
    }
}

/// Returns what a project of poetry-core states (1.28): the folder that each table of its `packages` names under `from`, the project's own where it names none, in the order of their paths.
fn poetry(folder: &str, file: &Table) -> Reading {
    let packages_at = ["tool", "poetry", "packages"];
    let Some(packages) = at(file, &packages_at) else {
        return Reading::Nothing;
    };
    let Value::List(items) = packages else {
        return misread(&packages_at);
    };
    if items.is_empty() {
        return Reading::Nothing;
    }
    let mut folders = Vec::new();
    for item in items {
        let Value::Table(item) = item else {
            return misread(&packages_at);
        };
        folders.push(match item.get("from") {
            None => Ok(folder.to_owned()),
            Some(Value::Text(path)) => placed(folder, path),
            Some(Value::List(_) | Value::Table(_) | Value::Other) => {
                return misread(&["tool", "poetry", "packages", "from"]);
            }
        });
    }
    sorted(folders)
}

/// Returns what the project at `folder` states of its roots, read from `file`, the table of its `pyproject.toml`; `paths` are the paths of every file that the tree holds, from its top (1.23 to 1.31).
pub(crate) fn stated(folder: &str, file: &Table, paths: &[String]) -> Reading {
    let backend_at = ["build-system", "build-backend"];
    let backend = match at(file, &backend_at) {
        None => SETUPTOOLS,
        Some(Value::Text(backend)) => backend.as_str(),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return misread(&backend_at),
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
