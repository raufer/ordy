// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workspace declares, as the map lint reads it: each member, the
//! dependencies its manifest declares and in which section, and its examples
//! and benches, from `cargo metadata --no-deps`; the entries of `members` in
//! the root `Cargo.toml`; and every crate on disk under `crates/` and `tools/`.

use std::path::Path;

use serde_json::Value;
use toml::de::{DeTable, DeValue};

use crate::context::{self, Context, text_at};
use crate::finding::{ToolFailure, relative};
use crate::map::table::line_of;
use crate::system::System;

/// The folders under which every crate of the repository sits.
pub const CRATE_FOLDERS: [&str; 2] = ["crates", "tools"];

/// What the name of a crate of the product opens with, as a manifest states it.
pub const PUBLISHED: &str = "importa-";

/// Returns a crate's word, the name its folder, the map and the code give it:
/// the name its manifest states less [`PUBLISHED`], such as `formats` for
/// `importa-formats`.
#[must_use]
pub fn word(name: &str) -> &str {
    name.strip_prefix(PUBLISHED).unwrap_or(name)
}

/// Returns the name that the manifest of a crate of the product states, for
/// a folder named `leaf`: `importa-<leaf>`, save the program, the one crate
/// whose folder is the prefix's own word, `importa`, which is named by that
/// word alone, so that `cargo install importa` builds it.
#[must_use]
pub fn published(leaf: &str) -> String {
    if PUBLISHED.strip_suffix('-') == Some(leaf) {
        leaf.to_owned()
    } else {
        format!("{PUBLISHED}{leaf}")
    }
}

/// Names the section of a manifest that declares a dependency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// `[dependencies]`: the crate's own code uses it.
    Normal,
    /// `[dev-dependencies]`: its tests, benches and examples use it.
    Tests,
    /// `[build-dependencies]`: its build script uses it.
    Build,
}

impl Section {
    /// Returns the section's table, as a manifest spells it.
    #[must_use]
    pub const fn table(self) -> &'static str {
        match self {
            Self::Normal => "dependencies",
            Self::Tests => "dev-dependencies",
            Self::Build => "build-dependencies",
        }
    }
}

/// Holds one dependency that a member's manifest declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// The crate depended on, by the name its manifest states.
    pub name: String,
    /// The key that declares it, which differs from the name when renamed.
    pub key: String,
    /// The section that declares it.
    pub section: Section,
    /// Its folder from the root, for a dependency by path.
    pub folder: Option<String>,
    /// The target it is declared for, such as `cfg(unix)`, when its section
    /// sits under a `[target.<target>]` table.
    pub target: Option<String>,
}

/// Holds one member of the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The crate's name, as its manifest states it.
    pub name: String,
    /// Its word, the name the map and the code give it ([`word`]).
    pub word: String,
    /// Its folder, from the root.
    pub folder: String,
    /// Its manifest, from the root.
    pub manifest: String,
    /// The dependencies its manifest declares.
    pub dependencies: Vec<Dependency>,
    /// Its examples and benches, each as a reader names it, such as
    /// ``example `serve` ``.
    pub examples_and_benches: Vec<String>,
}

/// Reads the members of the workspace from cargo's own description of it.
///
/// # Errors
///
/// Returns cargo's failure when the description cannot be had or read.
pub fn read(context: &Context, system: &dyn System) -> Result<Vec<Member>, ToolFailure> {
    let text = context::described(system, &context.cargo, &context.root)?;
    members(&text, &context.root).map_err(|why| context::unread(&why))
}

/// Reads the members from what `cargo metadata --no-deps` printed.
///
/// # Errors
///
/// Returns what is missing when the text is not cargo's description of a
/// workspace.
pub fn members(text: &str, root: &Path) -> Result<Vec<Member>, String> {
    let metadata: Value =
        serde_json::from_str(text).map_err(|error| format!("no JSON: {error}"))?;
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .ok_or("no `packages`")?;
    packages
        .iter()
        .map(|package| member(package, root))
        .collect()
}

fn member(package: &Value, root: &Path) -> Result<Member, String> {
    let name = text_at(package, "name")?;
    let manifest = relative(&text_at(package, "manifest_path")?, root);
    let folder = manifest
        .trim_end_matches("Cargo.toml")
        .trim_end_matches('/')
        .to_owned();
    let dependencies = list_at(package, "dependencies")?
        .iter()
        .map(|dependency| declared(dependency, root))
        .collect::<Result<_, _>>()?;
    let mut examples_and_benches = Vec::new();
    for target in list_at(package, "targets")? {
        let kinds = list_at(target, "kind")?;
        for kind in ["example", "bench"] {
            if kinds.iter().any(|found| found.as_str() == Some(kind)) {
                examples_and_benches.push(format!("{kind} `{}`", text_at(target, "name")?));
            }
        }
    }
    Ok(Member {
        word: word(&name).to_owned(),
        name,
        folder,
        manifest,
        dependencies,
        examples_and_benches,
    })
}

fn declared(dependency: &Value, root: &Path) -> Result<Dependency, String> {
    let name = text_at(dependency, "name")?;
    let section = match dependency.get("kind").and_then(Value::as_str) {
        None | Some("normal") => Section::Normal,
        Some("dev") => Section::Tests,
        Some("build") => Section::Build,
        Some(other) => return Err(format!("a dependency of the unknown kind `{other}`")),
    };
    let key = dependency
        .get("rename")
        .and_then(Value::as_str)
        .map_or_else(|| name.clone(), str::to_owned);
    let folder = dependency
        .get("path")
        .and_then(Value::as_str)
        .map(|path| relative(path, root));
    let target = dependency
        .get("target")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(Dependency {
        name,
        key,
        section,
        folder,
        target,
    })
}

fn list_at<'v>(value: &'v Value, key: &str) -> Result<&'v Vec<Value>, String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("no `{key}`"))
}

/// Returns each entry of `members` in a root manifest, with its line.
///
/// # Errors
///
/// Returns the reason when the manifest is not TOML that can be read.
pub fn entries(manifest: &str) -> Result<Vec<(String, u32)>, String> {
    let document = DeTable::parse(manifest).map_err(|error| error.message().trim().to_owned())?;
    let Some(DeValue::Array(members)) = document
        .get_ref()
        .get("workspace")
        .and_then(|workspace| workspace.get_ref().as_table())
        .and_then(|workspace| workspace.get("members"))
        .map(toml::Spanned::get_ref)
    else {
        return Ok(Vec::new());
    };
    Ok(members
        .into_iter()
        .filter_map(|entry| {
            let text = entry.get_ref().as_str()?;
            Some((text.to_owned(), line_of(manifest, entry.span().start)))
        })
        .collect())
}

/// Returns the line of a manifest that declares `dependency`: its key in its
/// section, under the `[target.<target>]` table that cargo names for it when
/// it names one, and else at the top; 1 when the key is not found there.
/// Cargo prints a target in its own spelling, so where no table carries it
/// the table that differs from it in white space alone is the one meant.
#[must_use]
pub fn declared_at(manifest: &str, dependency: &Dependency) -> u32 {
    let Ok(document) = DeTable::parse(manifest) else {
        return 1;
    };
    let top = document.get_ref();
    let under = dependency.target.as_ref().and_then(|wanted| {
        let targets = top
            .get("target")
            .and_then(|targets| targets.get_ref().as_table())?;
        targets
            .get(wanted.as_str())
            .or_else(|| {
                targets
                    .iter()
                    .find(|(key, _)| squeezed(key.get_ref()) == squeezed(wanted))
                    .map(|(_, table)| table)
            })
            .and_then(|target| target.get_ref().as_table())
    });
    let table = match (&dependency.target, under) {
        (None, _) => Some(top),
        (Some(_), found) => found,
    };
    table
        .into_iter()
        .filter_map(|table| table.get(dependency.section.table()))
        .filter_map(|section| section.get_ref().as_table())
        .find_map(|section| {
            section
                .keys()
                .find(|key| key.get_ref() == dependency.key.as_str())
        })
        .map_or(1, |key| line_of(manifest, key.span().start))
}

/// A target's spelling with its white space taken out.
fn squeezed(target: &str) -> String {
    target
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .collect()
}

/// Returns the folder, from the root, of every crate on disk under
/// [`CRATE_FOLDERS`]. A crate's own folder is not searched further, nor a
/// folder named `target` or one whose name opens with a dot.
#[must_use]
pub fn on_disk(system: &dyn System, root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending: Vec<_> = CRATE_FOLDERS
        .iter()
        .map(|folder| root.join(folder))
        .collect();
    while let Some(folder) = pending.pop() {
        let entries = system.list(&folder);
        if entries
            .iter()
            .any(|entry| entry.file_name().is_some_and(|name| name == "Cargo.toml"))
        {
            found.push(relative(&folder.to_string_lossy(), root));
            continue;
        }
        pending.extend(entries.into_iter().filter(|entry| {
            entry
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name != "target" && !name.starts_with('.'))
        }));
    }
    found.sort();
    found
}

#[cfg(test)]
mod tests;
