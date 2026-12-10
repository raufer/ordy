// SPDX-License-Identifier: MIT OR Apache-2.0
//! The ways to publish but the one job's, that `planted.rs` plants in a
//! copy of the release's workflow: each a text of the committed workflow,
//! what it is replaced by, and the sentences that the planted workflow
//! gives.

use super::faults::{Planted, TOKEN};

/// The condition that the job `publish` runs on, as committed.
const CONDITION: &str = "    if: ${{ inputs.publish && github.ref == 'refs/heads/main' }}\n";

/// The environment that the job `publish` runs in, as committed.
const ENVIRONMENT: &str = "    environment: release\n";

/// The head of the job `installers`, up to its permissions.
const INSTALLERS_HEAD: &str = "  installers:\n    needs: [ref, notices, linux, linux-arm, macos-arm64, macos-x86_64, windows, windows-arm]\n    runs-on: ubuntu-latest\n    timeout-minutes: 30\n    permissions:\n      contents: read\n";

/// The last permission of the job `publish`, and the line after it.
const PUBLISH_GRANTS_END: &str = "      attestations: write # to keep the attestation of each artefact with the repository\n    steps:\n";

/// The `with` of the step that uploads to Python's package index.
const UPLOAD_WITH: &str = "          packages-dir: release-pypi/\n          attestations: true\n";

/// The `env` of the step of `installers` that holds every artefact free of
/// each runner's paths.
const INSTALLERS_ENV: &str = "        env:\n          UV_PYTHON_PREFERENCE: only-managed\n";

/// The concurrency of the job `publish`, as committed.
const CONCURRENCY: &str =
    "    concurrency:\n      group: release-publish\n      cancel-in-progress: false\n";

/// The last line of the `with` of the step that attests.
const ATTEST_WITH_END: &str = "            release-github/ordy-*.release.json\n";

/// The four ways to publish that the job `publish` is held against: from
/// another ref, without its environment, with an identity token granted to
/// another job, and with a secret read; and the run's token, or the upload,
/// outside that job.
pub(super) const PUBLISHING: [Planted; 16] = [
    (
        CONDITION,
        "    if: ${{ inputs.publish }}\n",
        &[
            "the job `publish` runs on the condition \"${{ inputs.publish }}\", where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
            "the workflow holds the expression `${{ inputs.publish }}`, which is none of the list",
        ],
    ),
    (
        CONDITION,
        "    if: ${{ inputs.publish && github.ref == 'refs/heads/alpha' }}\n",
        &[
            "the job `publish` runs on the condition \"${{ inputs.publish && github.ref == 'refs/heads/alpha' }}\", where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
            "the workflow holds the expression `${{ inputs.publish && github.ref == 'refs/heads/alpha' }}`, which is none of the list",
        ],
    ),
    (
        CONDITION,
        "    if: ${{ inputs.publish || github.ref == 'refs/heads/main' }}\n",
        &[
            "the job `publish` runs on the condition \"${{ inputs.publish || github.ref == 'refs/heads/main' }}\", where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
            "the workflow holds the expression `${{ inputs.publish || github.ref == 'refs/heads/main' }}`, which is none of the list",
        ],
    ),
    (
        CONDITION,
        "",
        &[
            "the job `publish` runs on the condition null, where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
        ],
    ),
    (
        CONDITION,
        "    if: ${{ always() }}\n",
        &[
            "the job `publish` runs on the condition \"${{ always() }}\", where it runs on `${{ inputs.publish && github.ref == 'refs/heads/main' }}` alone",
        ],
    ),
    (
        ENVIRONMENT,
        "",
        &["the job `publish` runs in the environment null, where it runs in `release` alone"],
    ),
    (
        ENVIRONMENT,
        "    environment: pypi\n",
        &["the job `publish` runs in the environment \"pypi\", where it runs in `release` alone"],
    ),
    (
        ENVIRONMENT,
        "    environment:\n      name: release\n",
        &[
            "the job `publish` runs in the environment {\"name\":\"release\"}, where it runs in `release` alone",
        ],
    ),
    (
        INSTALLERS_HEAD,
        "  installers:\n    needs: [ref, notices, linux, linux-arm, macos-arm64, macos-x86_64, windows, windows-arm]\n    runs-on: ubuntu-latest\n    timeout-minutes: 30\n    permissions:\n      contents: read\n      id-token: write\n",
        &[
            "the job `installers` is granted {\"contents\":\"read\",\"id-token\":\"write\"}, where it is granted `contents: read` alone",
        ],
    ),
    (
        "permissions: {}\n",
        "permissions:\n  id-token: write\n",
        &["the workflow grants {\"id-token\":\"write\"} at its top, where it grants nothing"],
    ),
    (
        INSTALLERS_HEAD,
        "  installers:\n    needs: [ref, notices, linux, linux-arm, macos-arm64, macos-x86_64, windows, windows-arm]\n    runs-on: ubuntu-latest\n    timeout-minutes: 30\n    environment: release\n    permissions:\n      contents: read\n",
        &["the job `installers` states `environment`"],
    ),
    (
        UPLOAD_WITH,
        "          packages-dir: release-pypi/\n          attestations: true\n          password: ${{ secrets.PYPI_API_TOKEN }}\n",
        &[
            "a step of `publish` gives its action {\"packages-dir\":\"release-pypi/\",\"attestations\":true,\"password\":\"${{ secrets.PYPI_API_TOKEN }}\"}, which is not the form of `with` that the list gives it",
            "the workflow holds the expression `${{ secrets.PYPI_API_TOKEN }}`, which is none of the list",
        ],
    ),
    (
        TOKEN,
        "          GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}\n",
        &[
            "the workflow holds the expression `${{ secrets.GITHUB_TOKEN }}`, which is none of the list",
        ],
    ),
    (
        PUBLISH_GRANTS_END,
        "      attestations: write # to keep the attestation of each artefact with the repository\n    env:\n      KEY: ${{ secrets.KEY }}\n    steps:\n",
        &[
            "the job `publish` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        INSTALLERS_ENV,
        "        env:\n          UV_PYTHON_PREFERENCE: only-managed\n          GH_TOKEN: ${{ github.token }}\n",
        &[
            "a step of `installers` sets `GH_TOKEN` in its `env`",
            "the workflow holds the expression `${{ github.token }}` outside the job `publish`, the one job that may hold it",
        ],
    ),
    (
        INSTALLERS_ENV,
        "        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086\n        with:\n          packages-dir: release-out/\n          attestations: true\n        env:\n          UV_PYTHON_PREFERENCE: only-managed\n",
        &[
            "a step of `installers` uses \"pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086\", which is no action of the list",
        ],
    ),
];

/// What the job `publish` alone holds beside its grants, each changed or
/// held elsewhere: its concurrency, the condition of its step that says how
/// to finish an upload that stopped, and the one form of `with` of each of
/// its two actions.
pub(super) const ITS_OWN: [Planted; 7] = [
    (
        CONCURRENCY,
        "",
        &[
            "the job `publish` waits in the concurrency null, where it waits in `{\"group\":\"release-publish\",\"cancel-in-progress\":false}` alone",
        ],
    ),
    (
        CONCURRENCY,
        "    concurrency:\n      group: release-publish\n      cancel-in-progress: true\n",
        &[
            "the job `publish` waits in the concurrency {\"group\":\"release-publish\",\"cancel-in-progress\":true}, where it waits in `{\"group\":\"release-publish\",\"cancel-in-progress\":false}` alone",
        ],
    ),
    (
        INSTALLERS_HEAD,
        "  installers:\n    needs: [ref, notices, linux, linux-arm, macos-arm64, macos-x86_64, windows, windows-arm]\n    runs-on: ubuntu-latest\n    timeout-minutes: 30\n    concurrency:\n      group: release-publish\n    permissions:\n      contents: read\n",
        &["the job `installers` states `concurrency`"],
    ),
    (
        INSTALLERS_ENV,
        "        if: ${{ failure() && steps.upload.outcome == 'failure' }}\n        env:\n          UV_PYTHON_PREFERENCE: only-managed\n",
        &[
            "a step of `installers` runs on the condition \"${{ failure() && steps.upload.outcome == 'failure' }}\", which is none of the list",
            "the workflow holds the expression `${{ failure() && steps.upload.outcome == 'failure' }}` outside the job `publish`, the one job that may hold it",
        ],
    ),
    (
        ATTEST_WITH_END,
        "            release-github/ordy-*.release.json\n          push-to-registry: true\n",
        &[
            "a step of `publish` gives its action {\"subject-path\":\"release-pypi/*\\nrelease-github/ordy-*.tar.xz\\nrelease-github/ordy-*.zip\\nrelease-github/ordy-*.release.json\\n\",\"push-to-registry\":true}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        UPLOAD_WITH,
        "          packages-dir: release-pypi/\n          attestations: false\n",
        &[
            "a step of `publish` gives its action {\"packages-dir\":\"release-pypi/\",\"attestations\":false}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        UPLOAD_WITH,
        "          packages-dir: release-pypi/\n          attestations: true\n          skip-existing: true\n",
        &[
            "a step of `publish` gives its action {\"packages-dir\":\"release-pypi/\",\"attestations\":true,\"skip-existing\":true}, which is not the form of `with` that the list gives it",
        ],
    ),
];
