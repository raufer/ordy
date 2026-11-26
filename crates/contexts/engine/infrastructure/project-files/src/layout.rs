// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each build backend's keys state of a project's roots (1.23 to 1.31 of `docs/spec/graph.md`).
//!
//! Every key that a backend reads, and every folder that it names, is
//! judged before any folder is stated: an invalid file is never
//! read as one that states a folder, or as one of a form not read.

use std::collections::BTreeMap;
use std::path::Path;

use graph::TOP;
use ports::{Empty, Reading};

use crate::value::Value;

/// The backend of a file that names none, as pip and uv build it (1.23).
const SETUPTOOLS: &str = "setuptools.build_meta";

/// A table of a project's file.
type Table = BTreeMap<String, Value>;

/// Why a project's file is invalid (1.30).
type Why = String;

/// Returns why a file is invalid where `keys` holds a value of another kind than is read.
fn misread(keys: &[&str]) -> Why {
    format!(
        "`{}` holds a value of another kind than is read",
        keys.join(".")
    )
}

/// Returns the value at `keys` of `table`, one key a level down: none where a key is absent.
///
/// # Errors
///
/// Where a value on the way to the last key is no table (1.30).
fn at<'v>(table: &'v Table, keys: &[&str]) -> Result<Option<&'v Value>, Why> {
    let Some((last, above)) = keys.split_last() else {
        return Ok(None);
    };
    let mut table = table;
    for (depth, key) in above.iter().enumerate() {
        match table.get(*key) {
            Some(Value::Table(inner)) => table = inner,
            None => return Ok(None),
            Some(Value::Text(_) | Value::List(_) | Value::Other) => {
                return Err(misread(keys.get(..=depth).unwrap_or(keys)));
            }
        }
    }
    Ok(table.get(*last))
}

/// Returns the folder that `path` names from the project's `folder`, a path from the tree's top (1.24).
///
/// # Errors
///
/// Where `path` begins with `/` or climbs above the top (1.30).
fn placed(folder: &str, path: &str) -> Result<String, Why> {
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

/// Returns the path of `name` in `folder`, as `graph` joins a root's path to a module's, in a function of its own that it does not publish: this crate keeps its own, so that the domain publishes no helper of paths for one adapter.
fn joined(folder: &str, name: &str) -> String {
    if folder == TOP {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// Returns whether `path` stands under `folder`.
fn under(folder: &str, path: &str) -> bool {
    folder == TOP
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Returns the texts of `value`, the list at `keys`.
///
/// # Errors
///
/// Where it is no list of texts (1.30).
fn texts<'v>(value: &'v Value, keys: &[&str]) -> Result<Vec<&'v str>, Why> {
    let Value::List(items) = value else {
        return Err(misread(keys));
    };
    items
        .iter()
        .map(|item| match item {
            Value::Text(text) => Ok(text.as_str()),
            Value::List(_) | Value::Table(_) | Value::Other => Err(misread(keys)),
        })
        .collect()
}

/// Returns the texts of the list at `keys`, where it is given.
///
/// # Errors
///
/// Where a value on the way is no table, or the value is no list of texts (1.30).
fn listed<'v>(table: &'v Table, keys: &[&str]) -> Result<Option<Vec<&'v str>>, Why> {
    at(table, keys)?.map(|value| texts(value, keys)).transpose()
}

/// Returns the folders that `paths` name from the project's `folder` (1.24).
///
/// # Errors
///
/// Where one names a folder from the system's root or above the tree's top (1.30).
fn all_placed(folder: &str, paths: &[&str]) -> Result<Vec<String>, Why> {
    paths.iter().map(|path| placed(folder, path)).collect()
}

/// Returns the reading of `folders`: each once at its first place, with what becomes of one under which no file stands.
fn stating(folders: Vec<String>, empty: Empty) -> Reading {
    let mut kept: Vec<String> = Vec::new();
    for folder in folders {
        if !kept.contains(&folder) {
            kept.push(folder);
        }
    }
    Reading::Roots(kept, empty)
}

/// Returns `folders` in the order of their paths as the system would write them from one folder above the tree: the top first, and a folder before what it holds (1.26, 1.28).
fn by_path(mut folders: Vec<String>) -> Vec<String> {
    folders.sort_by(|one, other| {
        let key = |path: &str| {
            if path == TOP {
                String::new()
            } else {
                format!("/{path}")
            }
        };
        key(one).cmp(&key(other))
    });
    folders
}

/// Returns what the one folder at `keys` states, read from the project's `folder` (1.28).
fn one(folder: &str, file: &Table, keys: &[&str]) -> Result<Reading, Why> {
    match at(file, keys)? {
        None => Ok(Reading::Nothing),
        Some(Value::Text(path)) => Ok(stating(vec![placed(folder, path)?], Empty::PassesOver)),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => Err(misread(keys)),
    }
}

/// Names what a project of setuptools gives under `tool.setuptools.packages`.
enum Packages {
    /// Nothing.
    None,
    /// A list of names: whether it is empty.
    Listed { empty: bool },
    /// A table that gives `find`, with the folders of its `where`, read from the project's folder, where it gives one.
    Found(Option<Vec<String>>),
    /// A table that gives no `find`.
    Bare,
}

/// Returns what `tool.setuptools.packages` of `file` gives, its folders read from the project's `folder`.
///
/// # Errors
///
/// Where it, its `find` or its `where` is of another kind than is read, or a folder of `where` is written from the system's root or is above the tree's top (1.30).
fn packages(folder: &str, file: &Table) -> Result<Packages, Why> {
    let packages_at = ["tool", "setuptools", "packages"];
    match at(file, &packages_at)? {
        None => Ok(Packages::None),
        Some(Value::Table(packages)) => match packages.get("find") {
            None => Ok(Packages::Bare),
            Some(Value::Table(find)) => {
                let where_at = ["tool", "setuptools", "packages", "find", "where"];
                let wheres = find
                    .get("where")
                    .map(|wheres| texts(wheres, &where_at))
                    .transpose()?
                    .map(|wheres| all_placed(folder, &wheres))
                    .transpose()?;
                Ok(Packages::Found(wheres))
            }
            Some(Value::Text(_) | Value::List(_) | Value::Other) => {
                Err(misread(&["tool", "setuptools", "packages", "find"]))
            }
        },
        Some(names) => Ok(Packages::Listed {
            empty: texts(names, &packages_at)?.is_empty(),
        }),
    }
}

/// Returns the folders that `tool.setuptools.package-dir` of `file` gives, each by its name and read from the project's `folder`, where it is given.
///
/// # Errors
///
/// Where it is no table of texts, or a folder is written from the system's root or is above the tree's top (1.30).
fn package_dirs<'v>(folder: &str, file: &'v Table) -> Result<Option<Vec<(&'v str, String)>>, Why> {
    let dirs_at = ["tool", "setuptools", "package-dir"];
    let Some(dirs) = at(file, &dirs_at)? else {
        return Ok(None);
    };
    let Value::Table(dirs) = dirs else {
        return Err(misread(&dirs_at));
    };
    dirs.iter()
        .map(|(name, dir)| match dir {
            Value::Text(dir) => Ok((name.as_str(), placed(folder, dir)?)),
            Value::List(_) | Value::Table(_) | Value::Other => Err(misread(&dirs_at)),
        })
        .collect::<Result<_, _>>()
        .map(Some)
}

/// Returns what a project of setuptools states (1.25, 1.30, 1.31): every key is judged before any is stated.
fn setuptools(folder: &str, file: &Table, paths: &[String]) -> Result<Reading, Why> {
    let dirs = package_dirs(folder, file)?.unwrap_or_default();
    let packages = packages(folder, file)?;
    let modules = listed(file, &["tool", "setuptools", "py-modules"])?;
    let root = dirs
        .iter()
        .find(|(name, _)| name.is_empty())
        .map(|(_, dir)| dir.clone());
    let beside = |name: &str| paths.contains(&joined(folder, name));
    let not_read = beside("setup.py")
        || beside("setup.cfg")
        || dirs.iter().any(|(name, _)| !name.is_empty())
        || modules.as_ref().is_some_and(Vec::is_empty)
        || match &packages {
            Packages::Listed { empty } => *empty,
            Packages::Found(Some(wheres)) => wheres.is_empty(),
            Packages::Found(None) => root.is_some(),
            Packages::Bare => true,
            Packages::None => false,
        };
    if not_read {
        return Ok(Reading::NotRead);
    }
    let in_folder =
        matches!(packages, Packages::Found(None) | Packages::Listed { .. }) || modules.is_some();
    Ok(match (packages, root) {
        (Packages::Found(Some(wheres)), _) => stating(wheres, Empty::Dropped),
        (_, Some(root)) => stating(vec![root], Empty::PassesOver),
        _ if in_folder => stating(vec![folder.to_owned()], Empty::PassesOver),
        _ => Reading::Nothing,
    })
}

/// The keys of hatchling's tables that place files in a way that this version does not read, where `dev-mode-dirs` names no folder (1.31).
const HATCH_NOT_READ: [&[&str]; 5] = [
    &["tool", "hatch", "build", "sources"],
    &["tool", "hatch", "build", "only-include"],
    &["tool", "hatch", "build", "dev-mode-exact"],
    &["tool", "hatch", "build", "targets", "wheel", "sources"],
    &["tool", "hatch", "build", "targets", "wheel", "only-include"],
];

/// The key of the wheel's own `dev-mode-dirs`, which a build in place reads before the build's, and this version does not (1.31).
const WHEEL_DIRS: &[&str] = &[
    "tool",
    "hatch",
    "build",
    "targets",
    "wheel",
    "dev-mode-dirs",
];

/// Returns the texts of hatchling's list at `keys`, where it is given.
///
/// # Errors
///
/// As [`listed`], and where a text is empty, which hatchling refuses (1.30).
fn hatch_texts<'v>(file: &'v Table, keys: &[&str]) -> Result<Option<Vec<&'v str>>, Why> {
    let listed = listed(file, keys)?;
    if listed.iter().flatten().any(|item| item.is_empty()) {
        return Err(format!(
            "`{}` holds an empty text, which hatchling refuses",
            keys.join(".")
        ));
    }
    Ok(listed)
}

/// Returns `path`, a path from a project's folder, with its parts `.` and empty dropped and each part `..` taken with the part before it, as hatchling normalises it: `.` where nothing is left, and a leading `..` kept.
fn normalised(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|last| *last != "..") => {
                parts.pop();
            }
            name => parts.push(name),
        }
    }
    if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    }
}

/// Returns the folder that a build of hatchling in place puts on the path for each of `packages` that is a file ending in `.py` or under which such a file stands, of `paths`: the folder above the package as its path is normalised, which is the project's `folder` for a package of one part or for the project's folder itself. The packages are taken by the number of their parts and then by their paths, as normalised (1.26).
///
/// # Errors
///
/// Where a package is written from the system's root or is above the tree's top (1.30).
fn above_packages(folder: &str, packages: &[&str], paths: &[String]) -> Result<Vec<String>, Why> {
    let holds_python = |package: &str| {
        paths.iter().any(|path| {
            let python = Path::new(path)
                .extension()
                .is_some_and(|ending| ending == "py");
            python && (path == package || under(package, path))
        })
    };
    let mut written = packages
        .iter()
        .map(|package| {
            let normal = normalised(package);
            let above = normal.rsplit_once('/').map_or("", |(above, _)| above);
            Ok((
                normal.matches('/').count(),
                normal.clone(),
                placed(folder, package)?,
                placed(folder, above)?,
            ))
        })
        .collect::<Result<Vec<_>, Why>>()?;
    written.sort_by(|one, other| (one.0, &one.1).cmp(&(other.0, &other.1)));
    Ok(written
        .into_iter()
        .filter(|(_, _, package, _)| holds_python(package))
        .map(|(_, _, _, above)| above)
        .collect())
}

/// Returns what a project of hatchling states (1.26, 1.30, 1.31): its `dev-mode-dirs` alone, where they name a folder; and else every key that it reads judged before any is stated.
fn hatchling(folder: &str, file: &Table, paths: &[String]) -> Result<Reading, Why> {
    let dirs = hatch_texts(file, &["tool", "hatch", "build", "dev-mode-dirs"])?
        .map(|dirs| all_placed(folder, &dirs))
        .transpose()?;
    if at(file, WHEEL_DIRS)?.is_some() {
        return Ok(Reading::NotRead);
    }
    if let Some(dirs) = dirs.filter(|dirs| !dirs.is_empty()) {
        return Ok(stating(by_path(dirs), Empty::Dropped));
    }
    let wheel = hatch_texts(
        file,
        &["tool", "hatch", "build", "targets", "wheel", "packages"],
    )?;
    let build = hatch_texts(file, &["tool", "hatch", "build", "packages"])?;
    let packages = wheel.or(build);
    let folders = packages
        .as_deref()
        .map(|packages| above_packages(folder, packages, paths))
        .transpose()?;
    let mut not_read = false;
    for keys in HATCH_NOT_READ {
        not_read |= at(file, keys)?.is_some();
    }
    if not_read {
        return Ok(Reading::NotRead);
    }
    Ok(match (packages, folders) {
        (None, _) => Reading::Nothing,
        (Some(packages), _) if packages.is_empty() => {
            stating(vec![folder.to_owned()], Empty::Dropped)
        }
        (Some(_), Some(folders)) if !folders.is_empty() => stating(folders, Empty::Dropped),
        (Some(_), _) => Reading::NotRead,
    })
}

/// Returns what a project of flit-core states (1.27, 1.31): the folder, `src` or the project's own, under which the module that it names stands, as a folder or as a file ending in `.py`.
fn flit(folder: &str, file: &Table, paths: &[String]) -> Result<Reading, Why> {
    let name_at = ["tool", "flit", "module", "name"];
    let name = match at(file, &name_at)? {
        None => return Ok(Reading::Nothing),
        Some(Value::Text(name)) => name,
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return Err(misread(&name_at)),
    };
    if name.split('.').any(str::is_empty) {
        return Err(misread(&name_at));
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
    Ok(match (holds(&src), holds(folder)) {
        (true, false) => stating(vec![src], Empty::PassesOver),
        (false, true) => stating(vec![folder.to_owned()], Empty::PassesOver),
        (true, true) | (false, false) => Reading::NotRead,
    })
}

/// Returns what a project of poetry-core states (1.28): the folder that each table of its `packages` names under `from`, the project's own where it names none, in the order of their paths; nothing where `packages` is empty.
fn poetry(folder: &str, file: &Table) -> Result<Reading, Why> {
    let packages_at = ["tool", "poetry", "packages"];
    let Some(packages) = at(file, &packages_at)? else {
        return Ok(Reading::Nothing);
    };
    let Value::List(items) = packages else {
        return Err(misread(&packages_at));
    };
    if items.is_empty() {
        return Ok(Reading::Nothing);
    }
    let mut folders = Vec::new();
    for item in items {
        let Value::Table(item) = item else {
            return Err(misread(&packages_at));
        };
        folders.push(match item.get("from") {
            None => folder.to_owned(),
            Some(Value::Text(path)) => placed(folder, path)?,
            Some(Value::List(_) | Value::Table(_) | Value::Other) => {
                return Err(misread(&["tool", "poetry", "packages", "from"]));
            }
        });
    }
    Ok(stating(by_path(folders), Empty::PassesOver))
}

/// Returns what the backend that `file` names states (1.23 to 1.31).
///
/// # Errors
///
/// Where the file is invalid (1.30).
fn read(folder: &str, file: &Table, paths: &[String]) -> Result<Reading, Why> {
    let backend_at = ["build-system", "build-backend"];
    let backend = match at(file, &backend_at)? {
        None => SETUPTOOLS,
        Some(Value::Text(backend)) => backend.as_str(),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return Err(misread(&backend_at)),
    };
    match backend {
        "setuptools.build_meta" | "setuptools.build_meta:__legacy__" => {
            setuptools(folder, file, paths)
        }
        "hatchling.build" => hatchling(folder, file, paths),
        "flit_core.buildapi" => flit(folder, file, paths),
        "uv_build" => one(
            folder,
            file,
            &["tool", "uv", "build-backend", "module-root"],
        ),
        "poetry.core.masonry.api" => poetry(folder, file),
        "pdm.backend" => one(folder, file, &["tool", "pdm", "build", "package-dir"]),
        _ => Ok(Reading::NotRead),
    }
}

/// Returns what the project at `folder` states of its roots, read from `file`, the table of its `pyproject.toml`; `paths` are the paths of every file that the tree holds, from its top (1.23 to 1.31).
///
/// The backend is the file's `build-system.build-backend`, setuptools'
/// where it names none; the keys of that backend's own table are read and
/// no others. Every key that a backend reads is judged before any is
/// stated: one that is invalid makes the file invalid, with why,
/// whatever else it states, and one of a form that is not read makes it
/// not read.
pub(crate) fn stated(folder: &str, file: &Table, paths: &[String]) -> Reading {
    read(folder, file, paths).unwrap_or_else(Reading::Invalid)
}
