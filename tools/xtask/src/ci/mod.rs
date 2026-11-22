// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflows under `.github/workflows/` ask of the tool, so that
//! each of their decisions is code with tests and no YAML.
//!
//! - `cargo xtask plan --stage pr --base REF [--head REF] [--main PLAN]
//!   [--summary FILE]` and `cargo xtask plan --stage main` print
//!   `due=<jobs>`, the jobs that the run is due, and `against=<base>`, what
//!   `verify` judges the change against ([`plan`]). It reads the paths of
//!   the change from git and nothing of the workspace: with `--head`, the
//!   paths that differ between where the two commits part and the head,
//!   whatever the folder it is run in holds; without it, the change of the
//!   working tree. `--main` gives what was kept of the answer of the planner
//!   of the base for the same change, and the plan is then what either
//!   names: a pull request can widen the plan and never narrow it. A base
//!   that gave no plan owes every job, and the run says so: in a note, and
//!   with `--summary`, in the run's summary, which is that file, and as an
//!   annotation. Without `--main`, this planner answers alone, as the
//!   planner of the base is asked.
//! - `cargo xtask listed --base REF --base-tree DIR --before FILE --after
//!   FILE` compares the tests that the runner lists at the base, whose
//!   checkout is `DIR`, and in the change, and finds each that the base runs
//!   and the change does not ([`listed`]).
//! - `cargo xtask drift --expected FILE --answer FILE [--summary FILE]`
//!   holds the rules that GitHub answers for `main` to what the repository
//!   expects ([`drift`]), for the second workflow, which asks each day.
//! - [`zizmor`] is the stage of `verify` that runs the workflows' own lint
//!   over everything under `.github/`.
//! - `cargo xtask scanned --stream FILE [--report FILE] [--plain FILE]
//!   [--summary FILE]`
//!   says where each thing that the secret scanner reported stands in the
//!   commits that the job `scan` gave it ([`scanned`]): its commit, its file
//!   and its line, and never the text; and whether the change adds it. The
//!   job asks the tool of the base, never the change's own.
//! - `cargo xtask verdict --due JOBS --jobs FILE` reads the run's own list
//!   of jobs, as GitHub's API gives it, and answers once for the job `ci-ok`
//!   ([`verdict`]). It reads no manifest, so the job that runs it needs no
//!   toolchain.
//! - [`shape`] holds the workflow to the structure that the verdict relies
//!   on, on the workflow's parsed document; the tool's tests call it, and
//!   also hold the committed workflow whole, by equality with a table.
//! - [`archives`] holds the table that the workflow installs the pinned
//!   tools from to the pins.
//! - [`LISTED`] names every workflow of the repository; the tool's tests
//!   hold the folder of workflows to it.

mod answer;
pub mod archives;
mod ask;
pub mod drift;
pub mod listed;
pub mod plan;
pub mod scanned;
pub mod shape;
pub mod verdict;
mod workflows;
pub mod zizmor;

pub use answer::{Printed, answer, lines};
pub use ask::{Ask, parse};
pub use workflows::{LISTED, REQUIRED, WORKFLOW, WORKFLOWS};
