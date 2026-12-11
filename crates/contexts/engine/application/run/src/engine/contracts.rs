// SPDX-License-Identifier: MIT OR Apache-2.0
//! The file of import-linter's contracts at the top of a tree, and its options, as `check --compat` reads them (2.1 of `docs/spec/compat.md`).

use std::path::Path;

use compat::{FILES, Given, Options};
use ports::{Projects, Tree, TreeError, TreePath};

use crate::compatible::Unchecked;
use crate::question::unanswered;

/// The key under `[tool]` of a `pyproject.toml` that holds import-linter's options.
const TOOL: &str = "importlinter";

/// Returns the file of import-linter's contracts at the top of `tree`, and its options: `named`, where `--config` named one, or else the first of `setup.cfg`, `.importlinter` and `pyproject.toml` that holds them, as import-linter looks (2.1 of `docs/spec/compat.md`).
///
/// # Errors
///
/// [`Unchecked::NoFile`], where none holds them; [`Unchecked::Unread`],
/// where the first that holds them does not read; and the refusal of the
/// folder, where a file cannot be read.
pub(super) fn contracts(
    tree: &impl Tree,
    projects: &impl Projects,
    folder: &str,
    named: Option<&str>,
) -> Result<(String, Options), Unchecked> {
    let named = named.map(from_top);
    let looked: Vec<&str> = named
        .as_deref()
        .map_or_else(|| FILES.to_vec(), |named| vec![named]);
    for name in &looked {
        let Ok(path) = TreePath::new(name.as_bytes()) else {
            continue;
        };
        let bytes = match tree.bytes(&path) {
            Ok(bytes) => bytes,
            Err(TreeError::NoSuchFile { .. } | TreeError::NotAFile { .. }) => continue,
            Err(refused) => return Err(unanswered(folder, refused).into()),
        };
        let unread = |why: String| Unchecked::Unread {
            file: (*name).to_owned(),
            why,
        };
        let given = if Path::new(name)
            .extension()
            .is_some_and(|extension| extension == "toml")
        {
            Given::Toml(projects.tool(&bytes, TOOL).map_err(unread)?)
        } else {
            let text =
                String::from_utf8(bytes).map_err(|_| unread("the file is not UTF-8".to_owned()))?;
            Given::Ini(text)
        };
        if let Some(options) = compat::options(&given).map_err(unread)? {
            return Ok(((*name).to_owned(), options));
        }
    }
    Err(Unchecked::NoFile {
        folder: folder.to_owned(),
        file: looked.join(" "),
    })
}

/// Returns the path from the top that `named` gives, as a file is opened
/// by it from the top: its parts `.` and its empty parts dropped. A path
/// from the root of the file system is kept as it is, and names no file
/// of the tree.
fn from_top(named: &str) -> String {
    if named.starts_with('/') {
        return named.to_owned();
    }
    named
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}
