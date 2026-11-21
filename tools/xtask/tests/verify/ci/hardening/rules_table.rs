// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow that looks at the rules of `main`, whole, as two
//! tables, in the form of the first workflow's (`../table.rs`): every step
//! of its job, with its script and each key it states, and every other key
//! and value. The tests hold the workflow equal to them.

use super::rules_scripts::{
    ASK_WHICH_RULES_HOLD_MAIN, BUILD_THE_TOOL, HOLD_THE_RULES_TO_WHAT_THE_REPOSITORY_EXPECTS,
    INSTALL_THE_PINNED_RUST_TOOLCHAIN, MAKE_EVERY_TRACKED_FILE_NEWER_THAN_THE_RESTORED_BUILD,
};
use crate::ci::table::Step;

/// Every step of the workflow, job by job, in the workflow's order.
pub(super) const STEPS: [Step; 7] = [
    Step {
        job: "drift",
        name: "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        keys: &[
            (
                "uses",
                "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            ),
            ("with.persist-credentials", "false"),
        ],
        run: None,
    },
    Step {
        job: "drift",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "drift",
        name: "Restore the build that main kept",
        keys: &[
            (
                "uses",
                "actions/cache/restore@55cc8345863c7cc4c66a329aec7e433d2d1c52a9",
            ),
            (
                "with.key",
                "build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}",
            ),
            (
                "with.path",
                "~/.cargo/registry/index\n~/.cargo/registry/cache\ntarget\n",
            ),
        ],
        run: None,
    },
    Step {
        job: "drift",
        name: "Make every tracked file newer than the restored build",
        keys: &[],
        run: Some(MAKE_EVERY_TRACKED_FILE_NEWER_THAN_THE_RESTORED_BUILD),
    },
    Step {
        job: "drift",
        name: "Build the tool",
        keys: &[],
        run: Some(BUILD_THE_TOOL),
    },
    Step {
        job: "drift",
        name: "Ask which rules hold main",
        keys: &[("env.GH_TOKEN", "${{ github.token }}")],
        run: Some(ASK_WHICH_RULES_HOLD_MAIN),
    },
    Step {
        job: "drift",
        name: "Hold the rules to what the repository expects",
        keys: &[],
        run: Some(HOLD_THE_RULES_TO_WHAT_THE_REPOSITORY_EXPECTS),
    },
];

/// Every key of the workflow outside its jobs' steps, with its value, by key.
pub(super) const REST: [(&str, &str); 15] = [
    ("env.CARGO_INCREMENTAL", "0"),
    ("env.CARGO_PROFILE_DEV_DEBUG", "line-tables-only"),
    ("env.CARGO_TERM_COLOR", "never"),
    ("jobs.drift.permissions.contents", "read"),
    ("jobs.drift.runs-on", "ubuntu-latest"),
    ("jobs.drift.timeout-minutes", "15"),
    ("name", "rules"),
    ("on.pull_request.paths.0", ".github/rules.toml"),
    ("on.pull_request.paths.1", ".github/workflows/rules.yml"),
    ("on.pull_request.paths.2", "tools/xtask/src/ci/drift.rs"),
    ("on.pull_request.paths.3", "tools/xtask/src/ci/drift/**"),
    ("on.push.branches.0", "main"),
    ("on.schedule.0.cron", "23 5 * * *"),
    ("on.workflow_dispatch", "null"),
    ("permissions", "{}"),
];
