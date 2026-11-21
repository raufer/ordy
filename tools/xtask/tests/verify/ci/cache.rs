// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cache that `main` alone writes, and the artefact that carries the
//! tool to `ci-ok`: each way of loosening either, planted in a copy of the
//! committed workflow.

use super::shape::assert_each_is_found;

/// The step that saves the cache.
const SAVE: &str = "      - name: Keep the build for later runs\n        if: ${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.cache.outputs.cache-hit != 'true' }}\n        uses: actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0\n        with:\n          path: |\n            ~/.cargo/registry/index\n            ~/.cargo/registry/cache\n            target\n          key: build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}\n";

/// `main` alone writes the cache, under the one key.
///
/// Scenario: in turn, the step that saves the cache loses its condition,
/// runs always, and runs on any push; it uses the action that also saves at
/// the job's end; its key leaves out the lock file; and it falls back on
/// another key.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - each is found: a save on another condition by its condition, the
///   action that does both by what it does and by the condition it keeps,
///   a key by what it lacks, and a fallback by what it lets a run read.
#[test]
fn main_alone_writes_the_cache_under_the_one_key() {
    let condition = "        if: ${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.cache.outputs.cache-hit != 'true' }}\n        uses: actions/cache/save@";
    let key = "          key: build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}\n";
    assert_each_is_found(&[
        (
            condition,
            "        uses: actions/cache/save@",
            &["A step of `verify` runs on the condition `none`."],
        ),
        (
            condition,
            "        if: ${{ always() }}\n        uses: actions/cache/save@",
            &["A step of `verify` runs on the condition `${{ always() }}`."],
        ),
        (
            condition,
            "        if: ${{ github.event_name == 'push' }}\n        uses: actions/cache/save@",
            &["A step of `verify` runs on the condition `${{ github.event_name == 'push' }}`."],
        ),
        (
            "        uses: actions/cache/save@",
            "        uses: actions/cache@",
            &[
                "A step of `verify` runs on the condition `${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.cache.outputs.cache-hit != 'true' }}`.",
                "The job `verify` uses the action that restores the cache and saves it at the job's end, on any run.",
            ],
        ),
        (
            SAVE,
            &SAVE.replace(
                key,
                "          key: build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml') }}\n",
            ),
            &[
                "A cache of `verify` is not keyed by the runner's system, the toolchain file and the lock file.",
            ],
        ),
        (
            SAVE,
            &format!("{SAVE}          restore-keys: build-\n"),
            &[
                "A cache of `verify` falls back on another key, so a run can read a build made for another lock file.",
            ],
        ),
    ]);
}

/// The tool that judges is the one that `plan` built: kept for a day, and
/// fetched by its id alone.
///
/// Scenario: in turn, the artefact is kept for ninety days, and for no
/// stated time; it is fetched with no id, by its id and a name, and by its
/// id and a pattern.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - each is one finding, which names the job.
#[test]
fn the_tool_that_judges_is_kept_a_day_and_fetched_by_its_id_alone() {
    let kept = "The job `plan` keeps an artefact for longer than one day.";
    let ids = "          artifact-ids: ${{ needs.plan.outputs.artifact }}\n";
    let named =
        "The job `ci-ok` fetches an artefact by name, which a job of the run could have written.";
    assert_each_is_found(&[
        (
            "          retention-days: 1\n",
            "          retention-days: 90\n",
            &[kept],
        ),
        ("          retention-days: 1\n", "", &[kept]),
        (ids, "", &[named]),
        (
            ids,
            "          artifact-ids: ${{ needs.plan.outputs.artifact }}\n          name: xtask\n",
            &[named],
        ),
        (
            ids,
            "          artifact-ids: ${{ needs.plan.outputs.artifact }}\n          pattern: x*\n",
            &[named],
        ),
    ]);
}
