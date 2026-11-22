// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every step of the job `notices` of the release's workflow, in its
//! order: its name, or its action where it has no name; each key it
//! states beside its name and its script; and its script.

use crate::ci::release::scripts::build::{
    INSTALL_THE_PINNED_RUST_TOOLCHAIN, INSTALL_THE_RELEASE_S_TOOLS_FROM_THEIR_ROWS,
    WRITE_THE_NOTICES_OF_THE_CRATES_THAT_THE_PROGRAM_LINKS,
};
use crate::ci::table::Step;

/// Every step of the job `notices`, in the workflow's order.
pub(super) const STEPS: [Step; 5] = [
    Step {
        job: "notices",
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
        job: "notices",
        name: "Install the pinned Rust toolchain",
        keys: &[],
        run: Some(INSTALL_THE_PINNED_RUST_TOOLCHAIN),
    },
    Step {
        job: "notices",
        name: "Install the release's tools from their rows",
        keys: &[],
        run: Some(INSTALL_THE_RELEASE_S_TOOLS_FROM_THEIR_ROWS),
    },
    Step {
        job: "notices",
        name: "Write the notices of the crates that the program links",
        keys: &[],
        run: Some(WRITE_THE_NOTICES_OF_THE_CRATES_THAT_THE_PROGRAM_LINKS),
    },
    Step {
        job: "notices",
        name: "Keep what the job built with the run",
        keys: &[
            ("id", "keep"),
            (
                "uses",
                "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
            ),
            ("with.if-no-files-found", "error"),
            ("with.name", "notices"),
            ("with.path", "release-out"),
            ("with.retention-days", "1"),
        ],
        run: None,
    },
];
