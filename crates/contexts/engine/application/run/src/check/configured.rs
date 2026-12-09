// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration of a check, looked for at the top alone: `ordy.toml`, or the table `[tool.ordy]` of the top's `pyproject.toml` (section 3 of `docs/spec/check.md`).

use ports::{Projects, Tree, TreeError, TreePath};

use super::answer::{Configured, Unjudged};

/// The configuration's own file.
const OWN: &str = "ordy.toml";

/// The project's file that may hold the configuration as a table.
const PROJECT: &str = "pyproject.toml";

/// The keys of the table of `pyproject.toml` that holds the configuration.
const TABLE: [&str; 2] = ["tool", "ordy"];

/// Returns the bytes of the file `name` at the top of `tree`; none where no
/// file stands there.
///
/// # Errors
///
/// The tree's refusal, where the file cannot be read.
fn at_top(tree: &impl Tree, name: &str) -> Result<Option<Vec<u8>>, TreeError> {
    let Ok(path) = TreePath::new(name.as_bytes()) else {
        return Ok(None);
    };
    match tree.bytes(&path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(TreeError::NoSuchFile { .. } | TreeError::NotAFile { .. }) => Ok(None),
        Err(refused) => Err(refused),
    }
}

/// Returns the keys of the table at `at` of the file `file`, whose bytes
/// are `bytes`, as `projects` reads them: none where it holds no table
/// there, and no key where the reader reads no TOML.
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`], where the file does not read.
fn keys(
    projects: &impl Projects,
    (file, bytes): (&str, &[u8]),
    at: &[&str],
) -> Result<Option<Vec<String>>, Unjudged> {
    projects
        .keys(bytes, at)
        .map_err(|why| Unjudged::InvalidConfiguration {
            file: file.to_owned(),
            why,
        })
}

/// Returns the configuration that the top of `tree` holds, read by
/// `projects`, where it holds one: `ordy.toml`, or the table `[tool.ordy]`
/// of `pyproject.toml`; none where it holds neither. This version knows no
/// key, so the configuration read is an empty one.
///
/// # Errors
///
/// `refused` of the tree's refusal, where a file cannot be read;
/// [`Unjudged::InvalidConfiguration`], where `ordy.toml`, or
/// `pyproject.toml`, does not read as TOML, `ordy.toml` first;
/// [`Unjudged::TwoConfigurations`], where both hold one, `folder` naming
/// the folder asked of; and [`Unjudged::UnknownKey`], with the first key
/// in the file's order, where the one read holds a key.
pub(crate) fn configured(
    tree: &impl Tree,
    projects: &impl Projects,
    folder: &str,
    refused: impl Fn(TreeError) -> Unjudged,
) -> Result<Option<Configured>, Unjudged> {
    let own = at_top(tree, OWN).map_err(&refused)?;
    let project = at_top(tree, PROJECT).map_err(&refused)?;
    let own = own
        .map(|bytes| keys(projects, (OWN, &bytes), &[]))
        .transpose()?;
    let table = project
        .map(|bytes| keys(projects, (PROJECT, &bytes), &TABLE))
        .transpose()?
        .flatten();
    let (file, table, keys) = match (own, table) {
        (Some(_), Some(_)) => {
            return Err(Unjudged::TwoConfigurations {
                folder: folder.to_owned(),
            });
        }
        (Some(keys), None) => (OWN, None, keys.unwrap_or_default()),
        (None, Some(keys)) => (PROJECT, Some(TABLE.join(".")), keys),
        (None, None) => return Ok(None),
    };
    if let Some(key) = keys.into_iter().next() {
        return Err(Unjudged::UnknownKey {
            file: file.to_owned(),
            key,
        });
    }
    Ok(Some(Configured {
        file: file.to_owned(),
        table,
    }))
}
