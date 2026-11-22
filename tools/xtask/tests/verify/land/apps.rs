// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head's check suites are asked of the check's own app alone, filtered
//! on GitHub's side: a suite of another app, whose node GitHub refuses the
//! repository's own app where that app's organisation keeps an IP allow
//! list, is never read.

use xtask::finding::Exit;

use super::{MESSAGE, answering, assert_edited, assert_may_land};
use crate::fake::{Answer, run};

/// What `gh` answered when it was asked for every suite of a head, run as
/// the repository's own app.
const ALLOW_LIST: &str = include_str!("../cases/land/allow-list.txt");

/// What a question of every suite of the head holds, and no question of
/// one app's suites does.
const UNFILTERED: &str = "checkSuites(first:100){nodes";

/// Returns what `gh` printed and how it exited for the question of every
/// suite, from [`ALLOW_LIST`]; holds that the recording asked for every
/// suite and was refused for an IP allow list.
fn assert_refusal_recorded() -> Answer {
    let asked = ALLOW_LIST
        .split_once("\n=== gh api graphql")
        .map_or_default(|(_, asked)| asked);
    let (asked, stderr) = asked
        .split_once("\n=== standard error\n")
        .unwrap_or_default();
    let (line, stdout) = asked.split_once('\n').unwrap_or_default();
    assert!(line.contains(UNFILTERED));
    assert!(stderr.contains("IP allow list"));
    Answer::Exits(1, format!("{stdout}\n"), stderr.to_owned())
}

/// The check's suites are asked of its app alone, so that another app's
/// refusal is never met, and `ci-ok` is judged on what the app reports.
///
/// Scenario: on a machine whose `gh` answers any question of every suite
/// of a head as it answered the repository's own app, exit 1 for the suite
/// of an app whose organisation keeps an IP allow list, `land --check 83`
/// runs over the pull request that may land; then, as it was, with its
/// run of `ci-ok` made `FAILURE`.
///
/// Expected behavior:
/// - the recorded question asked for every suite, and was refused;
/// - each text that the scenario changes stands once in the recorded answers;
/// - the first exits clean, with the message that the pull request lands
///   with; the second exits with findings, its one finding that `ci-ok`
///   ended `FAILURE`;
/// - in each, the one question of the head's checks asks for the suites of
///   the app `15368` alone, and no question asks for every suite.
#[test]
fn the_check_s_suites_are_asked_of_its_app_alone_and_another_app_s_refusal_is_never_met() {
    let refused = assert_refusal_recorded();
    let green = answering(&assert_may_land()).answering(UNFILTERED, refused.clone());
    let failed = answering(&assert_edited(
        &assert_may_land(),
        "\"conclusion\":\"SUCCESS\"",
        "\"conclusion\":\"FAILURE\"",
    ))
    .answering(UNFILTERED, refused);

    let first = run("land --check 83", &green);
    let second = run("land --check 83", &failed);

    assert_eq!(first.exit, Exit::Clean);
    assert_eq!(first.out, MESSAGE);
    assert_eq!(second.exit, Exit::Findings);
    assert_eq!(
        second.out,
        [
            "[land] pull/83:1: The check `ci-ok` on the head `afe4349ab4` ended `FAILURE`, and only `SUCCESS` lands. — fix: Read the run's log, mend what it reports, and push: `land` judges the head that follows."
        ]
    );
    for fake in [&green, &failed] {
        let asked = fake.lines("checkSuites(");
        assert_eq!(asked.len(), 1);
        assert!(asked[0].contains("checkSuites(first:100,filterBy:{appId:$app})"));
        assert!(asked[0].ends_with("-f check=ci-ok -F app=15368"));
        assert_eq!(fake.lines(UNFILTERED), Vec::<String>::new());
    }
}
