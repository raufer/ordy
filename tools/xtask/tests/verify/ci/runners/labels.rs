// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one list of the labels that a job of any workflow runs on, and the
//! test that holds every job of every workflow under `.github/workflows/`
//! to it, read from the disk, since a workflow added later cannot be read at
//! build time.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value};
use xtask::ci::{LISTED, WORKFLOWS};

use crate::ci::credentials::unlisted;
use crate::ci::text::read;

/// The labels of GitHub's hosted runners that a job of any workflow runs
/// on, each given as one plain string and matched byte for byte: a runner
/// of the repository's own could hold what a hosted one does not, and an
/// expression, a list, a map, a matrix or a group of runners could name one
/// that no commit names. Each label names its system's release: none is a
/// label that GitHub moves to another release, such as `ubuntu-latest` or
/// `windows-latest`, or one that names no release, such as `ubuntu-slim`.
/// A label holds the release alone: GitHub still changes the tools on its
/// image, as it moves `windows-2025` and `windows-11-arm` to a later Visual
/// Studio with no change of label, and retires the label itself on its own
/// schedule.
pub(crate) const RUNNERS: [&str; 7] = [
    "ubuntu-26.04",
    "ubuntu-24.04",
    "ubuntu-24.04-arm",
    "macos-15",
    "macos-15-intel",
    "windows-2025",
    "windows-11-arm",
];

/// Every file of the folder `.github/workflows` of the tree that the tests
/// were built in, read from the disk: its name and its bytes, by name,
/// whatever they hold, so that its text is checked where it is read. A
/// folder that cannot be read gives no workflow, and a file that cannot be
/// read gives no bytes, so that a test that reads them finds the list of
/// workflows short or a workflow with no job.
pub(crate) fn committed() -> Vec<(String, Vec<u8>)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(WORKFLOWS);
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(&folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            let path = entry.path();
            let name = path
                .file_name()
                .map_or_default(|name| name.to_string_lossy().into_owned());
            let bytes = std::fs::read(&path).unwrap_or_default();
            (name, bytes)
        })
        .collect();
    files.sort();
    files
}

/// Returns a sentence for each job of the workflow `text`, at `file` from
/// the root, that does not run on one plain label of [`RUNNERS`], and for
/// each job that is not a map, once its text is read; the one sentence that
/// refuses its text where it is not; nothing for a workflow whose every job
/// runs on one.
pub(crate) fn off_the_list(file: &str, text: impl AsRef<[u8]>) -> Vec<String> {
    let document = match read(file, text) {
        Ok(document) => document,
        Err(refused) => return vec![refused],
    };
    document
        .get("jobs")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(id, job)| match job.as_object() {
            Some(job) => unlisted(id, job, &RUNNERS),
            None => Some(format!("the job `{id}` is not a map")),
        })
        .collect()
}

/// Every job of every workflow runs on one plain label of `RUNNERS`, so
/// that the release of the system under a run changes only with a commit,
/// and the zsh that `verify` installs stays at a version of that Ubuntu
/// release, though the tools on the image and the day that GitHub retires
/// the label stay GitHub's.
///
/// Scenario: every workflow of the folder `.github/workflows` of the tree
/// that this test was built in is read from the disk, its text checked and
/// parsed, and each job's `runs-on` is set beside the list.
///
/// Expected behavior:
/// - the workflows read are the tool's list, and each has a job;
/// - no workflow's text is refused;
/// - no job gives a sentence: each `runs-on` is one string, and one label
///   of the list, byte for byte;
/// - each label of the list is one that a job runs on, so that the list
///   holds no label that nothing uses.
#[test]
fn every_job_of_every_workflow_runs_on_one_plain_label_of_the_list() {
    let workflows = committed();
    let names: Vec<&str> = workflows.iter().map(|(name, _)| name.as_str()).collect();
    let mut used = BTreeSet::new();

    assert_eq!(names, LISTED);
    for (name, text) in &workflows {
        let file = format!("{WORKFLOWS}/{name}");
        let document = read(&file, text).unwrap_or_default();
        let jobs = document.get("jobs").and_then(Value::as_object);
        assert_eq!(off_the_list(&file, text), Vec::<String>::new(), "{name}");
        assert!(
            jobs.is_some_and(|jobs| !jobs.is_empty()),
            "`{name}` has no job"
        );
        used.extend(
            jobs.into_iter()
                .flat_map(Map::values)
                .filter_map(|job| job.get("runs-on").and_then(Value::as_str))
                .map(str::to_owned),
        );
    }
    let listed: BTreeSet<String> = RUNNERS.iter().map(|label| (*label).to_owned()).collect();
    assert_eq!(used, listed);
}
