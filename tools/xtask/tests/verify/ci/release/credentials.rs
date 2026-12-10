// SPDX-License-Identifier: MIT OR Apache-2.0
//! What could reach a step of the release's workflow, held by its own
//! allow-lists through the holder of `../credentials/`:
//! no upload, tag or release can authenticate without an identity token or
//! a secret, so the workflow is held to admit no credential by structure,
//! whatever its scripts say. Its trigger, its permissions, its runners,
//! every expression, every action and every key of the workflow, of a job,
//! of a step and of an `env` are each one of a fixed list written out here,
//! and anything else is a finding, in any spelling. A list of refused spellings over the
//! scripts stays beside them as a tripwire for the plain ones alone: a
//! script can always be written another way, and the hold is that no
//! credential reaches it.

use serde_json::Value;

use crate::ci::credentials::{CHECKOUT, DOWNLOAD, Lists, UPLOAD};

/// The keys that the workflow states at its top.
const TOP_KEYS: [&str; 5] = ["name", "on", "permissions", "env", "jobs"];

/// The keys that a job states.
const JOB_KEYS: [&str; 8] = [
    "needs",
    "runs-on",
    "timeout-minutes",
    "permissions",
    "defaults",
    "env",
    "outputs",
    "steps",
];

/// The keys that a step states.
const STEP_KEYS: [&str; 7] = ["name", "id", "uses", "with", "env", "run", "if"];

/// The labels of GitHub's hosted runners that a job runs on, byte for byte:
/// a runner of the repository's own could hold what a hosted one does not.
/// Ubuntu's are each named by their release, and `ubuntu-latest` is none of
/// them: GitHub moves that label to its next image, which would change the
/// system under a job with no change to the workflow.
const RUNNERS: [&str; 6] = [
    "ubuntu-26.04",
    "ubuntu-24.04-arm",
    "macos-15",
    "macos-15-intel",
    "windows-latest",
    "windows-11-arm",
];

/// The variables that the workflow's `env` or a step's sets.
const ENV_KEYS: [&str; 4] = [
    "CARGO_TERM_COLOR",
    "CARGO_INCREMENTAL",
    "REF",
    "UV_PYTHON_PREFERENCE",
];

/// The variables that a job's `env` sets: the job's system, its runner's
/// triple, the tools it fetches for that triple, and the folder of the
/// wheels it runs. `TOOLS` and `TRIPLE` are set here alone, so that what
/// a job fetches is read from one place.
const JOB_ENV_KEYS: [&str; 4] = ["SYSTEM", "TRIPLE", "TOOLS", "WHEELS"];

/// Every expression that the workflow holds, byte for byte: the ref, the
/// summary's condition, and the ids of the artefacts that jobs keep and
/// fetch.
const EXPRESSIONS: [&str; 9] = [
    "${{ github.ref }}",
    "${{ always() }}",
    "${{ steps.keep.outputs.artifact-id }}",
    "${{ needs.notices.outputs.artifact }}",
    "${{ needs.linux.outputs.artifact }}",
    "${{ needs.linux-arm.outputs.artifact }}",
    "${{ needs.macos-arm64.outputs.artifact }}",
    "${{ needs.macos-x86_64.outputs.artifact }}",
    "${{ needs.windows.outputs.artifact }}",
];

/// Every condition that a step runs on, byte for byte.
const CONDITIONS: [&str; 1] = ["${{ always() }}"];

/// The release's allow-lists, as the holder takes them.
const RELEASE: Lists = Lists {
    trigger: "workflow_dispatch",
    top_keys: &TOP_KEYS,
    job_keys: &JOB_KEYS,
    step_keys: &STEP_KEYS,
    runners: &RUNNERS,
    env_keys: &ENV_KEYS,
    job_env_keys: &JOB_ENV_KEYS,
    permissions: &[("contents", "read")],
    actions: &[CHECKOUT, UPLOAD, DOWNLOAD],
    expressions: &EXPRESSIONS,
    conditions: &CONDITIONS,
};

/// Returns a sentence for each thing in the release's workflow, whose text
/// is `text` and whose parsed document is `document`, that its allow-lists
/// do not admit, and for each plain spelling that the tripwire finds;
/// nothing for a workflow that no credential can reach.
pub(super) fn reaching(text: &str, document: &Value) -> Vec<String> {
    crate::ci::credentials::reaching(text, document, &RELEASE)
}
