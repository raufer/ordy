// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each way in for a credential, planted in a copy of the release's
//! workflow: in another case or another form of YAML, through an escape, an
//! anchor or a context read whole, a key or a form of `with` that the lists
//! do not hold, and each is found by the allow-lists of `credentials.rs`;
//! and the two plain spellings of an upload that the tripwire finds.

use super::credentials::reaching;
use super::whole::WORKFLOW;
use crate::ci::shape::parse;

/// The variable that the guard's step reads the ref through.
const REF_ENV: &str = "          REF: ${{ github.ref }}\n";

/// The guard's step, by its first line.
const REF_STEP: &str = "      - name: Refuse every ref but main\n";

/// The time limit and the permissions of the job `notices`.
const NOTICES_PERMISSIONS: &str =
    "    timeout-minutes: 15\n    permissions:\n      contents: read\n";

/// The `env`, the outputs and the checkout of the job `notices`.
const NOTICES_HEAD: &str = "      TOOLS: cargo-about\n      TRIPLE: x86_64-unknown-linux-gnu\n    outputs:\n      artifact: ${{ steps.keep.outputs.artifact-id }}\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n";

/// The last line of the script that writes the notices.
const NOTICES_LINE: &str = "          grep -c . release-out/program/THIRD-PARTY-NOTICES.txt release-out/module/THIRD-PARTY-NOTICES.txt\n";

/// The workflow's one trigger, as committed.
const ON: &str = "on:\n  workflow_dispatch:\n";

/// Each fault: a text of the committed workflow, what it is replaced by,
/// and the sentences that the planted workflow gives.
const FAULTS: [(&str, &str, &[&str]); 52] = [
    (
        REF_ENV,
        "          REF: ${{ github.ref }}\n          TOOLS: \"dist zig\"\n",
        &["a step of `ref` sets `TOOLS` in its `env`"],
    ),
    (
        REF_ENV,
        "          REF: ${{ github.ref }}\n          TRIPLE: x86_64-unknown-linux-gnu\n",
        &["a step of `ref` sets `TRIPLE` in its `env`"],
    ),
    (
        "env:\n  CARGO_TERM_COLOR: never\n",
        "env:\n  CARGO_TERM_COLOR: never\n  TOOLS: dist\n",
        &["the workflow sets `TOOLS` in its `env`"],
    ),
    (
        REF_ENV,
        "          REF: ${{ github.ref }}\n          KEY: ${{ SECRETS.KEY }}\n",
        &[
            "a step of `ref` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ SECRETS.KEY }}`, which is none of the list",
        ],
    ),
    (
        REF_ENV,
        "          REF: ${{ github.ref }}\n          KEY: ${{ Secrets['KEY'] }}\n",
        &[
            "a step of `ref` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ Secrets['KEY'] }}`, which is none of the list",
        ],
    ),
    (
        REF_ENV,
        "          REF: ${{ github.ref }}\n          CTX: ${{ toJSON(github) }}\n",
        &[
            "a step of `ref` sets `CTX` in its `env`",
            "the workflow holds the expression `${{ toJSON(github) }}`, which is none of the list",
        ],
    ),
    (
        REF_ENV,
        "          REF: ${{ github.ref }}\n          T: ${{ github['token'] }}\n",
        &[
            "a step of `ref` sets `T` in its `env`",
            "the workflow holds the expression `${{ github['token'] }}`, which is none of the list",
        ],
    ),
    (
        REF_ENV,
        "          REF: ${{ github.ref }}\n          KEY: ${{ secrets.KEY }}\n",
        &[
            "a step of `ref` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        REF_ENV,
        "          REF: ${{ github.ref }}\n          KEY: \"\\x24{{ secrets.KEY }}\"\n",
        &[
            "a step of `ref` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        "env:\n  CARGO_TERM_COLOR: never\n",
        "env:\n  CARGO_TERM_COLOR: never\n  BASH_ENV: ./tools/publish.sh\n",
        &["the workflow sets `BASH_ENV` in its `env`"],
    ),
    (
        "      - name: Refuse every ref but main\n        env:\n",
        "      - name: Refuse every ref but main\n        shell: uv publish --dry-run {0}\n        env:\n",
        &["a step of `ref` states `shell`"],
    ),
    (
        REF_STEP,
        "      - uses: ./.github/actions/publish\n      - name: Refuse every ref but main\n",
        &["a step of `ref` uses \"./.github/actions/publish\", which is no action of the list"],
    ),
    (
        NOTICES_HEAD,
        "      TOOLS: cargo-about\n      TRIPLE: x86_64-unknown-linux-gnu\n    outputs:\n      artifact: ${{ steps.keep.outputs.artifact-id }}\n    steps:\n      - uses: actions/checkout@1111111111111111111111111111111111111111 # v7.0.1\n        with:\n          persist-credentials: false\n",
        &[
            "a step of `notices` uses \"actions/checkout@1111111111111111111111111111111111111111\", which is no action of the list",
        ],
    ),
    (
        NOTICES_HEAD,
        "      TOOLS: cargo-about\n      TRIPLE: x86_64-unknown-linux-gnu\n    outputs:\n      artifact: ${{ steps.keep.outputs.artifact-id }}\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: true\n",
        &[
            "a step of `notices` gives its action {\"persist-credentials\":true}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        NOTICES_HEAD,
        "      TOOLS: cargo-about\n      TRIPLE: x86_64-unknown-linux-gnu\n    outputs:\n      artifact: ${{ steps.keep.outputs.artifact-id }}\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n          token: x\n",
        &[
            "a step of `notices` gives its action {\"persist-credentials\":false,\"token\":\"x\"}, which is not the form of `with` that the list gives it",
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
    (ON, "on:\n  workflow_dispatch: {}\n", &[]),
    (
        ON,
        "on:\n  workflow_dispatch:\n    inputs:\n      x:\n        type: string\n",
        &[
            "the workflow starts on {\"workflow_dispatch\":{\"inputs\":{\"x\":{\"type\":\"string\"}}}}, and not by hand alone",
        ],
    ),
    (
        ON,
        "on:\n  workflow_dispatch:\n  push:\n    tags: [\"v*\"]\n",
        &[
            "the workflow starts on {\"workflow_dispatch\":null,\"push\":{\"tags\":[\"v*\"]}}, and not by hand alone",
        ],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n    Environment: release\n",
        &["the job `notices` states `Environment`"],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n    \"environment\": release\n",
        &["the job `notices` states `environment`"],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n      ID-TOKEN: write\n",
        &[
            "the job `notices` is granted {\"contents\":\"read\",\"ID-TOKEN\":\"write\"}, where it is granted `contents: read` alone",
        ],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n      id-token: write\n",
        &[
            "the job `notices` is granted {\"contents\":\"read\",\"id-token\":\"write\"}, where it is granted `contents: read` alone",
        ],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions: ${{ fromJSON(vars.P) }}\n",
        &[
            "the job `notices` is granted \"${{ fromJSON(vars.P) }}\", where it is granted `contents: read` alone",
            "the workflow holds the expression `${{ fromJSON(vars.P) }}`, which is none of the list",
        ],
    ),
    (
        "permissions: {}\n",
        "permissions: write-all\n",
        &["the workflow grants \"write-all\" at its top, where it grants nothing"],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions: &p\n      contents: read\n    environment: *p\n",
        &["the job `notices` states `environment`"],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n    secrets: inherit\n",
        &["the job `notices` states `secrets`"],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n    container: alpine\n",
        &["the job `notices` states `container`"],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n    services:\n      s:\n        image: x\n",
        &["the job `notices` states `services`"],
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
        NOTICES_HEAD,
        "      TOOLS: cargo-about\n      KEY: ${{ secrets.KEY }}\n      TRIPLE: x86_64-unknown-linux-gnu\n    outputs:\n      artifact: ${{ steps.keep.outputs.artifact-id }}\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n",
        &[
            "the job `notices` sets `KEY` in its `env`",
            "the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list",
        ],
    ),
    (
        NOTICES_HEAD,
        "      TOOLS: cargo-about\n      BASH_ENV: ./tools/publish.sh\n      TRIPLE: x86_64-unknown-linux-gnu\n    outputs:\n      artifact: ${{ steps.keep.outputs.artifact-id }}\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n",
        &["the job `notices` sets `BASH_ENV` in its `env`"],
    ),
    (
        NOTICES_HEAD,
        "      TOOLS: cargo-about\n      TRIPLE: x86_64-unknown-linux-gnu\n    outputs:\n      artifact: ${{ secrets.KEY }}\n    steps:\n      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          persist-credentials: false\n",
        &["the workflow holds the expression `${{ secrets.KEY }}`, which is none of the list"],
    ),
    (
        "        if: ${{ always() }}\n",
        "        if: secrets.KEY != ''\n",
        &[
            "a step of `installers` runs on the condition \"secrets.KEY != ''\", which is none of the list",
        ],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n    if: ${{ always() }}\n",
        &["the job `notices` states `if`"],
    ),
    (
        NOTICES_LINE,
        "          grep -c . release-out/program/THIRD-PARTY-NOTICES.txt release-out/module/THIRD-PARTY-NOTICES.txt\n          uv publish release-out/*\n",
        &["a script of `notices` holds `uv publish`"],
    ),
    (
        NOTICES_LINE,
        "          grep -c . release-out/program/THIRD-PARTY-NOTICES.txt release-out/module/THIRD-PARTY-NOTICES.txt\n          curl --upload-file x https://example.org/\n",
        &["a script of `notices` sends with `curl --upload-file`"],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n      id-token: write\n    permissions:\n      contents: read\n",
        &["the workflow does not read as a map"],
    ),
    (
        NOTICES_PERMISSIONS,
        "    timeout-minutes: 15\n    permissions:\n      contents: read\n    <<: {environment: release}\n",
        &["the job `notices` states `environment`"],
    ),
    (
        "  notices:\n    needs: ref\n    runs-on: ubuntu-latest\n",
        "  notices:\n    needs: ref\n    runs-on: [self-hosted, linux]\n",
        &[
            "the job `notices` runs on [\"self-hosted\",\"linux\"], which is no hosted runner of the list",
        ],
    ),
    (
        "  notices:\n    needs: ref\n    runs-on: ubuntu-latest\n",
        "  notices:\n    needs: ref\n    runs-on: ubuntu-24.04\n",
        &["the job `notices` runs on \"ubuntu-24.04\", which is no hosted runner of the list"],
    ),
    (
        "      - name: Refuse every ref but main\n        env:\n          REF: ${{ github.ref }}\n",
        "      - name: Refuse every ref but main\n        env: REF\n",
        &["a step of `ref` gives `env` as \"REF\", where it is a map"],
    ),
    (
        "env:\n  CARGO_TERM_COLOR: never\n  CARGO_INCREMENTAL: \"0\"\n",
        "env: [CARGO_TERM_COLOR]\n",
        &["the workflow gives `env` as [\"CARGO_TERM_COLOR\"], where it is a map"],
    ),
    (
        "  windows-arm:\n    needs: [ref, windows]\n    runs-on: windows-11-arm\n    timeout-minutes: 30\n    permissions:\n      contents: read\n    defaults:\n      run:\n        shell: bash\n",
        "  windows-arm:\n    needs: [ref, windows]\n    runs-on: windows-11-arm\n    timeout-minutes: 30\n    permissions:\n      contents: read\n    defaults:\n      run:\n        shell: pwsh\n",
        &[
            "the job `windows-arm` gives `defaults` as {\"run\":{\"shell\":\"pwsh\"}}, where it gives `{\"run\":{\"shell\":\"bash\"}}` alone",
        ],
    ),
    (
        "          name: notices\n          path: release-out\n          retention-days: 1\n",
        "          name: notices\n          path: release-out\n          retention-days: 2\n",
        &[
            "a step of `notices` gives its action {\"name\":\"notices\",\"path\":\"release-out\",\"retention-days\":2,\"if-no-files-found\":\"error\"}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        "          name: notices\n          path: release-out\n          retention-days: 1\n",
        "          name: notices\n          path: release-out\n          overwrite: true\n          retention-days: 1\n",
        &[
            "a step of `notices` gives its action {\"name\":\"notices\",\"path\":\"release-out\",\"overwrite\":true,\"retention-days\":1,\"if-no-files-found\":\"error\"}, which is not the form of `with` that the list gives it",
        ],
    ),
    (
        "      - name: Fetch what the Linux job built, by its id\n        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2\n        with:\n          artifact-ids: ${{ needs.linux.outputs.artifact }}\n          path: release-in/linux\n",
        "      - name: Fetch what the Linux job built, by its id\n        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2\n        with:\n          artifact-ids: ${{ needs.linux.outputs.artifact }}\n          path: release-in/linux\n          name: linux\n",
        &[
            "a step of `linux-arm` gives its action {\"artifact-ids\":\"${{ needs.linux.outputs.artifact }}\",\"path\":\"release-in/linux\",\"name\":\"linux\"}, which is not the form of `with` that the list gives it",
        ],
    ),
];

/// Each way in for a credential, and each plain spelling of an upload, is
/// found.
///
/// Scenario: in turn, one text of the committed workflow is replaced by
/// each pair of `FAULTS`: a secret read in upper, mixed and lower case, as
/// an index and through an escape of YAML; the run's context read whole and
/// its token as an index; `TOOLS` and `TRIPLE` in a step's `env` and
/// `TOOLS` in the workflow's, where a job's alone sets them; `BASH_ENV` in
/// the workflow's `env` and in a job's,
/// and a step's own `shell`; a local action, the checkout at another
/// commit, with its credentials kept and with a token given; a job that
/// calls another workflow; the trigger with `workflow_call` as a list and as
/// a map, with a push of a tag, with inputs, and alone as a string, a list
/// and an empty map; `environment` in another case, quoted, through an
/// anchor and through a merge key; an identity token in either case,
/// permissions given by an expression, given twice, and `write-all` at the
/// top; `secrets`, `container`, `services` and `if` on a job, a secret in a
/// job's `env` and in its outputs, `defaults` and `run-name` at the top, and
/// a job's `defaults` with another shell; a step's condition written bare;
/// a job on a runner of its own and on another hosted label; a step's `env`
/// and the workflow's given as no map; an artefact kept for two days, with a
/// key more, and fetched by its name; and the plain spellings `uv publish`
/// and `curl --upload-file`.
///
/// Expected behavior:
/// - each text that a pair replaces stands once in the committed workflow;
/// - each planted workflow gives exactly the sentences beside it: the
///   trigger alone as a string, a list or an empty map gives none, and a
///   workflow that does not parse gives that it does not read.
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
