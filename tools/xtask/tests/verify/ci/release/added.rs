// SPDX-License-Identifier: MIT OR Apache-2.0
//! The step of the job `publish` that refuses a commit that did not add the
//! release entry of its version. A start by hand runs on a branch, and so
//! builds the newest commit of `main`; the entry and `CHANGELOG.md` say
//! what changed up to the commit that added the entry. So an alpha is
//! published from that commit alone: this file runs the step, as the
//! committed workflow holds it, in checkouts of a tree of three commits,
//! each fetched two commits deep as the job's checkout fetches it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::whole::script_of_publish;

/// The step of the job `publish` that refuses the commit.
const STEP: &str = "Refuse a commit that did not add the release entry of its version";

/// What the step's refusal says to do instead.
const WAY: &str = "start the release from main right after the pull request that prepared the alpha lands, while that commit is the newest; where another has landed since, prepare the next alpha with cargo xtask release --alpha, and publish it once it lands";

/// Returns whether `git`, run in `folder` with `words` and with no
/// configuration of the machine or of its user, ended well.
fn git(folder: &Path, words: &[&str]) -> bool {
    Command::new("git")
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args([
            "-c",
            "user.name=release",
            "-c",
            "user.email=release@example.invalid",
        ])
        .args(words)
        .output()
        .is_ok_and(|output| output.status.success())
}

/// Makes, under `root`, the tree `tree` of three commits on three
/// branches: `before`, which holds no entry; `added`, which adds
/// `releases/0.1.0-alpha.1.toml`; and `later`, which changes another file.
fn three_commits(root: &Path) -> PathBuf {
    let tree = root.join("tree");
    let written = |name: &str, text: &str| {
        let file = tree.join(name);
        file.parent()
            .is_some_and(|parent| fs::create_dir_all(parent).is_ok())
            && fs::write(file, text).is_ok()
    };
    assert!(fs::create_dir_all(&tree).is_ok());
    assert!(git(&tree, &["init", "--quiet", "--initial-branch=before"]));
    assert!(written("README.md", "ordy\n"));
    assert!(git(&tree, &["add", "."]));
    assert!(git(&tree, &["commit", "--quiet", "--message", "before"]));
    assert!(git(&tree, &["switch", "--quiet", "--create", "added"]));
    assert!(written(
        "releases/0.1.0-alpha.1.toml",
        "version = \"0.1.0-alpha.1\"\n"
    ));
    assert!(git(&tree, &["add", "."]));
    assert!(git(&tree, &["commit", "--quiet", "--message", "added"]));
    assert!(git(&tree, &["switch", "--quiet", "--create", "later"]));
    assert!(written("README.md", "ordy, later\n"));
    assert!(git(
        &tree,
        &["commit", "--quiet", "--all", "--message", "later"]
    ));
    tree
}

/// Returns how the step ended and what it printed, run as the workflow runs
/// it, under bash, in a checkout of the branch `branch` of `tree`, fetched
/// `depth` commits deep, for a run at the version `version`.
fn step(root: &Path, tree: &Path, branch: &str, depth: &str, version: &str) -> (bool, String) {
    let checkout = root.join(format!("{branch}-{depth}-{version}"));
    let temp = root.join(format!("{branch}-{depth}-{version}-temp"));
    let source = format!("file://{}", tree.display());
    let target = checkout.display().to_string();
    assert!(git(
        root,
        &[
            "clone", "--quiet", "--depth", depth, "--branch", branch, &source, &target
        ]
    ));
    assert!(fs::create_dir_all(&temp).is_ok());
    assert!(fs::write(temp.join("version"), format!("{version}\n")).is_ok());
    Command::new("bash")
        .args(["--noprofile", "--norc", "-eo", "pipefail", "-c"])
        .arg(script_of_publish(STEP))
        .current_dir(&checkout)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("RUNNER_TEMP", &temp)
        .output()
        .map_or_else(
            |_| (false, "bash did not start".to_owned()),
            |output| {
                (
                    output.status.success(),
                    String::from_utf8_lossy(&output.stdout).into_owned(),
                )
            },
        )
}

/// An alpha is published from the commit that added its release entry, and
/// from no other.
///
/// Scenario: a tree of three commits, `before` with no entry, `added`,
/// which adds the entry of `0.1.0-alpha.1`, and `later`, which changes
/// another file. The step runs in a checkout two commits deep of `added`;
/// of `later`; of `later`, for a run at `0.1.0-alpha.2`; and in a checkout
/// of `added` one commit deep.
///
/// Expected behavior:
/// - `added` passes, and the step says that the commit added the entry;
/// - `later` is refused: the entry was added before it, and the step says
///   what to do instead, to start the release right after the alpha's pull
///   request lands or to prepare the next alpha;
/// - at `0.1.0-alpha.2`, `later` is refused: it holds no entry of it;
/// - the checkout one commit deep is refused: it holds no parent, so it
///   cannot tell whether the commit added the entry.
#[test]
fn an_alpha_is_published_from_the_commit_that_added_its_entry_alone() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("release-added");
    let _ = fs::remove_dir_all(&root);
    assert!(fs::create_dir_all(&root).is_ok());
    let tree = three_commits(&root);
    let entry = "releases/0.1.0-alpha.1.toml";

    assert_eq!(
        step(&root, &tree, "added", "2", "0.1.0-alpha.1"),
        (true, format!("The run's commit added {entry}.\n"))
    );
    assert_eq!(
        step(&root, &tree, "later", "2", "0.1.0-alpha.1"),
        (
            false,
            format!(
                "::error title=release::{entry} was added before the run's commit, so the entry and CHANGELOG.md would not say all that the commit holds: {WAY}\n"
            )
        )
    );
    assert_eq!(
        step(&root, &tree, "later", "2", "0.1.0-alpha.2"),
        (
            false,
            format!(
                "::error title=release::the run's commit holds no releases/0.1.0-alpha.2.toml, which cargo xtask release --alpha writes: {WAY}\n"
            )
        )
    );
    assert_eq!(
        step(&root, &tree, "added", "1", "0.1.0-alpha.1"),
        (
            false,
            format!(
                "::error title=release::the checkout holds no parent of the run's commit, so it cannot tell whether that commit added {entry}: the checkout fetches two commits\n"
            )
        )
    );
}
