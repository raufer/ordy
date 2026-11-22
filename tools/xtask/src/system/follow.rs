// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the machine itself follows a path to where it leads, for
//! [`super::OsSystem`].

use std::io;
use std::path::{Component, Path, PathBuf};

/// Returns where `path` leads on this machine: the longest part of it that
/// exists, as the system resolves it, then the rest as written, less `.` and
/// `..`.
pub(super) fn followed(path: &Path) -> Result<PathBuf, String> {
    let parts: Vec<Component> = path.components().collect();
    for held in (0..=parts.len()).rev() {
        let (existing, rest) = parts.split_at(held);
        let prefix: PathBuf = existing.iter().collect();
        let start = if prefix.as_os_str().is_empty() {
            Path::new(".")
        } else {
            prefix.as_path()
        };
        match std::fs::canonicalize(start) {
            Ok(mut real) => {
                for part in rest {
                    match part {
                        Component::ParentDir => {
                            real.pop();
                        }
                        Component::Normal(name) => real.push(name),
                        Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
                    }
                }
                return Ok(real);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Err(format!("no part of `{}` exists", path.display()))
}
