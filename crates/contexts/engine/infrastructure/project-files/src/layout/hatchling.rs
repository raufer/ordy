// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of hatchling states of its roots (1.26, 1.30 and 1.31 of `docs/spec/graph.md`).

use std::path::Path;

use ports::Reading;

use super::folders::{all_placed, by_path, placed, stating, under};
use super::keys::{Table, Why, at, listed};

/// The keys of hatchling's tables that place files in a way that this version does not read, where `dev-mode-dirs` names no folder (1.31).
const NOT_READ: [&[&str]; 5] = [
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
/// As [`listed`], and where a text is empty (1.30).
fn hatch_texts<'v>(file: &'v Table, keys: &[&str]) -> Result<Option<Vec<&'v str>>, Why> {
    let listed = listed(file, keys)?;
    if listed.iter().flatten().any(|item| item.is_empty()) {
        return Err(format!("`{}` holds an empty text", keys.join(".")));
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
///
/// # Errors
///
/// Where the file is invalid (1.30).
pub(super) fn reading(folder: &str, file: &Table, paths: &[String]) -> Result<Reading, Why> {
    let dirs = hatch_texts(file, &["tool", "hatch", "build", "dev-mode-dirs"])?
        .map(|dirs| all_placed(folder, &dirs))
        .transpose()?;
    if at(file, WHEEL_DIRS)?.is_some() {
        return Ok(Reading::NotRead);
    }
    if let Some(dirs) = dirs.filter(|dirs| !dirs.is_empty()) {
        return Ok(stating(by_path(dirs)));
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
    for keys in NOT_READ {
        not_read |= at(file, keys)?.is_some();
    }
    if not_read {
        return Ok(Reading::NotRead);
    }
    Ok(match (packages, folders) {
        (None, _) => Reading::Nothing,
        (Some(packages), _) if packages.is_empty() => stating(vec![folder.to_owned()]),
        (Some(_), Some(folders)) if !folders.is_empty() => stating(folders),
        (Some(_), _) => Reading::NotRead,
    })
}
