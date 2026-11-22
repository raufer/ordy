// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every step of the job `installers` of the release's workflow, in its
//! order: its name, or its action where it has no name; each key it
//! states beside its name and its script; and its script.

use crate::ci::release::scripts::build::{
    BUILD_THE_INSTALLERS_THE_FORMULA_AND_THE_CHECKSUMS_WITH_DIST,
    INSTALL_THE_PINNED_RUST_TOOLCHAIN, INSTALL_THE_RELEASE_S_TOOLS_FROM_THEIR_ROWS,
    INSTALL_UV_FROM_ITS_ROW_OF_THE_TABLE, PUT_THE_NOTICES_BESIDE_EACH_PROJECT,
};
use crate::ci::release::scripts::hold::{
    HOLD_EVERY_ARTEFACT_FREE_OF_EACH_RUNNER_S_PATHS,
    SAY_WHAT_THE_RUN_BUILT_AND_THAT_IT_PUBLISHED_NOTHING,
};
use crate::ci::table::Step;

/// Every step of the job `installers`, in the workflow's order.
pub(super) const STEPS: [Step; 15] = [
    Step {
        job: "installers",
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
        job: "installers",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "installers",
        name: "Install uv from its row of the table",
        keys: &[],
        run: Some(INSTALL_UV_FROM_ITS_ROW_OF_THE_TABLE),
    },
    Step {
        job: "installers",
        name: "Install the release's tools from their rows",
        keys: &[],
        run: Some(INSTALL_THE_RELEASE_S_TOOLS_FROM_THEIR_ROWS),
    },
    Step {
        job: "installers",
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
        job: "installers",
        name: "Put the notices beside each project",
        keys: &[],
        run: Some(PUT_THE_NOTICES_BESIDE_EACH_PROJECT),
    },
    Step {
        job: "installers",
        name: "Fetch what the job linux built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            ("with.artifact-ids", "${{ needs.linux.outputs.artifact }}"),
            ("with.path", "release-in/linux"),
        ],
        run: None,
    },
    Step {
        job: "installers",
        name: "Fetch what the job linux-arm built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            (
                "with.artifact-ids",
                "${{ needs.linux-arm.outputs.artifact }}",
            ),
            ("with.path", "release-in/linux-arm"),
        ],
        run: None,
    },
    Step {
        job: "installers",
        name: "Fetch what the job macos-arm64 built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            (
                "with.artifact-ids",
                "${{ needs.macos-arm64.outputs.artifact }}",
            ),
            ("with.path", "release-in/macos-arm64"),
        ],
        run: None,
    },
    Step {
        job: "installers",
        name: "Fetch what the job macos-x86_64 built, by its id",
        keys: &[
            (
                "uses",
                "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333",
            ),
            (
                "with.artifact-ids",
                "${{ needs.macos-x86_64.outputs.artifact }}",
            ),
            ("with.path", "release-in/macos-x86_64"),
        ],
        run: None,
    },
    Step {
        job: "installers",
        name: "Fetch what the job windows built, by its id",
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
        job: "installers",
        name: "Build the installers, the formula and the checksums with dist",
        keys: &[],
        run: Some(BUILD_THE_INSTALLERS_THE_FORMULA_AND_THE_CHECKSUMS_WITH_DIST),
    },
    Step {
        job: "installers",
        name: "Hold every artefact free of each runner's paths",
        keys: &[("env.UV_PYTHON_PREFERENCE", "only-managed")],
        run: Some(HOLD_EVERY_ARTEFACT_FREE_OF_EACH_RUNNER_S_PATHS),
    },
    Step {
        job: "installers",
        name: "Keep what the job built with the run",
        keys: &[
            ("id", "keep"),
            (
                "uses",
                "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            ),
            ("with.if-no-files-found", "error"),
            ("with.name", "installers"),
            ("with.path", "release-out"),
            ("with.retention-days", "1"),
        ],
        run: None,
    },
    Step {
        job: "installers",
        name: "Say what the run built, and that it published nothing",
        keys: &[("if", "${{ always() }}")],
        run: Some(SAY_WHAT_THE_RUN_BUILT_AND_THAT_IT_PUBLISHED_NOTHING),
    },
];
