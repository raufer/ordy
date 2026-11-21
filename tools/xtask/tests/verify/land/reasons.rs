// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each reason that holds a pull request, but the seventh (`owners.rs`), on
//! the recorded answers of pull request 83 made by hand into one that may
//! land ([`super::may_land`]), with the one answer that each test names
//! changed again.

use xtask::finding::Exit;

use super::{MESSAGE, OPEN_BEHIND, answering, edited, may_land};
use crate::fake::{Run, run};

/// Runs `land --check 83` over `case`.
fn checked(case: &str) -> Run {
    run("land --check 83", &answering(case))
}

/// What a finding of the third reason gives as its fix while the check has
/// not ended.
const WAIT: &str = "Wait for the workflow's run on the head to report `ci-ok`, then run `cargo xtask land --check 83` again: `land` waits for nothing.";

/// What a fix writes out as the form of a record line, as `REVIEW.md`
/// gives it.
const FORM: &str = "`- <first|follow-up> · <depth> · cap <n> · <lines changed> lines · head <commit> · <minutes> min · <n> findings: fixed <a>, declined <b>, deferred <c>`";

/// A draft, and a base other than `main`, are each a finding of the first
/// reason.
///
/// Scenario: the pull request that may land is made a draft, to merge into
/// `release`.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly two findings: the draft, with the
///   command that marks it ready, then the base, with the command that
///   changes it to `main`.
#[test]
fn a_draft_and_a_base_other_than_main_are_each_a_finding_of_the_first_reason() {
    let case = edited(&may_land(), "\"draft\":false", "\"draft\":true");
    let case = edited(&case, "\"base\":\"main\"", "\"base\":\"release\"");

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: The pull request is a draft. — fix: Mark it ready with `gh pr ready 83` once it is, and run `cargo xtask land --check 83` again.",
            "[land] pull/83:1: The pull request is to merge into `release`, and `land` lands on `main` alone. — fix: Change its base with `gh pr edit 83 --base main`, or leave it to whoever merges into `release`.",
        ]
    );
}

/// A list of commits that is cut short, or that ends at another commit than
/// the head, is a finding of the second reason.
///
/// Scenario: the pull request that may land is said to count 35 commits,
/// where GitHub lists 34; then, as it was, its list of commits is made to
/// end at `0123456789abcdef…` where its head is `afe4349ab4…`.
///
/// Expected behavior:
/// - the first exits with findings, with exactly one finding that names the
///   34 listed of the 35 commits and GitHub's limit;
/// - the second exits with findings, with exactly one finding that names
///   the head and the commit that the list ends at.
#[test]
fn a_list_of_commits_cut_short_or_ending_elsewhere_than_the_head_is_a_finding() {
    let cut = checked(&edited(&may_land(), "\"commits\":34", "\"commits\":35"));
    let moved = checked(&edited(
        &may_land(),
        "\"sha\":\"afe4349ab471263e3917b4183d11c3318c4db201\"",
        "\"sha\":\"0123456789abcdef0123456789abcdef01234567\"",
    ));

    assert_eq!(cut.exit, Exit::Findings);
    assert_eq!(
        cut.out,
        [
            "[land] pull/83:1: GitHub lists 34 of the 35 commits of the pull request, and the trailers of the rest cannot be read. — fix: Split the change into pull requests of fewer commits: GitHub lists 250 commits of a pull request at most."
        ]
    );
    assert_eq!(moved.exit, Exit::Findings);
    assert_eq!(
        moved.out,
        [
            "[land] pull/83:1: GitHub gives `afe4349ab4` as the head, and the list of the pull request's commits ends at `0123456789`: the head moved while it was read. — fix: Run `cargo xtask land --check 83` again once nothing is pushed to the branch."
        ]
    );
}

/// A check that only another app reports, or that no app reports, is a
/// finding of the third reason.
///
/// Scenario: the suite that holds the run of `ci-ok` is said to be of the
/// app `99` instead of `15368`, the app that `.github/rules.toml` names;
/// then, as it was, that suite is made to hold no run.
///
/// Expected behavior:
/// - each exits with findings, with exactly one finding;
/// - the first says that no `ci-ok` of the app `15368` is reported, and
///   that the app `99` reports one that does not count;
/// - the second says the first sentence alone;
/// - both tell the caller to wait for the run, since `land` waits for
///   nothing.
#[test]
fn a_check_that_only_another_app_or_no_app_reports_is_a_finding() {
    let other = checked(&edited(
        &may_land(),
        "{\"databaseId\":15368}",
        "{\"databaseId\":99}",
    ));
    let none = checked(&edited(
        &may_land(),
        "\"checkRuns\":{\"nodes\":[{\"databaseId\":136979210420,\"status\":\"COMPLETED\",\"conclusion\":\"SUCCESS\"}]}",
        "\"checkRuns\":{\"nodes\":[]}",
    ));

    assert_eq!(other.exit, Exit::Findings);
    assert_eq!(
        other.out,
        [format!(
            "[land] pull/83:1: No check `ci-ok` of the app `15368` is reported on the head `afe4349ab4`. The app(s) `99` report one, and their report does not count. — fix: {WAIT}"
        )]
    );
    assert_eq!(none.exit, Exit::Findings);
    assert_eq!(
        none.out,
        [format!(
            "[land] pull/83:1: No check `ci-ok` of the app `15368` is reported on the head `afe4349ab4`. — fix: {WAIT}"
        )]
    );
}

/// A check that has not ended, that failed, or that ended with no
/// conclusion is a finding of the third reason.
///
/// Scenario: the run of `ci-ok` on the head is made `IN_PROGRESS` with no
/// conclusion; then, as it was, `COMPLETED` and `FAILURE`; then
/// `COMPLETED` with no conclusion.
///
/// Expected behavior:
/// - each exits with findings, with exactly one finding;
/// - the first says the check has not ended and is `IN_PROGRESS`, and tells
///   the caller to wait;
/// - the second says it ended `FAILURE` and only `SUCCESS` lands, and tells
///   the caller to read the run's log;
/// - the third says it ended with no conclusion, with the same fix.
#[test]
fn a_check_that_has_not_ended_failed_or_has_no_conclusion_is_a_finding() {
    let ran = "\"status\":\"COMPLETED\",\"conclusion\":\"SUCCESS\"";
    let running = checked(&edited(
        &may_land(),
        ran,
        "\"status\":\"IN_PROGRESS\",\"conclusion\":null",
    ));
    let failed = checked(&edited(
        &may_land(),
        ran,
        "\"status\":\"COMPLETED\",\"conclusion\":\"FAILURE\"",
    ));
    let silent = checked(&edited(
        &may_land(),
        ran,
        "\"status\":\"COMPLETED\",\"conclusion\":null",
    ));

    let log = "— fix: Read the run's log, mend what it reports, and push: `land` judges the head that follows.";
    assert_eq!(running.exit, Exit::Findings);
    assert_eq!(
        running.out,
        [format!(
            "[land] pull/83:1: The check `ci-ok` on the head `afe4349ab4` has not ended: it is `IN_PROGRESS`. — fix: {WAIT}"
        )]
    );
    assert_eq!(failed.exit, Exit::Findings);
    assert_eq!(
        failed.out,
        [format!(
            "[land] pull/83:1: The check `ci-ok` on the head `afe4349ab4` ended `FAILURE`, and only `SUCCESS` lands. {log}"
        )]
    );
    assert_eq!(silent.exit, Exit::Findings);
    assert_eq!(
        silent.out,
        [format!(
            "[land] pull/83:1: The check `ci-ok` on the head `afe4349ab4` ended with no conclusion, and only `SUCCESS` lands. {log}"
        )]
    );
}

/// The latest run of the check decides, wherever GitHub lists it.
///
/// Scenario: the suite of the app `15368` is made to hold two runs of
/// `ci-ok`: first a later run, `136979210421`, that failed, then the
/// recorded one, `136979210420`, that succeeded; then, as it was, an
/// earlier run, `136979210419`, that failed, listed before the recorded
/// one.
///
/// Expected behavior:
/// - the first exits with findings, with exactly one finding that the check
///   ended `FAILURE`;
/// - the second exits clean, since its latest run succeeded.
#[test]
fn the_latest_run_of_the_check_decides_wherever_github_lists_it() {
    let recorded = "{\"databaseId\":136979210420,";
    let later = checked(&edited(
        &may_land(),
        recorded,
        &format!(
            "{{\"databaseId\":136979210421,\"status\":\"COMPLETED\",\"conclusion\":\"FAILURE\"}},{recorded}"
        ),
    ));
    let earlier = checked(&edited(
        &may_land(),
        recorded,
        &format!(
            "{{\"databaseId\":136979210419,\"status\":\"COMPLETED\",\"conclusion\":\"FAILURE\"}},{recorded}"
        ),
    ));

    assert_eq!(later.exit, Exit::Findings);
    assert_eq!(
        later.out,
        [
            "[land] pull/83:1: The check `ci-ok` on the head `afe4349ab4` ended `FAILURE`, and only `SUCCESS` lands. — fix: Read the run's log, mend what it reports, and push: `land` judges the head that follows."
        ]
    );
    assert_eq!(earlier.exit, Exit::Clean);
}

/// A record whose counts do not add up to its findings is a finding of the
/// fifth reason, one for each such line, in their order.
///
/// Scenario: in the description of the pull request that may land, the
/// first record line is made to answer 6 of its 7 findings, and the
/// follow-up's to answer 7 of its 6.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly two findings, the first record's with
///   its 7 counted and 6 answered, then the follow-up's with 6 counted and
///   7 answered, each quoting its line.
#[test]
fn a_record_whose_counts_do_not_add_up_to_its_findings_is_a_finding_for_each_line() {
    let case = edited(&may_land(), "fixed 7, declined 0", "fixed 6, declined 0");
    let case = edited(
        &case,
        "6 findings: fixed 6, declined 0",
        "6 findings: fixed 6, declined 1",
    );

    let run = checked(&case);

    let fix = "— fix: Give each finding its verdict, fixed, declined with its reason or deferred, as the skill `triaging-review` says, and write the counts that add up to the findings.";
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            format!(
                "[land] pull/83:1: The record `first · xhigh · cap 12 · 1434 lines · head 9f16a8886c · 24 min · 7 findings: fixed 6, declined 0, deferred 0` counts 7 finding(s) and answers 6. {fix}"
            ),
            format!(
                "[land] pull/83:1: The record `follow-up · xhigh · cap 12 · 2987 lines · head ee08f38cc3 · 29 min · 6 findings: fixed 6, declined 1, deferred 0` counts 6 finding(s) and answers 7. {fix}"
            ),
        ]
    );
}

/// A line that opens as a record and is not in the form, no record line,
/// and no section are each a finding of the fifth reason.
///
/// Scenario: in the description of the pull request that may land, the
/// first record says `24 minutes` for `24 min`; then, as it was, both
/// records open with `once` and `later` instead of `first` and
/// `follow-up`; then its heading `## Review` is made `## Reviews`.
///
/// Expected behavior:
/// - each exits with findings, with exactly one finding;
/// - the first quotes the line and gives the form whole;
/// - the second says that the section holds no record line;
/// - the third says that the description holds no section `## Review`.
#[test]
fn a_line_out_of_form_no_record_line_and_no_section_are_each_a_finding() {
    let out_of_form = checked(&edited(&may_land(), " · 24 min · ", " · 24 minutes · "));
    let unrecorded = edited(&may_land(), "- first · xhigh", "- once · xhigh");
    let unrecorded = checked(&edited(
        &unrecorded,
        "- follow-up · xhigh",
        "- later · xhigh",
    ));
    let unsectioned = checked(&edited(&may_land(), "## Review\\n", "## Reviews\\n"));

    assert_eq!(out_of_form.exit, Exit::Findings);
    assert_eq!(
        out_of_form.out,
        [format!(
            "[land] pull/83:1: The section `## Review` holds the line `first · xhigh · cap 12 · 1434 lines · head 9f16a8886c · 24 minutes · 7 findings: fixed 7, declined 0, deferred 0`, which opens as a record and is not in the form that `REVIEW.md` gives. — fix: Write it in that form: {FORM}."
        )]
    );
    assert_eq!(unrecorded.exit, Exit::Findings);
    assert_eq!(
        unrecorded.out,
        [format!(
            "[land] pull/83:1: The section `## Review` holds no record line in the form that `REVIEW.md` gives. — fix: Have the change reviewed against `REVIEW.md`, and add the line that the review leaves: {FORM}."
        )]
    );
    assert_eq!(unsectioned.exit, Exit::Findings);
    assert_eq!(
        unsectioned.out,
        [format!(
            "[land] pull/83:1: The description holds no section `## Review`. — fix: Add the section, with the line that each review left, in the form that `REVIEW.md` gives under \"The record a review leaves\": {FORM}."
        )]
    );
}

/// Unresolved review threads, counted over every page, are a finding of
/// the sixth reason.
///
/// Scenario: the threads of the pull request that may land are made two
/// pages: the first holds two unresolved threads and a resolved one, the
/// second one unresolved thread.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly one finding, which counts 3 unresolved
///   threads.
#[test]
fn unresolved_review_threads_counted_over_every_page_are_a_finding() {
    let page = |nodes: &str| {
        format!(
            "{{\"data\":{{\"repository\":{{\"pullRequest\":{{\"reviewThreads\":{{\"nodes\":[{nodes}],\"pageInfo\":{{\"hasNextPage\":false,\"endCursor\":null}}}}}}}}}}}}"
        )
    };
    let recorded = page("");
    let pages = format!(
        "{}\n{}",
        page("{\"isResolved\":false},{\"isResolved\":true},{\"isResolved\":false}"),
        page("{\"isResolved\":false}")
    );

    let run = checked(&edited(&may_land(), &recorded, &pages));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: 3 review thread(s) of the pull request are unresolved. — fix: Answer each thread and resolve it, as the skill `triaging-review` says, then run `cargo xtask land --check 83` again."
        ]
    );
}

/// A title that is no conventional one is a finding of the eighth reason.
///
/// Scenario: the title of the pull request that may land is made to open
/// `fix: ` with no scope.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly one finding, which quotes the title and
///   gives the command that retitles the pull request.
#[test]
fn a_title_that_is_no_conventional_one_is_a_finding() {
    let run = checked(&edited(
        &may_land(),
        "\"title\":\"fix(xtask): ",
        "\"title\":\"fix: ",
    ));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: The title `fix: a stop that leaves nothing behind, a call judged by its command, one lock for the program's build, and a guard that reads behind a subcommand of cargo` is not a conventional one, `type(scope): summary`. — fix: Retitle it with `gh pr edit 83 --title '<type>(<scope>): <summary>'`: the title becomes the squashed commit's subject."
        ]
    );
}

/// A description with no section `## Task`, or one that holds a comment
/// alone, is a finding of the ninth reason.
///
/// Scenario: the heading `## Task` of the pull request that may land is
/// made `## Tasks`; then, as it was, the text under it is made the
/// template's comment alone.
///
/// Expected behavior:
/// - each exits with findings, with exactly one finding;
/// - the first says that the description holds no section `## Task`;
/// - the second says that the section holds no text;
/// - both say that its text is the squashed commit's body, and tell the
///   caller what to write there.
#[test]
fn a_description_with_no_task_or_an_empty_one_is_a_finding() {
    let unsectioned = checked(&edited(&may_land(), "## Task\\n", "## Tasks\\n"));
    let empty = checked(&edited(
        &may_land(),
        MESSAGE[2],
        "<!-- What this change does and why. -->",
    ));

    let fix = "— fix: Write under `## Task` what holds on `main` once the change lands, and why, in the present tense, then run `cargo xtask land --check 83` again.";
    assert_eq!(unsectioned.exit, Exit::Findings);
    assert_eq!(
        unsectioned.out,
        [format!(
            "[land] pull/83:1: The description holds no section `## Task`, and its text is the squashed commit's body. {fix}"
        )]
    );
    assert_eq!(empty.exit, Exit::Findings);
    assert_eq!(
        empty.out,
        [format!(
            "[land] pull/83:1: The section `## Task` of the description holds no text, and its text is the squashed commit's body. {fix}"
        )]
    );
}

/// The reasons are found in their order, through the last.
///
/// Scenario: the recorded answers of pull request 83, which is behind
/// `main` and changes a held path, are made by hand to hold every other
/// reason too: a draft, to merge into `release`, its list of commits
/// ending elsewhere, `ci-ok` failed, a record that does not add up, an
/// unresolved thread, a title with no scope and no section `## Task`.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds ten findings, each holding the words of its
///   reason, in this order: the draft, the base, the head that moved, the
///   check that failed, `main`'s tip, the record, the threads, the held
///   path, the title, the task.
#[test]
fn the_reasons_are_found_in_their_order_through_the_last() {
    let case = edited(OPEN_BEHIND, "\"draft\":false", "\"draft\":true");
    let case = edited(&case, "\"base\":\"main\"", "\"base\":\"release\"");
    let case = edited(
        &case,
        "\"sha\":\"afe4349ab471263e3917b4183d11c3318c4db201\"",
        "\"sha\":\"0123456789abcdef0123456789abcdef01234567\"",
    );
    let case = edited(
        &case,
        "\"conclusion\":\"SUCCESS\"",
        "\"conclusion\":\"FAILURE\"",
    );
    let case = edited(&case, "fixed 7, declined 0", "fixed 6, declined 0");
    let case = edited(
        &case,
        "\"nodes\":[],\"pageInfo\"",
        "\"nodes\":[{\"isResolved\":false}],\"pageInfo\"",
    );
    let case = edited(&case, "\"title\":\"fix(xtask): ", "\"title\":\"fix: ");
    let case = edited(&case, "## Task\\n", "## Tasks\\n");

    let run = checked(&case);

    let words = [
        "The pull request is a draft.",
        "is to merge into `release`",
        "the head moved while it was read",
        "ended `FAILURE`",
        "does not hold `main`'s tip",
        "counts 7 finding(s) and answers 6",
        "1 review thread(s) of the pull request are unresolved",
        "changes the held path(s) `.claude/hooks/hook.sh`",
        "is not a conventional one",
        "holds no section `## Task`",
    ];
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out.len(), words.len());
    for (line, words) in run.out.iter().zip(words) {
        assert!(line.contains(words), "{line} holds no `{words}`");
    }
}
