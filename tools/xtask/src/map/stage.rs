// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `map`: when a change wakes it, and what it reads of the
//! workspace to place every member and judge every dependency it declares.

use std::collections::BTreeMap;

use crate::changed::Change;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::map::place::Placed;
use crate::map::workspace::Member;
use crate::map::{judge, place, read, table, workspace};
use crate::stage::{Decision, Kind, Stage};
use crate::system::System;

/// The stage that holds the workspace to its map.
#[derive(Clone, Copy, Debug)]
pub struct Map;

impl Stage for Map {
    fn name(&self) -> &'static str {
        "map"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        match &context.change {
            Change::Unknown(_) => Decision::Run,
            Change::Known { paths, .. } if paths.iter().any(|changed| watched(&changed.path)) => {
                Decision::Run
            }
            Change::Known { .. } => Decision::Skip(
                context
                    .change
                    .untouched("no `Cargo.toml`, not `crates/map.toml`, and no example or bench"),
            ),
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let text = match system.read(&context.root.join(table::PATH)) {
            Ok(text) => text,
            Err(why) => {
                return Outcome::found(vec![table::fault(
                    "",
                    0,
                    &format!("The map cannot be read: {why}"),
                    "Restore `crates/map.toml`, which says what each row, context and layer may depend on.",
                )]);
            }
        };
        let table = match read::read(&text) {
            Ok(table) => table,
            Err(faults) => return Outcome::found(faults),
        };
        match Workspace::read(context, system) {
            Ok(workspace) => workspace.judged(&table, context, system),
            Err(failed) => failed,
        }
    }
}

/// Returns whether a change to `path` can change the map lint's answer: a
/// manifest, which declares a crate and its dependencies or moves it; the
/// map; or an example or a bench, which `MAP-007` reads.
#[must_use]
pub fn watched(path: &str) -> bool {
    path == table::PATH
        || path == "Cargo.toml"
        || path.ends_with("/Cargo.toml")
        || ["examples/", "benches/"]
            .iter()
            .any(|folder| path.starts_with(folder) || path.contains(&format!("/{folder}")))
}

/// What the lint reads of the workspace.
struct Workspace {
    members: Vec<Member>,
    entries: Vec<(String, u32)>,
    disk: Vec<String>,
}

impl Workspace {
    /// Reads the members from cargo, the entries of `members`, and the disk.
    fn read(context: &Context, system: &dyn System) -> Result<Self, Outcome> {
        let members = workspace::read(context, system).map_err(Outcome::failed)?;
        let root = system
            .read(&context.root.join("Cargo.toml"))
            .and_then(|manifest| workspace::entries(&manifest))
            .map_err(|why| {
                failed(
                    "xtask",
                    &format!("The root `Cargo.toml` cannot be read: {why}"),
                    "Make the root `Cargo.toml` readable TOML, and run `cargo xtask verify` again.",
                )
            })?;
        Ok(Self {
            members,
            entries: root,
            disk: workspace::on_disk(system, &context.root),
        })
    }

    /// Places every member and judges every dependency it declares.
    fn judged(&self, table: &table::Table, context: &Context, system: &dyn System) -> Outcome {
        let mut outcome = Outcome::found(place::members(&self.entries, &self.disk));
        let mut placed = Vec::new();
        for member in &self.members {
            let (found, misplaced) = place::locate(table, member);
            outcome.findings.extend(misplaced);
            if let Some(place) = found {
                placed.push(Placed { member, place });
            }
        }
        let mut manifests = BTreeMap::new();
        for from in &placed {
            for dependency in &from.member.dependencies {
                let Some(broken) = judge::judge(table, &placed, from, dependency) else {
                    continue;
                };
                let manifest = &from.member.manifest;
                let text = manifests
                    .entry(manifest.clone())
                    .or_insert_with(|| system.read(&context.root.join(manifest)));
                match text {
                    Ok(text) => outcome.findings.push(Finding::new(
                        broken.lint,
                        manifest,
                        workspace::declared_at(text, dependency),
                        &broken.message,
                        &broken.fix,
                    )),
                    Err(why) => outcome.failures.push(ToolFailure::new(
                        "xtask",
                        &format!("The manifest `{manifest}` cannot be read: {why}"),
                        &format!("Make `{manifest}` readable, and run `cargo xtask verify` again."),
                    )),
                }
            }
        }
        outcome
    }
}

fn failed(tool: &str, message: &str, fix: &str) -> Outcome {
    Outcome::failed(ToolFailure::new(tool, message, fix))
}
