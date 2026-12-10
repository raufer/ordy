// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each way of naming a runner beside one plain label of the list, planted
//! in a copy of a committed workflow, and found though the workflow's
//! table, edited alike, would hold the copy whole.

use std::collections::BTreeSet;

use xtask::ci::WORKFLOWS;

use super::labels::{committed, off_the_list};
use crate::ci::text::read;
use crate::ci::workflow::flat;

/// One way of naming a runner beside the list, planted in one job of a
/// committed workflow.
struct Plant {
    /// The workflow's file, by its name.
    file: &'static str,
    /// The job whose runner the plant changes.
    job: &'static str,
    /// The text of the workflow that the plant replaces.
    old: &'static str,
    /// What replaces it.
    new: &'static str,
    /// The one sentence that the planted copy gives.
    found: &'static str,
}

/// The job `plan` of `ci.yml`, with its runner.
const PLAN: &str = "  plan:\n    runs-on: ubuntu-26.04\n";

/// The job `scan` of `ci.yml`, with its runner.
const SCAN: &str = "  scan:\n    runs-on: ubuntu-26.04\n";

/// The job `drift` of `rules.yml`, with its runner.
const DRIFT: &str = "  drift:\n    runs-on: ubuntu-26.04\n";

/// Each plant, by workflow: `ci.yml` and `rules.yml`, which no list of
/// credentials holds, before the benchmark and the release.
const PLANTED: [Plant; 13] = [
    Plant {
        file: "ci.yml",
        job: "scan",
        old: SCAN,
        new: "  scan:\n    strategy:\n      matrix:\n        os: [ubuntu-latest]\n    runs-on: ${{ matrix.os }}\n",
        found: "the job `scan` runs on \"${{ matrix.os }}\", which is no hosted runner of the list",
    },
    Plant {
        file: "ci.yml",
        job: "plan",
        old: PLAN,
        new: "  plan:\n    runs-on: ubuntu-slim\n",
        found: "the job `plan` runs on \"ubuntu-slim\", which is no hosted runner of the list",
    },
    Plant {
        file: "ci.yml",
        job: "scan",
        old: SCAN,
        new: "  scan:\n    runs-on: ${{ vars.RUNNER }}\n",
        found: "the job `scan` runs on \"${{ vars.RUNNER }}\", which is no hosted runner of the list",
    },
    Plant {
        file: "ci.yml",
        job: "plan",
        old: PLAN,
        new: "  plan:\n    runs-on: \"ubuntu-26.04 \"\n",
        found: "the job `plan` runs on \"ubuntu-26.04 \", which is no hosted runner of the list",
    },
    Plant {
        file: "ci.yml",
        job: "scan",
        old: SCAN,
        new: "  scan:\n    runs-on: [ubuntu-26.04]\n",
        found: "the job `scan` runs on [\"ubuntu-26.04\"], which is no hosted runner of the list",
    },
    Plant {
        file: "ci.yml",
        job: "verify",
        old: "' verify ') }}\n    runs-on: ubuntu-26.04\n",
        new: "' verify ') }}\n    runs-on: ubuntu-latest\n",
        found: "the job `verify` runs on \"ubuntu-latest\", which is no hosted runner of the list",
    },
    Plant {
        file: "rules.yml",
        job: "drift",
        old: DRIFT,
        new: "  drift:\n    runs-on: macos-latest-large\n",
        found: "the job `drift` runs on \"macos-latest-large\", which is no hosted runner of the list",
    },
    Plant {
        file: "rules.yml",
        job: "drift",
        old: DRIFT,
        new: "  drift:\n    runs-on: Ubuntu-26.04\n",
        found: "the job `drift` runs on \"Ubuntu-26.04\", which is no hosted runner of the list",
    },
    Plant {
        file: "rules.yml",
        job: "drift",
        old: DRIFT,
        new: "  drift:\n    runs-on:\n      group: hosted\n      labels: ubuntu-26.04\n",
        found: "the job `drift` runs on {\"group\":\"hosted\",\"labels\":\"ubuntu-26.04\"}, which is no hosted runner of the list",
    },
    Plant {
        file: "rules.yml",
        job: "drift",
        old: DRIFT,
        new: "  drift:\n",
        found: "the job `drift` runs on null, which is no hosted runner of the list",
    },
    Plant {
        file: "rules.yml",
        job: "other",
        old: "jobs:\n  drift:\n",
        new: "jobs:\n  other: ubuntu-26.04\n  drift:\n",
        found: "the job `other` is not a map",
    },
    Plant {
        file: "bench.yml",
        job: "parse",
        old: "  parse:\n    runs-on: ubuntu-24.04\n",
        new: "  parse:\n    runs-on: ubuntu-latest\n",
        found: "the job `parse` runs on \"ubuntu-latest\", which is no hosted runner of the list",
    },
    Plant {
        file: "release.yml",
        job: "windows",
        old: "  windows:\n    needs: [ref, notices]\n    runs-on: windows-2025\n",
        new: "  windows:\n    needs: [ref, notices]\n    runs-on: windows-latest\n",
        found: "the job `windows` runs on \"windows-latest\", which is no hosted runner of the list",
    },
];

/// Each way of naming a runner beside one plain label of the list is
/// found, though the plant changes no row of its workflow outside that
/// job's own keys, which the workflow's table, edited alike, would hold.
///
/// Scenario: in a workflow read from the disk, one job's runner is
/// replaced by each plant of `PLANTED`: in `ci.yml`, a matrix's value,
/// `ubuntu-slim`, a repository's variable, a label of the list with a
/// space after it, a list that holds a label of the list, and
/// `ubuntu-latest`; in `rules.yml`, `macos-latest-large`, a label of the
/// list in other case, a map that names a group of runners and a label of
/// the list, and no `runs-on` at all, and a job added that is a label and
/// no map; `ubuntu-latest` in `bench.yml`; and `windows-latest` in
/// `release.yml`.
///
/// Expected behavior:
/// - the text that each plant replaces stands once in its workflow;
/// - some row differs between the workflow and its planted copy, flattened
///   as the tables flatten them, and each row that differs is that job or
///   one of its own keys, outside its steps;
/// - the workflow gives no sentence, and its planted copy exactly the one
///   beside the plant.
#[test]
fn each_way_of_naming_a_runner_beside_a_plain_label_of_the_list_is_found() {
    let workflows = committed();
    for plant in &PLANTED {
        let file = format!("{WORKFLOWS}/{}", plant.file);
        let text = workflows
            .iter()
            .find(|(name, _)| name == plant.file)
            .map_or("", |(_, text)| {
                std::str::from_utf8(text).unwrap_or_default()
            });
        let planted = text.replacen(plant.old, plant.new, 1);
        let (before, after) = (
            read(&file, text).expect("the text is read"),
            read(&file, &planted).expect("the planted text is read"),
        );
        let (mut was, mut is) = (Vec::new(), Vec::new());
        flat("", &before, &mut was);
        flat("", &after, &mut is);
        let (was, is): (BTreeSet<_>, BTreeSet<_>) =
            (was.into_iter().collect(), is.into_iter().collect());
        let differ: Vec<&str> = was
            .symmetric_difference(&is)
            .map(|(key, _)| key.as_str())
            .collect();
        let own = |key: &str| {
            key.strip_prefix("jobs.")
                .and_then(|rest| rest.strip_prefix(plant.job))
                .is_some_and(|rest| {
                    rest.is_empty() || (rest.starts_with('.') && !rest.starts_with(".steps."))
                })
        };

        assert_eq!(
            text.matches(plant.old).count(),
            1,
            "{}: {}",
            plant.file,
            plant.old
        );
        assert!(!differ.is_empty(), "{}: no row differs", plant.file);
        assert!(
            differ.iter().all(|key| own(key)),
            "{}: {differ:?}",
            plant.file
        );
        assert_eq!(
            off_the_list(&file, text),
            Vec::<String>::new(),
            "{}",
            plant.file
        );
        assert_eq!(
            off_the_list(&file, &planted),
            [plant.found],
            "{}",
            plant.new
        );
    }
}
