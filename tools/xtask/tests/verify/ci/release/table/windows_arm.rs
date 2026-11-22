// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every step of the job `windows-arm` of the release's workflow, in its
//! order: its name, or its action where it has no name; each key it
//! states beside its name and its script; and its script.

use crate::ci::release::scripts::build::{
    INSTALL_THE_PINNED_RUST_TOOLCHAIN, NAME_THE_TARGETS_THAT_THIS_SYSTEM_BUILDS,
};
use crate::ci::release::scripts::hold::{
    HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION_AND_ITS_FLOOR,
    INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT,
};
use crate::ci::table::Step;

/// Every step of the job `windows-arm`, in the workflow's order.
pub(super) const STEPS: [Step; 6] = [
    Step {
        job: "windows-arm",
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
        job: "windows-arm",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "windows-arm",
        name: "Name the targets that this system builds",
        keys: &[],
        run: Some(NAME_THE_TARGETS_THAT_THIS_SYSTEM_BUILDS),
    },
    Step {
        job: "windows-arm",
        name: "Fetch what the Windows job built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            ("with.artifact-ids", "${{ needs.windows.outputs.artifact }}"),
            ("with.path", "release-in/windows"),
        ],
        run: None,
    },
    Step {
        job: "windows-arm",
        name: "Hold every artefact to the workspace's version and its floor",
        keys: &[],
        run: Some(HOLD_EVERY_ARTEFACT_TO_THE_WORKSPACE_S_VERSION_AND_ITS_FLOOR),
    },
    Step {
        job: "windows-arm",
        name: "Install each wheel into an environment of its own and run it",
        keys: &[],
        run: Some(INSTALL_EACH_WHEEL_INTO_AN_ENVIRONMENT_OF_ITS_OWN_AND_RUN_IT),
    },
];
