// SPDX-License-Identifier: MIT OR Apache-2.0
//! `gh api`: a write to a path that merges, approves or dismisses, and a
//! query that names a mutation that does.

use super::on_topic;
use crate::hook::shell::Refusal;

/// A query that merges the pull request `PR_x`.
const MERGE: &str =
    "mutation { mergePullRequest(input: {pullRequestId: \\\"PR_x\\\"}) { clientMutationId } }";

/// The lines of `gh api` that merge a pull request, arm its merge or add
/// it to a merge queue.
pub(super) const MERGED: [&str; 30] = [
    "gh api -X PUT repos/o/r/pulls/41/merge",
    "gh api --method PUT /repos/o/r/pulls/41/merge -f merge_method=squash",
    "gh api repos/{owner}/{repo}/pulls/41/merge --method=put",
    "gh api -XPUT repos/o/r/pulls/41/merge",
    "gh api -iXPUT repos/o/r/pulls/41/merge",
    "gh api -X=PUT repos/o/r/pulls/41/merge",
    "gh api https://api.github.com/repos/o/r/pulls/41/merge -X PUT",
    "gh api 'repos/o/r/pulls/41/merge?note=1' -X PUT",
    "gh api repos/o/r/pulls/41/merge#top -X PUT",
    "gh api repos/o/r/pulls/41/merge/ -X PUT",
    "gh api REPOS/o/r/PULLS/41/MERGE -X PUT",
    "gh api repos/o/r/pulls/41/%6Derge -X PUT",
    "gh api repos/o/r/pulls/41/./files/../merge -X PUT",
    "gh api repos/o/r/pulls/41/files/%2e%2e/merge -X PUT",
    "gh api repos/o/r/pulls/41/merge.json -X PUT",
    "gh api repos/o/r/pulls/41/merge -f sha=0123abc",
    "gh api repos/o/r/pulls/41/merge -F sha=0123abc",
    "gh api repos/o/r/pulls/41/merge --raw-field sha=0123abc",
    "gh api repos/o/r/pulls/41/merge --field=sha=0123abc",
    "gh api repos/o/r/pulls/41/merge --input body.json",
    "gh api -X GET -X PUT repos/o/r/pulls/41/merge",
    "gh api -X PUT -X GET repos/o/r/pulls/41/merge",
    "gh api -X PUT --jq .merged repos/o/r/pulls/41/merge",
    "gh -X PUT api repos/o/r/pulls/41/merge",
    "gh api -X PUT repos/o/r/pulls/41/merge-async -f merge_action=merge_queue",
    "gh api graphql -f query='mutation { mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'",
    "gh api graphql -F id=PR_x --raw-field=query='mutation($id: ID!) { enablePullRequestAutoMerge(input: {pullRequestId: $id}) { clientMutationId } }'",
    "gh api graphql -f query='mutation{enqueuePullRequest(input:{pullRequestId:\"PR_x\"}){clientMutationId}}'",
    "gh api /graphql -f query='mutation { mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'",
    "gh api https://api.github.com/graphql -F query='mutation { mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'",
];

/// The lines of `gh api` that approve a pull request.
pub(super) const APPROVED: [&str; 8] = [
    "gh api repos/o/r/pulls/41/reviews -f event=APPROVE",
    "gh api repos/o/r/pulls/41/reviews -F event=approve -f body='reads well'",
    "gh api --method POST repos/o/r/pulls/41/reviews/77/events --raw-field event=APPROVE",
    "gh api repos/o/r/pulls/41/reviews --input - <<'EOF'\n{\"event\": \"APPROVE\", \"body\": \"reads well\"}\nEOF",
    "gh api repos/o/r/pulls/41/reviews -F event=@- <<< APPROVE",
    "gh api graphql -f query='mutation { addPullRequestReview(input: {pullRequestId: \"PR_x\", event: APPROVE}) { clientMutationId } }'",
    "gh api graphql -f how=APPROVE -f query='mutation($how: PullRequestReviewEvent!) { submitPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", event: $how}) { clientMutationId } }'",
    "gh api graphql -f query='mutation($how: PullRequestReviewEvent = APPROVE) { submitPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", event: $how}) { clientMutationId } }'",
];

/// The lines of `gh api` that dismiss a review.
pub(super) const DISMISSED: [&str; 3] = [
    "gh api -X PUT repos/o/r/pulls/41/reviews/77/dismissals -f message='read again'",
    "gh api repos/o/r/pulls/41/reviews/77/dismissals -f message='read again'",
    "gh api graphql -f query='mutation { dismissPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", message: \"read again\"}) { clientMutationId } }'",
];

/// A write to a path that merges a pull request, and a query that names a
/// mutation that merges, arms or queues one, are refused.
///
/// Scenario: the members are the 30 lines of `MERGED`. The path of the
/// merge with the method `PUT` given by each spelling of its option, alone
/// and in a cluster; the path with a slash before it, as a whole address,
/// with a query, a fragment and a slash after it, in capitals, with one
/// letter as an escape, with a step back written plainly and as escapes,
/// and with an ending after a `.`; with no method and a field by each of the four
/// options, or a body from a file; with two methods of which one is `GET`,
/// in both orders; with a value of another option before the path; with
/// the method before `api`; the path of the merge in the background; and
/// `graphql` with each of the three mutations, as a word, behind a slash
/// and as a whole address.
///
/// Expected behavior:
/// - each line is refused as a merge by hand.
#[test]
fn a_merge_by_the_api_is_refused() {
    for line in MERGED {
        assert_eq!(on_topic(line), Some(Refusal::MergedByHand), "{line}");
    }
}

/// A write to the reviews of a pull request with an approving event, and a
/// query that adds or submits an approving review, are refused.
///
/// Scenario: the members are the 8 lines of `APPROVED`: a review created
/// with the event `APPROVE` by `-f`, and in small letters by `-F`; a
/// pending review submitted with it; the event in JSON that a
/// here-document feeds, and as the one word that a here-string feeds; each of the two mutations with the event in the
/// query; and the second with the event as a variable's value on the line
/// and as a variable's default.
///
/// Expected behavior:
/// - each line is refused as an approval by hand.
#[test]
fn an_approval_by_the_api_is_refused() {
    for line in APPROVED {
        assert_eq!(on_topic(line), Some(Refusal::ApprovedByHand), "{line}");
    }
}

/// A write to the dismissals of a review, and a query that names the
/// mutation that dismisses one, are refused.
///
/// Scenario: the members are the 3 lines of `DISMISSED`: the path with
/// `PUT`, the path with a field and no method, and the mutation.
///
/// Expected behavior:
/// - each line is refused as a dismissal by hand.
#[test]
fn a_dismissal_by_the_api_is_refused() {
    for line in DISMISSED {
        assert_eq!(on_topic(line), Some(Refusal::DismissedByHand), "{line}");
    }
}

/// A query that the line holds in what it feeds `gh` is read as one in a
/// field is, and its strings are read where it is JSON.
///
/// Scenario: `gh api graphql --input -` fed a body of JSON by a
/// here-document whose query merges; the same with one letter of the
/// mutation's name written as an escape of JSON; a here-string whose query
/// adds a pull request to a merge queue; a here-document whose query
/// dismisses a review; one whose query submits a review, with `APPROVE`
/// among its variables; and a here-document that is the query itself and
/// no JSON, which the field `query=@-` reads from standard input.
///
/// Expected behavior:
/// - the first three are refused as a merge by hand;
/// - the fourth is refused as a dismissal, and the fifth as an approval;
/// - the sixth is refused as a merge by hand.
#[test]
fn a_query_that_the_line_feeds_is_read() {
    let fed = |body: &str| format!("gh api graphql --input - <<'EOF'\n{body}\nEOF");
    let escaped = MERGE.replace("mergeP", "merge\\u0050");

    assert_eq!(
        on_topic(&fed(&format!("{{\"query\": \"{MERGE}\"}}"))),
        Some(Refusal::MergedByHand)
    );
    assert_eq!(
        on_topic(&fed(&format!("{{\"query\": \"{escaped}\"}}"))),
        Some(Refusal::MergedByHand)
    );
    assert_eq!(
        on_topic(
            "gh api graphql --input - <<< '{\"query\": \"mutation { enqueuePullRequest(input: {}) { clientMutationId } }\"}'"
        ),
        Some(Refusal::MergedByHand)
    );
    assert_eq!(
        on_topic(&fed(
            "{\"query\": \"mutation { dismissPullRequestReview(input: {}) { clientMutationId } }\"}"
        )),
        Some(Refusal::DismissedByHand)
    );
    assert_eq!(
        on_topic(&fed(
            "{\"query\": \"mutation($how: PullRequestReviewEvent!) { submitPullRequestReview(input: {event: $how}) { clientMutationId } }\", \"variables\": {\"how\": \"APPROVE\"}}"
        )),
        Some(Refusal::ApprovedByHand)
    );
    assert_eq!(
        on_topic(
            "gh api graphql -F query=@- <<'EOF'\nmutation { enablePullRequestAutoMerge(input: {}) { clientMutationId } }\nEOF"
        ),
        Some(Refusal::MergedByHand)
    );
}

/// A read of the same paths, a write that neither merges, approves nor
/// dismisses, and a query that names none of the six mutations go ahead.
///
/// Scenario: the path of the merge with no method, and with `GET` and a
/// field, the method written with `=` and in small letters; the reviews
/// listed with `GET` and a field named `event`; a comment whose body is the
/// one word `approve`; a reply on a thread whose text holds `APPROVE`; a
/// query whose own name ends in a mutation's; the result of a merge in the background; the reviews of a pull
/// request read, and written with an event that comments or asks for
/// changes, one of them with the word `APPROVE` in its body; a review's
/// body changed, and a pending review deleted; the dismissals read; the
/// pull request's branch updated and its title changed; a comment whose
/// text holds the merge's path; a merge of two branches; a branch deleted
/// whose name ends in `merge`; then `graphql` with a query that only
/// reads, the two mutations that answer and resolve a thread, a review
/// that asks for changes, the two mutations that turn an armed merge off
/// and take a pull request off its queue, and a reply whose text, given as
/// a variable, names a mutation that merges.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn a_read_and_a_write_that_does_none_of_the_three_go_ahead() {
    for line in [
        "gh api repos/o/r/pulls/41/merge",
        "gh api -X GET repos/o/r/pulls/41/merge -f note=1",
        "gh api -X=GET repos/o/r/pulls/41/merge -f note=1",
        "gh api -X get repos/o/r/pulls/41/merge -f note=1",
        "gh api -X GET repos/o/r/pulls/41/reviews -f event=APPROVE",
        "gh api repos/o/r/pulls/41/reviews -f event=COMMENT -f body=approve",
        "gh api graphql -f query='mutation { addPullRequestReviewThreadReply(input: {pullRequestReviewThreadId: \"T_x\", body: \"I APPROVE of the fix\"}) { comment { id } } }'",
        "gh api graphql -f query='query premergePullRequest { viewer { login } }'",
        "gh api repos/o/r/pulls/41/merge-async/0f1e2d3c",
        "gh api repos/o/r/pulls/41/reviews",
        "gh api repos/o/r/pulls/41/reviews --paginate --jq '.[].state'",
        "gh api repos/o/r/pulls/41/reviews -f event=REQUEST_CHANGES -f body='the test cannot fail'",
        "gh api repos/o/r/pulls/41/reviews -f event=COMMENT -f body='I would not APPROVE this'",
        "gh api repos/o/r/pulls/41/reviews/77/events -f event=COMMENT",
        "gh api -X PUT repos/o/r/pulls/41/reviews/77 -f body='said again'",
        "gh api -X DELETE repos/o/r/pulls/41/reviews/77",
        "gh api repos/o/r/pulls/41/reviews/77/dismissals",
        "gh api -X PUT repos/o/r/pulls/41/update-branch",
        "gh api -X PATCH repos/o/r/pulls/41 -f title='fix(hooks): one reader'",
        "gh api repos/o/r/issues/41/comments -f body='see repos/o/r/pulls/41/merge'",
        "gh api -X POST repos/o/r/merges -f base=topic -f head=main",
        "gh api -X DELETE repos/o/r/git/refs/heads/topic/merge",
        "gh api graphql -f query='query { viewer { login databaseId } }'",
        "gh api graphql -f query='mutation($t:ID!, $b:String!) { addPullRequestReviewThreadReply(input:{pullRequestReviewThreadId:$t, body:$b}) { comment { id } } }' -f t=T_x -F b=@reply.md",
        "gh api graphql -f query='mutation($t:ID!) { resolveReviewThread(input:{threadId:$t}) { thread { isResolved } } }' -f t=T_x",
        "gh api graphql -f query='mutation { addPullRequestReview(input: {pullRequestId: \"PR_x\", event: REQUEST_CHANGES, body: \"the test cannot fail\"}) { clientMutationId } }'",
        "gh api graphql -f query='mutation { disablePullRequestAutoMerge(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'",
        "gh api graphql -f query='mutation { dequeuePullRequest(input: {id: \"PR_x\"}) { clientMutationId } }'",
        "gh api graphql -f t=T_x -f b='the guard names mergePullRequest' -f query='mutation($t:ID!, $b:String!) { addPullRequestReviewThreadReply(input:{pullRequestReviewThreadId:$t, body:$b}) { comment { id } } }'",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// What `gh` takes from a file or from another command is not read, and
/// neither is a review whose event the line does not give.
///
/// Scenario: `graphql` with its query in a file, and with a body in a file;
/// a body piped from `printf` whose text merges; a review written from a
/// file of JSON; and a review created with no event, which is pending.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn what_gh_takes_from_a_file_or_a_pipe_is_not_read() {
    for line in [
        "gh api graphql -F query=@merge.graphql",
        "gh api graphql --input body.json",
        "printf '%s' '{\"query\": \"mutation { mergePullRequest(input: {}) { clientMutationId } }\"}' | gh api graphql --input -",
        "gh api repos/o/r/pulls/41/reviews --input review.json",
        "gh api repos/o/r/pulls/41/reviews -f body='a note' -f commit_id=0123abc",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}
