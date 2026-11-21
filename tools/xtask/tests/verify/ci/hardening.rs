// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hardening of CI: the workflows' own lint, as a stage of `verify`,
//! with each planted workflow's report recorded from the real program;
//! the lint and the secret scanner held to their pins by `doctor`; the
//! scripts of the job `scan`, and `cargo xtask scanned` on recorded runs;
//! Dependabot's file, held to its shape on its parsed document; the rules
//! that GitHub holds for `main`, compared through `cargo xtask drift` with
//! answers of the endpoint; the workflow that asks each day, held whole to
//! the tables of `hardening/rules_table.rs`; and the tool's one build, alone
//! and in the whole workspace.

mod dependabot;
mod drift;
mod one_build;
mod pinned;
mod rules_scripts;
mod rules_table;
mod rules_workflow;
mod scan;
mod scan_brought;
mod scan_canary;
mod scanned;
mod scanned_edges;
mod scanned_handed;
mod scanned_long;
mod zizmor;
