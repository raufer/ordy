// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of poetry-core states of its roots (1.28 and 1.30 of `docs/spec/graph.md`).

use ports::Reading;

use super::folders::{by_path, placed, stating};
use super::keys::{Table, Why, at, misread};
use crate::value::Value;

/// Returns what a project of poetry-core states (1.28): the folder that each table of its `packages` names under `from`, the project's own where it names none, in the order of their paths; nothing where `packages` is empty.
///
/// # Errors
///
/// Where the file is invalid (1.30).
pub(super) fn reading(folder: &str, file: &Table) -> Result<Reading, Why> {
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
    Ok(stating(by_path(folders)))
}
