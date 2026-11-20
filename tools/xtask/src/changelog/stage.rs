// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `changelog`: reads the table of surfaces and every file of
//! `changes/`, and gives the findings of the two lints.
//!
//! It runs for any change, since a pin may lie anywhere in the tree: the
//! table says where, and a stage decides before it reads a file. It starts
//! no program: the changed set is the one that `verify` read, through
//! [`Context::against`], so that the change is held the same under `--all`.
//! Where no base is known, as outside a git repository, every file of
//! `changes/` is still held to its form, no change is held to bring one, and
//! the stage's note says so.

use crate::changed::Change;
use crate::changelog::form::{self, FOLDER};
use crate::changelog::{owed, surfaces};
use crate::context::Context;
use crate::finding::Outcome;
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
        let mut findings = Vec::new();
        let mut held = Vec::new();
        for entry in system.list(&context.root.join(FOLDER)) {
            let Some(name) = entry.file_name().map(|name| name.to_string_lossy()) else {
                continue;
            };
            // A name that opens with `.` is a file that a system or an editor
            // leaves in a folder, and never a change's file.
            if name.starts_with('.') {
                continue;
            }
            let path = format!("{FOLDER}/{name}");
            match system.read(&entry) {
                Ok(text) => {
                    let read = form::read(&path, &text, &table);
                    findings.extend(read.faults);
                    held.push((path, read.surfaces));
                }
                Err(_) => findings.push(form::unread(&path)),
            }
        }
        if let Change::Known { base, paths, .. } = context.against() {
            let brought: Vec<String> = held
                .into_iter()
                .filter(|(path, _)| {
                    paths
                        .iter()
                        .any(|changed| !changed.deleted && changed.path == *path)
                })
                .flat_map(|(_, names)| names)
                .collect();
            findings.extend(owed::findings(base, paths, &table, &brought));
        }
        Outcome::found(findings)
    }

    fn detail(&self, context: &Context) -> Option<String> {
        match context.against() {
            Change::Unknown(_) => Some(
                "No base is known, so each file of `changes/` was held to its form, and no change was held to bring one."
                    .to_owned(),
            ),
            Change::Known { .. } => None,
        }
    }
}
