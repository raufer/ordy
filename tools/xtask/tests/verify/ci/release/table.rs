// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the release, whole, as two tables, in the form
//! of the first workflow's (`../table.rs`): every step of its jobs, with its
//! script and each key it states, and every other key and value. The tests
//! hold the workflow equal to them.

use super::scripts::{
    BUILD_A_WHEEL_FROM_EACH_SOURCE_DISTRIBUTION, BUILD_THE_FOUR_DISTRIBUTIONS,
    HOLD_EVERY_ARTEFACT_FREE_OF_THE_RUNNER_S_PATHS, HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION,
    INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT,
    INSTALL_THE_PINNED_RUST_TOOLCHAIN, INSTALL_UV_FROM_ITS_ROW_OF_THE_TABLE,
    REFUSE_EVERY_REF_BUT_MAIN_AND_THE_BRANCHES_OF_THE_DRY_RUN,
    SAY_WHAT_THE_RUN_BUILT_AND_THAT_IT_PUBLISHED_NOTHING,
};
use crate::ci::table::Step;

/// Every step of the workflow, job by job, in the workflow's order.
pub(super) const STEPS: [Step; 10] = [
    Step {
        job: "ref",
        name: "Refuse every ref but main and the branches of the dry run",
        keys: &[("env.REF", "${{ github.ref }}")],
        run: Some(REFUSE_EVERY_REF_BUT_MAIN_AND_THE_BRANCHES_OF_THE_DRY_RUN),
    },
    Step {
        job: "build",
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
        job: "build",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "build",
        name: "Install uv from its row of the table",
        keys: &[],
        run: Some(INSTALL_UV_FROM_ITS_ROW_OF_THE_TABLE),
    },
    Step {
        job: "build",
        name: "Build the four distributions",
        keys: &[],
        run: Some(BUILD_THE_FOUR_DISTRIBUTIONS),
    },
    Step {
        job: "build",
        name: "Hold every artefact free of the runner's paths",
        keys: &[],
        run: Some(HOLD_EVERY_ARTEFACT_FREE_OF_THE_RUNNER_S_PATHS),
    },
    Step {
        job: "build",
        name: "Hold every artefact to the workspace's version",
        keys: &[],
        run: Some(HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION),
    },
    Step {
        job: "build",
        name: "Build a wheel from each source distribution",
        keys: &[],
        run: Some(BUILD_A_WHEEL_FROM_EACH_SOURCE_DISTRIBUTION),
    },
    Step {
        job: "build",
        name: "Install each wheel into an environment of its own and run it",
        keys: &[("env.UV_PYTHON_DOWNLOADS", "never")],
        run: Some(INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT),
    },
    Step {
        job: "build",
        name: "Say what the run built, and that it published nothing",
        keys: &[("if", "${{ always() }}")],
        run: Some(SAY_WHAT_THE_RUN_BUILT_AND_THAT_IT_PUBLISHED_NOTHING),
    },
];

/// Every key of the workflow outside its jobs' steps, with its value, by key.
pub(super) const REST: [(&str, &str); 12] = [
    ("env.CARGO_INCREMENTAL", "0"),
    ("env.CARGO_TERM_COLOR", "never"),
    ("jobs.build.needs", "ref"),
    ("jobs.build.permissions.contents", "read"),
    ("jobs.build.runs-on", "ubuntu-latest"),
    ("jobs.build.timeout-minutes", "45"),
    ("jobs.ref.permissions.contents", "read"),
    ("jobs.ref.runs-on", "ubuntu-latest"),
    ("jobs.ref.timeout-minutes", "5"),
    ("name", "release"),
    ("on.workflow_dispatch", "null"),
    ("permissions", "{}"),
];
