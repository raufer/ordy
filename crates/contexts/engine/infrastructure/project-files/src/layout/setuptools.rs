// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of setuptools states of its roots (1.25, 1.30 and 1.31 of `docs/spec/graph.md`).

use ports::Reading;

use super::folders::{all_placed, joined, placed, stating};
use super::keys::{Table, Why, at, listed, misread, texts};
use crate::value::Value;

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
///
/// # Errors
///
/// Where the file is invalid (1.30).
pub(super) fn reading(folder: &str, file: &Table, paths: &[String]) -> Result<Reading, Why> {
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
        (Packages::Found(Some(wheres)), _) => stating(wheres),
        (_, Some(root)) => stating(vec![root]),
        _ if in_folder => stating(vec![folder.to_owned()]),
        _ => Reading::Nothing,
    })
}
