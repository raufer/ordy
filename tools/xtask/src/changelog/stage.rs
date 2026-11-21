// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `changelog`: reads the table of surfaces, the tree under the
//! folders that it names, every file of `changes/` and the entries of the
//! releases with `CHANGELOG.md`, and gives the findings of the three lints
//! and of the table.
//!
//! It runs for any change, since a surface's file may lie anywhere in the
//! tree: the table says where, and a stage decides before it reads a file.
//! The changed set is the one that `verify` read, through
//! [`Context::against`], so that the change is held the same under `--all`;
//! what the base held is read from git only as far as the change asks
//! ([`base`]).
//!
//! Where no base is known, as outside a git repository, every file of
//! `changes/` is still held to its form and the table to the tree. No change
//! is held to what it owes, no file is asked of git's index, and the stage's
//! note says so.

use crate::changed::{Change, Changed};
use crate::changelog::base::{self, Asked};
use crate::changelog::form::{self, FOLDER, Left, Read, Said};
use crate::changelog::release::entry::Entry;
use crate::changelog::surfaces::{self, Surface, Table};
use crate::changelog::{census, owed, release};
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::stage::{Kind, Stage};
use crate::system::System;

/// The stage that holds the changelog's data.
#[derive(Clone, Copy, Debug)]
pub struct Changelog;

impl Stage for Changelog {
    fn name(&self) -> &'static str {
        "changelog"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let path = format!("{}/{}", context.home, surfaces::FILE);
        let Ok(text) = system.read(&context.root.join(&path)) else {
            return Outcome::found(vec![surfaces::unread(&path)]);
        };
        let table = match surfaces::read(&path, &text) {
            Ok(table) => table,
            Err(faults) => return Outcome::found(faults),
        };
        let (entries, faults) = release::held::gathered(&context.root, system);
        let mut outcome = Outcome::found(if faults.is_empty() {
            let page = system.read(&context.root.join(release::PAGE)).ok();
            release::held::held(&entries, page.as_deref())
        } else {
            faults
        });
        let files = read_files(context, system, &mut outcome.findings);
        match context.against() {
            Change::Unknown(_) => {
                for (path, read) in &files {
                    outcome
                        .findings
                        .extend(form::held(path, read, &table, Left::Unknown));
                }
                let rows: Vec<&Surface> = table.rows.iter().collect();
                let tree = census::files(system, &context.root, &rows);
                outcome.findings.extend(census::unnamed(&table, &[], &tree));
                outcome
                    .findings
                    .extend(census::naming_nothing(&table, &tree));
            }
            Change::Known { base, from, paths } => {
                match against(
                    context,
                    system,
                    (&table, entries.as_slice()),
                    &files,
                    (base, from, paths.as_slice()),
                ) {
                    Ok(findings) => outcome.findings.extend(findings),
                    Err(failed) => outcome.failures.push(failed),
                }
            }
        }
        outcome
    }

    fn detail(&self, context: &Context) -> Option<String> {
        match context.against() {
            Change::Unknown(_) => Some(
                "No base is known, so each file of `changes/` was held to its form and the table to the tree, and no change was held to what it owes."
                    .to_owned(),
            ),
            Change::Known { .. } => None,
        }
    }
}

/// Reads every file of `changes/`, and gives `findings` each fault of a
/// file's form and each thing there that cannot be read.
pub(crate) fn read_files(
    context: &Context,
    system: &dyn System,
    findings: &mut Vec<Finding>,
) -> Vec<(String, Read)> {
    let mut files = Vec::new();
    for entry in system.list(&context.root.join(FOLDER)) {
        let Some(name) = entry.file_name().map(|name| name.to_string_lossy()) else {
            continue;
        };
        let path = format!("{FOLDER}/{name}");
        if form::file_name(&path).is_none() {
            continue;
        }
        match system.read(&entry) {
            Ok(text) => {
                let read = form::read(&path, &text);
                findings.extend(read.faults.iter().cloned());
                files.push((path, read));
            }
            Err(_) => findings.push(form::unread(&path)),
        }
    }
    files
}

/// Returns the findings that need the base of the change: the names that a
/// file of `changes/` may hold, the table against the tree and against the
/// base's table, the links among the surfaces' files, and what the change
/// owes. `data` is the table and the entries of the releases; `change` is
/// the base as named, the commit that the change is measured from, and the
/// changed set.
fn against(
    context: &Context,
    system: &dyn System,
    data: (&Table, &[Entry]),
    files: &[(String, Read)],
    change: (&str, &str, &[Changed]),
) -> Result<Vec<Finding>, ToolFailure> {
    let (table, entries) = data;
    let (base, from, paths) = change;
    let touched = |path: &String| paths.iter().any(|changed| changed.path == *path);
    let mut asked = Asked {
        table: touched(&table.path).then(|| table.path.clone()),
        ..Asked::default()
    };
    for changed in paths {
        if form::file_name(&changed.path).is_some() {
            asked.files.push(changed.path.clone());
        } else if table.states(&changed.path) {
            asked.stated.push(changed.path.clone());
        }
    }
    asked.files.dedup();
    asked.stated.dedup();
    let was = base::read(system, &context.root, from, &asked)?;
    let said: Vec<(String, Said)> = files
        .iter()
        .map(|(path, read)| (path.clone(), read.said.clone()))
        .collect();
    let gone: Vec<String> = was
        .rows
        .iter()
        .flatten()
        .filter(|before| !table.rows.iter().any(|row| row.name == before.name))
        .map(|before| before.name.clone())
        .collect();
    let gathered: Vec<(String, Said)> = entries
        .iter()
        .filter(|entry| touched(&format!("{}/{}.toml", release::FOLDER, entry.version)))
        .flat_map(|entry| &entry.changes)
        .map(|change| {
            (
                format!("{FOLDER}/{}.toml", change.name),
                Said {
                    kind: Some(change.kind.clone()),
                    breaks: Some(change.breaks),
                    surfaces: change.surfaces.clone(),
                    text: Some(change.text.clone()),
                },
            )
        })
        .collect();
    let brought = owed::released(owed::files(paths, &said, &was, &gone), &was, &gathered);
    let mut findings = Vec::new();
    for (path, read) in files {
        let left = if brought
            .brought
            .iter()
            .any(|(file, _)| *file == path.as_str())
        {
            Left::Known(&gone)
        } else {
            Left::Unknown
        };
        findings.extend(form::held(path, read, table, left));
    }
    let before: &[Surface] = was.rows.as_deref().unwrap_or_default();
    let rows: Vec<&Surface> = table.rows.iter().chain(before).collect();
    let tree = census::files(system, &context.root, &rows);
    findings.extend(census::unnamed(table, before, &tree));
    findings.extend(census::naming_nothing(table, &tree));
    findings.extend(census::links(system, &context.root, table, &tree)?);
    findings.extend(owed::findings(base, paths, table, &was, &brought));
    Ok(findings)
}
