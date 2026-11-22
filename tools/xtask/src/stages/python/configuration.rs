// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files beside the member's `pyproject.toml` that would configure one
//! of its tools, each a finding where it stands.

use crate::context::Context;
use crate::finding::Finding;
use crate::stages::python::{MEMBER, PROJECT};
use crate::system::System;

/// The files beside `pyproject.toml` that would configure one of the
/// member's tools: the tool, the file, and the heading that marks the tool's
/// own section, or none when the whole file is the tool's.
pub const OTHERS: [(&str, &str, Option<&str>); 11] = [
    ("ruff", "ruff.toml", None),
    ("ruff", ".ruff.toml", None),
    ("pyright", "pyrightconfig.json", None),
    ("import-linter", ".importlinter", None),
    ("import-linter", "setup.cfg", Some("[importlinter]")),
    ("pytest", "pytest.ini", None),
    ("pytest", ".pytest.ini", None),
    ("pytest", "pytest.toml", None),
    ("pytest", ".pytest.toml", None),
    ("pytest", "tox.ini", Some("[pytest]")),
    ("pytest", "setup.cfg", Some("[tool:pytest]")),
];

/// Returns a finding for each file of [`OTHERS`] in the member's folder that
/// configures `tool`.
#[must_use]
pub fn others(context: &Context, system: &dyn System, tool: &str) -> Vec<Finding> {
    OTHERS
        .iter()
        .filter(|(owner, _, _)| *owner == tool)
        .filter_map(|(_, name, section)| {
            let text = system.read(&context.root.join(MEMBER).join(name)).ok()?;
            let line = match section {
                None => 1,
                Some(heading) => {
                    let at = text.lines().position(|line| line.trim() == *heading)?;
                    u32::try_from(at + 1).unwrap_or(u32::MAX)
                }
            };
            Some(Finding::new(
                tool,
                &format!("{MEMBER}/{name}"),
                line,
                &format!(
                    "`{name}` configures `{tool}` beside `{PROJECT}`, which is the one configuration that `verify` gives it, so a run by hand here judges by other rules"
                ),
                &format!("Remove it, and set the options of `{tool}` in `{MEMBER}/{PROJECT}`"),
            ))
        })
        .collect()
}
