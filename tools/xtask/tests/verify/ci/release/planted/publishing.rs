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

/// The `with` of the checkout of the job `publish`: the commit and its parent.
const PUBLISH_CHECKOUT: &str =
    "        with:\n          fetch-depth: 2\n          persist-credentials: false\n";

/// The checkout of the job `windows-arm`, after the last line of its `env`.
const WINDOWS_ARM_CHECKOUT: &str = "      WHEELS: release-in/windows\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n";

/// The step that keeps what the GitHub release attaches, and the step after it, which uploads to Python's package index.
const KEEP_THEN_UPLOAD: &str = "      - name: Keep what the GitHub release attaches with the run\n        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2\n        with:\n          name: release-github\n          path: release-github/\n          retention-days: 1\n          if-no-files-found: error\n\n      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n";

/// The path that the job `publish` keeps with the run.
const KEPT_PATH: &str = "          path: release-github/\n";

/// The name of the step that uploads to Python's package index.
const UPLOAD_NAME: &str =
    "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n";

/// The name of the step that makes the GitHub release.
const RELEASE_NAME: &str =
    "      - name: Make the GitHub release, a pre-release, and its tag last\n";

/// The name of the step that attests.
const ATTEST_NAME: &str = "      - name: Attest each artefact's provenance\n";

/// The name and the condition of the step that says how to finish an upload
/// that stopped.
const STOPPED: &str = "      - name: Say how to finish an upload that stopped\n        if: ${{ failure() && steps.upload.outcome == 'failure' }}\n";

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

/// How each step of the job `publish` runs, each changed or moved: the
/// checkout of the commit alone, of its whole history, and of two commits
/// in another job; what the GitHub release attaches not kept, kept after
/// the upload, and another path kept; and a step on `always()`, one on
/// `!cancelled()`, and the job's condition and the condition of the step
/// that says how to finish an upload, each on the step that makes the
/// GitHub release, and the condition of that step taken away.
pub(super) const ITS_STEPS: [Planted; 11] = [
    (
        PUBLISH_CHECKOUT,
        "        with:\n          persist-credentials: false\n",
        &[
            "a step of `publish` gives its action {\"persist-credentials\":false}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        PUBLISH_CHECKOUT,
        "        with:\n          fetch-depth: 0\n          persist-credentials: false\n",
        &[
            "a step of `publish` gives its action {\"fetch-depth\":0,\"persist-credentials\":false}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        WINDOWS_ARM_CHECKOUT,
        "      WHEELS: release-in/windows\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          fetch-depth: 2\n          persist-credentials: false\n",
        &[
            "a step of `windows-arm` gives its action {\"fetch-depth\":2,\"persist-credentials\":false}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        KEEP_THEN_UPLOAD,
        "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n",
        &[
            "the job `publish` keeps no `release-github/` with the run between its step that attests and its step that uploads to Python's package index, where a person finishes a release that stopped from it",
        ],
    ),
    (
        KEEP_THEN_UPLOAD,
        "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        id: upload\n        uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n        with:\n          packages-dir: release-pypi/\n          attestations: true\n\n      - name: Keep what the GitHub release attaches with the run\n        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2\n        with:\n          name: release-github\n          path: release-github/\n          retention-days: 1\n          if-no-files-found: error\n",
        &[
            "the job `publish` keeps no `release-github/` with the run between its step that attests and its step that uploads to Python's package index, where a person finishes a release that stopped from it",
        ],
    ),
    (
        KEPT_PATH,
        "          path: release-pypi/\n",
        &[
            "the job `publish` keeps no `release-github/` with the run between its step that attests and its step that uploads to Python's package index, where a person finishes a release that stopped from it",
        ],
    ),
    (
        UPLOAD_NAME,
        "      - name: Upload the distribution ordy to Python's package index, by trusted publishing\n        if: ${{ always() }}\n",
        &[
            "the step \"Upload the distribution ordy to Python's package index, by trusted publishing\" of `publish` runs on `${{ always() }}`, which runs it whether or not the steps before it passed",
            "the step \"Upload the distribution ordy to Python's package index, by trusted publishing\" of `publish` runs on the condition \"${{ always() }}\", where it runs on none, and so only where every step before it passed",
        ],
    ),
    (
        ATTEST_NAME,
        "      - name: Attest each artefact's provenance\n        if: ${{ !cancelled() }}\n",
        &[
            "the step \"Attest each artefact's provenance\" of `publish` runs on `${{ !cancelled() }}`, which runs it whether or not the steps before it passed",
            "the step \"Attest each artefact's provenance\" of `publish` runs on the condition \"${{ !cancelled() }}\", where it runs on none, and so only where every step before it passed",
            "the workflow holds the expression `${{ !cancelled() }}`, which is none of the list",
        ],
    ),
    (
        RELEASE_NAME,
        "      - name: Make the GitHub release, a pre-release, and its tag last\n        if: ${{ inputs.publish && github.ref == 'refs/heads/main' }}\n",
        &[
            "the step \"Make the GitHub release, a pre-release, and its tag last\" of `publish` runs on the condition \"${{ inputs.publish && github.ref == 'refs/heads/main' }}\", where it runs on none, and so only where every step before it passed",
        ],
    ),
    (
        RELEASE_NAME,
        "      - name: Make the GitHub release, a pre-release, and its tag last\n        if: ${{ failure() && steps.upload.outcome == 'failure' }}\n",
        &[
            "the step \"Make the GitHub release, a pre-release, and its tag last\" of `publish` runs on the condition \"${{ failure() && steps.upload.outcome == 'failure' }}\", where it runs on none, and so only where every step before it passed",
        ],
    ),
    (
        STOPPED,
        "      - name: Say how to finish an upload that stopped\n",
        &[
            "the step \"Say how to finish an upload that stopped\" of `publish` runs on the condition null, where it runs on \"${{ failure() && steps.upload.outcome == 'failure' }}\" alone",
        ],
    ),
];
