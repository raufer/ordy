// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of flit-core states of its roots (1.27, 1.30 and 1.31 of `docs/spec/graph.md`).

use ports::Reading;

use super::folders::{joined, stating};
use super::keys::{Table, Why, at, misread, quoted};
use crate::value::Value;

/// Returns what a project of flit-core states (1.27, 1.31): the folder, `src` or the project's own, under which the module that it names stands among `paths`, the tree's files, as a folder or as a file ending in `.py`. Where the module stands says which folder the file states, so the tree is asked here; whether that folder holds a file of the codebase is not.
///
/// # Errors
///
/// Where the file is invalid (1.30).
pub(super) fn reading(folder: &str, file: &Table, paths: &[String]) -> Result<Reading, Why> {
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
        (true, false) => stating(vec![src]),
        (false, true) => stating(vec![folder.to_owned()]),
        (true, true) => Reading::NotRead(format!(
            "the module `{}` stands under `src` and in the project's folder",
            quoted(name)
        )),
        (false, false) => Reading::NotRead(format!(
            "the module `{}` stands neither under `src` nor in the project's folder",
            quoted(name)
        )),
    })
}
