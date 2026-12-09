// SPDX-License-Identifier: MIT OR Apache-2.0
//! What changed between two revisions of one repository, and between a revision and the working tree, each move as git's rename detection finds it: `oracle.rs` records the two trees and asks `git` itself which files it pairs; `shapes.rs` three moves of a project's history, each in a small tree; `rule.rs` what pairs and what does not.

mod oracle;
mod rule;
mod shapes;
