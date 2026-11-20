// SPDX-License-Identifier: MIT OR Apache-2.0
//! The map lint: holds every crate of the workspace to `crates/map.toml`, from
//! what the manifests declare and never from a crate's source.
//!
//! It reads the map ([`read`] into the types of [`table`], held together by
//! [`whole`]), cargo's own description of the members and of the dependencies
//! each declares, the entries of `members` in the root `Cargo.toml`, and the
//! crates on disk ([`workspace`]). A crate's folder gives its place
//! ([`place`]), and each dependency it declares on another member is judged
//! against the places of both crates ([`judge`], with what the map gives in
//! [`gives`]):
//!
//! | Id | What it holds |
//! |---|---|
//! | `MAP-001` | a crate depends only on what its row and its layer may, on a crate of its own layer only where the map names it, on another context only as the map of contexts says, on a crate that names its only dependents only as one of them, and in its tests on its context's suites too |
//! | `MAP-002` | every crate sits in a row's folder, a context's crate in a layer, a tool in `tools/` as the map lists it; a crate of the product is named `importa-` and its folder's name, the program `importa` alone, a tool by its folder's name; `members` names each crate once, by its folder; a tool depends only on what the map lists, and nothing depends on a tool, save in tests on one that states so |
//! | `MAP-003` | of a context, a face depends on a crate of its application alone, and of the engine's on `run` alone |
//! | `MAP-004` | `facts` depends on no crate of the workspace |
//! | `MAP-005` | `formats`, and every crate of `mechanisms` and of `utils`, depends on no crate of the workspace: each sits in a row whose list is empty |
//! | `MAP-007` | only a host depends on `infrastructure`, save the tests that may depend on `parse-ruff` |
//! | `MAP-012` | a suite is only ever a test's dependency |
//!
//! A crate is named in the map and in its findings by its word
//! ([`workspace::word`]): the name its manifest states less `importa-`, which
//! is its folder's name.
//!
//! A map with a fault is a `[map]` finding, and no crate is judged by it.

pub mod broken;
pub mod gives;
pub mod judge;
pub mod place;
pub mod read;
mod reader;
pub mod table;
pub mod whole;
pub mod workspace;

use std::collections::BTreeMap;

use crate::changed::Change;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::map::place::Placed;
use crate::map::workspace::Member;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::{CARGO_INSTALL, Tool, cargo};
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

/// Returns whether a change to `path` can change the map lint's verdict: a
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
        let invocation = cargo(context, &["metadata", "--format-version", "1", "--no-deps"]);
        let output = Tool::new("cargo", CARGO_INSTALL).launch(system, &invocation)?;
        let fix = "Run `cargo metadata --format-version 1 --no-deps` alone, and correct the manifest that it names.";
        if !output.succeeded() {
            let message = format!("`cargo metadata` failed: {}", output.last_words());
            return Err(failed("cargo", &message, fix));
        }
        let members = workspace::members(&output.stdout, &context.root)
            .map_err(|why| failed("cargo", &format!("`cargo metadata` printed {why}"), fix))?;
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

#[cfg(test)]
mod tests {
    use super::watched;

    /// A manifest, the map, an example or a bench wakes the lint.
    ///
    /// Scenario: the root manifest, a crate's manifest, the map, an example of a crate and a bench of a crate are each the one changed path.
    ///
    /// Expected behavior:
    /// - each is a path that the lint watches.
    #[test]
    fn a_manifest_the_map_an_example_or_a_bench_wakes_the_lint() {
        for path in [
            "Cargo.toml",
            "crates/formats/Cargo.toml",
            "crates/map.toml",
            "crates/formats/examples/schemas.rs",
            "crates/mechanisms/fold/benches/join.rs",
        ] {
            assert!(watched(path), "{path}");
        }
    }

    /// A source file, a hub or the lockfile leaves the lint asleep.
    ///
    /// Scenario: a crate's source file, a hub, the lockfile and a file of the lint itself are each the one changed path.
    ///
    /// Expected behavior:
    /// - none is a path that the lint watches.
    #[test]
    fn a_source_file_a_hub_or_the_lock_leaves_the_lint_asleep() {
        for path in [
            "crates/formats/src/lib.rs",
            "tools/AGENTS.md",
            "Cargo.lock",
            "tools/xtask/src/map/mod.rs",
        ] {
            assert!(!watched(path), "{path}");
        }
    }
}
