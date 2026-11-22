// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every step of the job `ref` of the release's workflow, in its
//! order: its name, or its action where it has no name; each key it
//! states beside its name and its script; and its script.

use crate::ci::release::scripts::hold::REFUSE_EVERY_REF_BUT_MAIN;
use crate::ci::table::Step;

/// Every step of the job `ref`, in the workflow's order.
pub(super) const STEPS: [Step; 1] = [Step {
    job: "ref",
    name: "Refuse every ref but main",
    keys: &[("env.REF", "${{ github.ref }}")],
    run: Some(REFUSE_EVERY_REF_BUT_MAIN),
}];
