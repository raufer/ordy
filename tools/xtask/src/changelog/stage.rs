// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `changelog`: reads the table of surfaces, the tree under the
//! folders that it names, every file of `changes/` and the entries of the
//! releases with `CHANGELOG.md` and the program's version, and gives the
//! findings of the four lints and of the table. An entry that the change
//! adds is held as the waiting files are, change by change.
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
use crate::map::table::line_of;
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
            released(context, system, &entries)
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

/// Returns the findings of what the entries of the releases give: the page,
/// which is no link and is the text that they give; no change that breaks
/// in a patch's entry; and, with an entry, the program's version.
fn released(context: &Context, system: &dyn System, entries: &[Entry]) -> Vec<Finding> {
    let page = context.root.join(release::PAGE);
    let mut found = if system.is_link(&page) {
        vec![release::held::linked(release::PAGE)]
    } else {
        release::held::held(entries, system.read(&page).ok().as_deref())
    };
    found.extend(release::held::patches(entries));
    if !entries.is_empty() {
        match release::program::stated(context, system) {
            Ok(stated) => found.extend(release::held::program(
                entries,
                stated.version,
                (stated.path.as_str(), line_of(&stated.text, stated.at.0)),
            )),
            Err(unread) => found.push(Finding::new(
                release::held::LINT,
                &unread.path,
                unread.line,
                &format!(
                    "The releases' entries give the program's version, and it does not read: {}",
                    unread.message
                ),
                &unread.fix,
            )),
        }
    }
    found
}

/// Reads every file of `changes/`, and gives `findings` each fault of a
/// file's form and each thing there that cannot be read. A symbolic link
/// is a finding, and is never read through.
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
        if system.is_link(&entry) {
            findings.push(form::linked(&path));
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

/// Parts the entries of `data` into those at the paths of `added`, which
/// the change adds, and those of the releases before it, and returns three
/// things: the path of each file of `changes/` whose name a change of an
/// added entry carries, which is what the release of the change gathered;
/// the surfaces that left the table, `gone`, with those that the releases
/// before held; and the findings of the added entries' own changes, each
/// held as a waiting file is.
fn added_entries(
    context: &Context,
    system: &dyn System,
    data: (&Table, &[Entry]),
    added: &[&str],
    gone: &[String],
) -> (Vec<String>, Vec<String>, Vec<Finding>) {
    let (table, entries) = data;
    let path = |entry: &Entry| format!("{}/{}.toml", release::FOLDER, entry.version);
    let (new, before): (Vec<&Entry>, Vec<&Entry>) = entries
        .iter()
        .partition(|entry| added.contains(&path(entry).as_str()));
    let gathered = new
        .iter()
        .flat_map(|entry| &entry.changes)
        .map(|change| format!("{FOLDER}/{}.toml", change.name))
        .collect();
    let held = before
        .iter()
        .flat_map(|entry| &entry.changes)
        .flat_map(|change| change.surfaces.iter().cloned());
    let left: Vec<String> = gone.iter().cloned().chain(held).collect();
    let mut findings = Vec::new();
    for entry in new {
        let at = path(entry);
        if let Ok(text) = system.read(&context.root.join(&at)) {
            findings.extend(release::added::held(&at, &text, entry, table, &left));
        }
    }
    (gathered, left, findings)
}

/// Returns each surface that a change of a release's entry names: what the
/// releases held.
pub(crate) fn held_by(entries: &[Entry]) -> impl Iterator<Item = String> + '_ {
    entries
        .iter()
        .flat_map(|entry| &entry.changes)
        .flat_map(|change| change.surfaces.iter().cloned())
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
        } else if release::history::is_entry(&changed.path) {
            asked.entries.push(changed.path.clone());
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
    let added = release::history::added(paths, &was.holds);
    let (gathered, left, mut findings) = added_entries(context, system, data, &added, &gone);
    let brought = owed::released(owed::files(paths, &said, &was, &gone), &gathered);
    findings.extend(release::history::findings(base, paths, &was.holds, entries));
    let waiting: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    findings.extend(release::history::waiting(base, &added, &waiting));
    for (path, read) in files {
        let known = if brought
            .brought
            .iter()
            .any(|(file, _)| *file == path.as_str())
        {
            Left::Known(&left)
        } else {
            Left::Unknown
        };
        findings.extend(form::held(path, read, table, known));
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
