// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every step of the job `macos-x86_64` of the release's workflow, in its
//! order: its name, or its action where it has no name; each key it
//! states beside its name and its script; and its script.

use crate::ci::release::scripts::build::{
    BUILD_THE_ARCHIVES_WITH_DIST, BUILD_THE_WHEELS_AND_THE_SOURCE_DISTRIBUTIONS,
    INSTALL_THE_PINNED_RUST_TOOLCHAIN, INSTALL_THE_RELEASE_S_TOOLS_FROM_THEIR_ROWS,
    NAME_THE_TARGETS_THAT_THIS_SYSTEM_BUILDS, PUT_THE_NOTICES_BESIDE_EACH_PROJECT,
};
use crate::ci::release::scripts::hold::{
    HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION_AND_ITS_FLOOR,
    INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT,
    NOTE_THE_RUNNER_S_PATHS_FOR_THE_CHECK_OF_EVERY_ARTEFACT,
};
use crate::ci::table::Step;

/// Every step of the job `macos-x86_64`, in the workflow's order.
pub(super) const STEPS: [Step; 12] = [
    Step {
        job: "macos-x86_64",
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
        job: "macos-x86_64",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "macos-x86_64",
        name: "Name the targets that this system builds",
        keys: &[],
        run: Some(NAME_THE_TARGETS_THAT_THIS_SYSTEM_BUILDS),
    },
    Step {
        job: "macos-x86_64",
        name: "Install the release's tools from their rows",
        keys: &[],
        run: Some(INSTALL_THE_RELEASE_S_TOOLS_FROM_THEIR_ROWS),
    },
    Step {
        job: "macos-x86_64",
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
        job: "macos-x86_64",
        name: "Put the notices beside each project",
        keys: &[],
        run: Some(PUT_THE_NOTICES_BESIDE_EACH_PROJECT),
    },
    Step {
        job: "macos-x86_64",
        name: "Build the wheels and the source distributions",
        keys: &[],
        run: Some(BUILD_THE_WHEELS_AND_THE_SOURCE_DISTRIBUTIONS),
    },
    Step {
        job: "macos-x86_64",
        name: "Build the archives with dist",
        keys: &[],
        run: Some(BUILD_THE_ARCHIVES_WITH_DIST),
    },
    Step {
        job: "macos-x86_64",
        name: "Hold every artefact to the workspace's version and its floor",
        keys: &[],
        run: Some(HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION_AND_ITS_FLOOR),
    },
    Step {
        job: "macos-x86_64",
        name: "Install each wheel into an environment of its own and run it",
        keys: &[],
        run: Some(INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT),
    },
    Step {
        job: "macos-x86_64",
        name: "Note the runner's paths for the check of every artefact",
        keys: &[],
        run: Some(NOTE_THE_RUNNER_S_PATHS_FOR_THE_CHECK_OF_EVERY_ARTEFACT),
    },
    Step {
        job: "macos-x86_64",
        name: "Keep what the job built with the run",
        keys: &[
            ("id", "keep"),
            (
                "uses",
                "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            ),
            ("with.if-no-files-found", "error"),
            ("with.name", "macos-x86_64"),
            ("with.path", "release-out"),
            ("with.retention-days", "1"),
        ],
        run: None,
    },
];
