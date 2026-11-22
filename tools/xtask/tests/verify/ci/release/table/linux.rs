// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every step of the job `linux` of the release's workflow, in its
//! order: its name, or its action where it has no name; each key it
//! states beside its name and its script; and its script.

use crate::ci::release::scripts::build::{
    BUILD_A_WHEEL_FROM_EACH_SOURCE_DISTRIBUTION, BUILD_THE_ARCHIVES_WITH_DIST,
    BUILD_THE_WHEELS_AND_THE_SOURCE_DISTRIBUTIONS, INSTALL_THE_FREE_THREADED_PYTHON,
    INSTALL_THE_PINNED_RUST_TOOLCHAIN, INSTALL_THE_RELEASE_S_TOOLS_FROM_THEIR_ROWS,
    INSTALL_UV_FROM_ITS_ROW_OF_THE_TABLE, NAME_THE_TARGETS_THAT_THIS_SYSTEM_BUILDS,
    PUT_THE_NOTICES_BESIDE_EACH_PROJECT,
};
use crate::ci::release::scripts::hold::{
    HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION_AND_ITS_FLOOR,
    INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT,
    NOTE_THE_RUNNER_S_PATHS_FOR_THE_CHECK_OF_EVERY_ARTEFACT,
    RUN_THE_GIL_S_TEST_ON_A_FREE_THREADED_PYTHON,
};
use crate::ci::table::Step;

/// Every step of the job `linux`, in the workflow's order.
pub(super) const STEPS: [Step; 16] = [
    Step {
        job: "linux",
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
        job: "linux",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "linux",
        name: "Name the targets that this system builds",
        keys: &[],
        run: Some(NAME_THE_TARGETS_THAT_THIS_SYSTEM_BUILDS),
    },
    Step {
        job: "linux",
        name: "Install uv from its row of the table",
        keys: &[],
        run: Some(INSTALL_UV_FROM_ITS_ROW_OF_THE_TABLE),
    },
    Step {
        job: "linux",
        name: "Install the release's tools from their rows",
        keys: &[],
        run: Some(INSTALL_THE_RELEASE_S_TOOLS_FROM_THEIR_ROWS),
    },
    Step {
        job: "linux",
        name: "Install the free-threaded Python",
        keys: &[],
        run: Some(INSTALL_THE_FREE_THREADED_PYTHON),
    },
    Step {
        job: "linux",
        name: "Fetch the notices, by their id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            ("with.artifact-ids", "${{ needs.notices.outputs.artifact }}"),
            ("with.path", "release-in/notices"),
        ],
        run: None,
    },
    Step {
        job: "linux",
        name: "Put the notices beside each project",
        keys: &[],
        run: Some(PUT_THE_NOTICES_BESIDE_EACH_PROJECT),
    },
    Step {
        job: "linux",
        name: "Build the wheels and the source distributions",
        keys: &[],
        run: Some(BUILD_THE_WHEELS_AND_THE_SOURCE_DISTRIBUTIONS),
    },
    Step {
        job: "linux",
        name: "Build the archives with dist",
        keys: &[],
        run: Some(BUILD_THE_ARCHIVES_WITH_DIST),
    },
    Step {
        job: "linux",
        name: "Hold every artefact to the workspace's version and its floor",
        keys: &[],
        run: Some(HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION_AND_ITS_FLOOR),
    },
    Step {
        job: "linux",
        name: "Build a wheel from each source distribution",
        keys: &[],
        run: Some(BUILD_A_WHEEL_FROM_EACH_SOURCE_DISTRIBUTION),
    },
    Step {
        job: "linux",
        name: "Install each wheel into an environment of its own and run it",
        keys: &[],
        run: Some(INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT),
    },
    Step {
        job: "linux",
        name: "Run the GIL's test on a free-threaded Python",
        keys: &[],
        run: Some(RUN_THE_GIL_S_TEST_ON_A_FREE_THREADED_PYTHON),
    },
    Step {
        job: "linux",
        name: "Note the runner's paths for the check of every artefact",
        keys: &[],
        run: Some(NOTE_THE_RUNNER_S_PATHS_FOR_THE_CHECK_OF_EVERY_ARTEFACT),
    },
    Step {
        job: "linux",
        name: "Keep what the job built with the run",
        keys: &[
            ("id", "keep"),
            (
                "uses",
                "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            ),
            ("with.if-no-files-found", "error"),
            ("with.name", "linux"),
            ("with.path", "release-out"),
            ("with.retention-days", "1"),
        ],
        run: None,
    },
];
