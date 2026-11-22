// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each way in for a credential, planted in a copy of the release's
//! workflow: in another case or another form of YAML, through an escape, an
//! anchor or a context read whole, and each is found by the allow-lists of
//! `credentials.rs`; and the two plain spellings of an upload that the
//! tripwire finds.

use super::WORKFLOW;
use super::credentials::reaching;
use crate::ci::shape::parse;

/// The text that the build job's permissions stand in.
const PERMISSIONS: &str = "    timeout-minutes: 45\n    permissions:\n      contents: read\n";

/// The text that the step of the smoke sets its one variable in.
const ENV: &str = "          UV_PYTHON_DOWNLOADS: never\n";

/// The step that installs the toolchain, by its first line.
const TOOLCHAIN: &str = "      - name: Install the pinned Rust toolchain\n";

/// The workflow's one trigger, as committed.
const ON: &str = "on:\n  workflow_dispatch:\n";

/// Each fault: a text of the committed workflow, what it is replaced by,
/// and the sentences that the planted workflow gives.
const FAULTS: [(&str, &str, &[&str]); 43] = [
    (
        ENV,
        "          UV_PYTHON_DOWNLOADS: never\n          KEY: ${{ SECRETS.KEY }}\n",
        &[
            "a step of `build` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ SECRETS.KEY }}`, which is none of the list",
        ],
    ),
    (
        ENV,
        "          UV_PYTHON_DOWNLOADS: never\n          KEY: ${{ Secrets['KEY'] }}\n",
        &[
            "a step of `build` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ Secrets['KEY'] }}`, which is none of the list",
        ],
    ),
    (
        ENV,
        "          UV_PYTHON_DOWNLOADS: never\n          CTX: ${{ toJSON(github) }}\n",
        &[
            "a step of `build` sets `CTX` in its `env`",
            "the workflow holds the expression `${{ toJSON(github) }}`, which is none of the list",
        ],
    ),
    (
        ENV,
        "          UV_PYTHON_DOWNLOADS: never\n          T: ${{ github['token'] }}\n",
        &[
            "a step of `build` sets `T` in its `env`",
            "the workflow holds the expression `${{ github['token'] }}`, which is none of the list",
        ],
    ),
    (
        ENV,
        "          UV_PYTHON_DOWNLOADS: never\n          KEY: ${{ secrets.KEY }}\n",
        &[
            "a step of `build` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        ENV,
        "          UV_PYTHON_DOWNLOADS: never\n          KEY: \"\\x24{{ secrets.KEY }}\"\n",
        &[
            "a step of `build` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        "env:\n  CARGO_TERM_COLOR: never\n",
        "env:\n  CARGO_TERM_COLOR: never\n  BASH_ENV: ./tools/publish.sh\n",
        &["the workflow sets `BASH_ENV` in its `env`"],
    ),
    (
        "      - name: Install the pinned Rust toolchain\n        run: |\n",
        "      - name: Install the pinned Rust toolchain\n        shell: uv publish --dry-run {0}\n        run: |\n",
        &["a step of `build` states `shell`"],
    ),
    (
        TOOLCHAIN,
        "      - uses: ./.github/actions/publish\n      - name: Install the pinned Rust toolchain\n",
        &[
            "a step of `build` uses \"./.github/actions/publish\", which is no action of the list",
            "a step of `build` gives its action null, where it gives `persist-credentials: false` alone",
        ],
    ),
    (
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@1111111111111111111111111111111111111111",
        &[
            "a step of `build` uses \"actions/checkout@1111111111111111111111111111111111111111\", which is no action of the list",
        ],
    ),
    (
        "          persist-credentials: false\n",
        "          persist-credentials: true\n",
        &[
            "a step of `build` gives its action {\"persist-credentials\":true}, where it gives `persist-credentials: false` alone",
        ],
    ),
    (
        "          persist-credentials: false\n",
        "          persist-credentials: false\n          token: x\n",
        &[
            "a step of `build` gives its action {\"persist-credentials\":false,\"token\":\"x\"}, where it gives `persist-credentials: false` alone",
        ],
    ),
    (
        "jobs:\n",
        "jobs:\n  publish:\n    permissions:\n      contents: read\n    uses: ./.github/workflows/publish.yml\n",
        &[
            "the job `publish` states `uses`",
            "the job `publish` gives `steps` as null, where it is a list",
            "the job `publish` runs on null, which is no hosted runner of the list",
        ],
    ),
    (
        ON,
        "on: [workflow_dispatch, workflow_call]\n",
        &[
            "the workflow starts on [\"workflow_dispatch\",\"workflow_call\"], and not by hand alone",
        ],
    ),
    (
        ON,
        "on:\n  workflow_dispatch:\n  workflow_call:\n",
        &[
            "the workflow starts on {\"workflow_dispatch\":null,\"workflow_call\":null}, and not by hand alone",
        ],
    ),
    (ON, "on: workflow_dispatch\n", &[]),
    (ON, "on: [workflow_dispatch]\n", &[]),
    (
        ON,
        "on:\n  workflow_dispatch:\n  push:\n    tags: [\"v*\"]\n",
        &[
            "the workflow starts on {\"workflow_dispatch\":null,\"push\":{\"tags\":[\"v*\"]}}, and not by hand alone",
        ],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n    Environment: release\n",
        &["the job `build` states `Environment`"],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n    \"environment\": release\n",
        &["the job `build` states `environment`"],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n      ID-TOKEN: write\n",
        &[
            "the job `build` is granted {\"contents\":\"read\",\"ID-TOKEN\":\"write\"}, where it is granted `contents: read` alone",
        ],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n      id-token: write\n",
        &[
            "the job `build` is granted {\"contents\":\"read\",\"id-token\":\"write\"}, where it is granted `contents: read` alone",
        ],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions: ${{ fromJSON(vars.P) }}\n",
        &[
            "the job `build` is granted \"${{ fromJSON(vars.P) }}\", where it is granted `contents: read` alone",
            "the workflow holds the expression `${{ fromJSON(vars.P) }}`, which is none of the list",
        ],
    ),
    (
        "permissions: {}\n",
        "permissions: write-all\n",
        &["the workflow grants \"write-all\" at its top, where it grants nothing"],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions: &p\n      contents: read\n    environment: *p\n",
        &["the job `build` states `environment`"],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n    secrets: inherit\n",
        &["the job `build` states `secrets`"],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n    container: alpine\n",
        &["the job `build` states `container`"],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n    services:\n      s:\n        image: x\n",
        &["the job `build` states `services`"],
    ),
    (
        "permissions: {}\n",
        "permissions: {}\ndefaults:\n  run:\n    shell: bash\n",
        &["the workflow states `defaults` at its top"],
    ),
    (
        "permissions: {}\n",
        "permissions: {}\nrun-name: ${{ secrets.KEY }}\n",
        &[
            "the workflow states `run-name` at its top",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n    env:\n      KEY: ${{ secrets.KEY }}\n",
        &[
            "the job `build` states `env`",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        "        if: ${{ always() }}\n",
        "        if: secrets.KEY != ''\n",
        &[
            "a step of `build` runs on the condition \"secrets.KEY != ''\", which is none of the list",
        ],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n    if: ${{ always() }}\n",
        &["the job `build` states `if`"],
    ),
    (
        "          ls -l \"$out\"\n",
        "          ls -l \"$out\"\n          uv publish \"$out\"/*\n",
        &["a script of `build` holds `uv publish`"],
    ),
    (
        "--retry 3 --output",
        "--retry 3 --upload-file \"$out\" --output",
        &["a script of `build` sends with `curl --upload-file`"],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n      id-token: write\n    permissions:\n      contents: read\n",
        &["the workflow does not read as a map"],
    ),
    (
        PERMISSIONS,
        "    timeout-minutes: 45\n    permissions:\n      contents: read\n    <<: {environment: release}\n",
        &["the job `build` states `environment`"],
    ),
    (ON, "on:\n  workflow_dispatch: {}\n", &[]),
    (
        ON,
        "on:\n  workflow_dispatch:\n    inputs:\n      x:\n        type: string\n",
        &[
            "the workflow starts on {\"workflow_dispatch\":{\"inputs\":{\"x\":{\"type\":\"string\"}}}}, and not by hand alone",
        ],
    ),
    (
        "  build:\n    needs: ref\n    runs-on: ubuntu-latest\n",
        "  build:\n    needs: ref\n    runs-on: [self-hosted, linux]\n",
        &[
            "the job `build` runs on [\"self-hosted\",\"linux\"], which is no hosted runner of the list",
        ],
    ),
    (
        "  build:\n    needs: ref\n    runs-on: ubuntu-latest\n",
        "  build:\n    needs: ref\n    runs-on: ubuntu-24.04\n",
        &["the job `build` runs on \"ubuntu-24.04\", which is no hosted runner of the list"],
    ),
    (
        "        env:\n          UV_PYTHON_DOWNLOADS: never\n",
        "        env: UV_PYTHON_DOWNLOADS\n",
        &["a step of `build` gives `env` as \"UV_PYTHON_DOWNLOADS\", where it is a map"],
    ),
    (
        "env:\n  CARGO_TERM_COLOR: never\n  CARGO_INCREMENTAL: \"0\"\n",
        "env: [CARGO_TERM_COLOR]\n",
        &["the workflow gives `env` as [\"CARGO_TERM_COLOR\"], where it is a map"],
    ),
];

/// Each way in for a credential, and each plain spelling of an upload, is
/// found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each pair of `FAULTS`: a secret read in upper, mixed and lower case, as
/// an index and through an escape of YAML; the run's context read whole and
/// its token as an index; `BASH_ENV` in the workflow's `env` and a step's
/// own `shell`; a local action, the checkout at another commit, with its
/// credentials kept and with a token given; a job that calls another
/// workflow; the trigger with `workflow_call` as a list and as a map, with
/// a push of a tag, and alone as a string and as a list; `environment` in
/// another case, quoted and through an anchor; an identity token in either
/// case, permissions given by an expression, and `write-all` at the top;
/// `secrets`, `container`, `services`, `env` and `if` on a job, and
/// `defaults` and `run-name` at the top; a step's condition written bare; the plain
/// spellings `uv publish` and `curl --upload-file`; the job's permissions
/// given twice, which the parser refuses; and `environment` brought by a
/// merge key; the trigger with an empty map, accepted, and with inputs;
/// the build job on a runner of its own and on another hosted label; and a
/// step's `env` and the workflow's given as no map.
///
/// Expected behavior:
/// - each text that a pair replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it: the
///   trigger alone as a string or as a list gives none, and a workflow that
///   does not parse gives that it does not read.
#[test]
fn each_way_in_for_a_credential_and_each_plain_spelling_of_an_upload_is_found() {
    for (old, new, expected) in FAULTS {
        let planted = WORKFLOW.replacen(old, new, 1);
        let mut found = reaching(&planted, &parse(&planted));
        found.sort();
        let mut expected: Vec<String> = expected.iter().map(|line| (*line).to_owned()).collect();
        expected.sort();

        assert_eq!(WORKFLOW.matches(old).count(), 1, "{old}");
        assert_eq!(found, expected, "{new}");
    }
}
