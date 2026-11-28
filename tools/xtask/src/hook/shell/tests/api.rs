// SPDX-License-Identifier: MIT OR Apache-2.0
//! `gh api`: a write to a path that merges, approves or dismisses, a query
//! that names a mutation that does, and a call that the guard cannot read.

use super::on_topic;
use crate::hook::shell::Refusal;

/// A body of JSON whose query merges the pull request `PR_x`.
const MERGING: &str = "{\"query\": \"mutation { mergePullRequest(input: {pullRequestId: \\\"PR_x\\\"}) { clientMutationId } }\"}";

/// The lines of `gh api` that merge a pull request, arm its merge or add
/// it to a merge queue.
pub(super) const MERGED: [&str; 37] = [
    "gh api -X PUT repos/o/r/pulls/41/{owner}",
    "gh api -X PUT repos/o/r/pulls/41/{repo}",
    "gh api graphql -f query='mutation { addComment(input: {subjectId: \"PR_x\", body: \"a text left open\n}) { clientMutationId } enqueuePullRequest(input: {}) { clientMutationId } }'",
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
    "gh api -X PUT repos/{owner}/{repo}/pulls/41/{branch}",
    "gh api -X PUT 'repos/{owner}/{repo}/{branch}/41/mer{branch}'",
    "gh api repos/o/r/pulls/41/merge -f sha=0123abc",
    "gh api repos/o/r/pulls/41/merge -F sha=0123abc",
    "gh api repos/o/r/pulls/41/merge --raw-field sha=0123abc",
    "gh api repos/o/r/pulls/41/merge --field=sha=0123abc",
    "gh api repos/o/r/pulls/41/merge --input body.json",
    "gh api -X GET -X PUT repos/o/r/pulls/41/merge",
    "gh api -X PUT -X GET repos/o/r/pulls/41/merge",
    "gh api -X PUT --jq .merged repos/o/r/pulls/41/merge",
    "gh api -H -XGET -q -XGET -X PUT repos/o/r/pulls/41/merge",
    "gh -X PUT api repos/o/r/pulls/41/merge",
    "gh api -X PUT repos/o/r/pulls/41/merge-async -f merge_action=merge_queue",
    "gh api graphql -f query='mutation { mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'",
    "gh api graphql -F id=PR_x --raw-field=query='mutation($id: ID!) { enablePullRequestAutoMerge(input: {pullRequestId: $id}) { clientMutationId } }'",
    "gh api graphql -f query='mutation{enqueuePullRequest(input:{pullRequestId:\"PR_x\"}){clientMutationId}}'",
    "gh api /graphql -f query='mutation { mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'",
    "gh api https://api.github.com/graphql -F query='mutation { mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'",
    "gh api graphql -f query='mutation { # the reply first\n addComment(input: {subjectId: \"PR_x\", body: \"a \\\" quote\"}) { clientMutationId } mergePullRequest(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'",
];

/// The lines of `gh api` that approve a pull request.
pub(super) const APPROVED: [&str; 10] = [
    "gh api repos/o/r/pulls/41/reviews -f event=APPROVE",
    "gh api repos/o/r/pulls/41/reviews -F event=approve -f body='reads well'",
    "gh api --method POST repos/o/r/pulls/41/reviews/77/events --raw-field event=APPROVE",
    "gh api repos/o/r/pulls/41/reviews --input - <<'EOF'\n{\"event\": \"APPROVE\", \"body\": \"reads well\"}\nEOF",
    "gh api repos/o/r/pulls/41/reviews -F event=@- <<< APPROVE",
    "gh api repos/o/r/pulls/41/reviews -F event=@- <<'EOF'\n  APPROVE\t\nEOF",
    "gh api repos/{owner}/{repo}/pulls/41/{branch}/77/events -f event=APPROVE",
    "gh api graphql -f query='mutation { addPullRequestReview(input: {pullRequestId: \"PR_x\", event: APPROVE}) { clientMutationId } }'",
    "gh api graphql -f how=APPROVE -f query='mutation($how: PullRequestReviewEvent!) { submitPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", event: $how}) { clientMutationId } }'",
    "gh api graphql -f query='mutation($how: PullRequestReviewEvent = APPROVE) { submitPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", event: $how}) { clientMutationId } }'",
];

/// The lines of `gh api` that dismiss a review.
pub(super) const DISMISSED: [&str; 5] = [
    "gh api -X PUT repos/o/r/pulls/41/reviews/77/dismissals -f message='read again'",
    "gh api repos/o/r/pulls/41/reviews/77/dismissals -f message='read again'",
    "gh api -X PUT repos/o/r/pulls/41/reviews/77/dismissals -f message='I APPROVE of this' -f event=APPROVE",
    "gh api graphql -f query='mutation { dismissPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", message: \"read again\"}) { clientMutationId } }'",
    "gh api graphql -f how=APPROVE -f query='mutation($how: PullRequestReviewEvent!) { dismissPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", message: \"over\"}) { clientMutationId } addPullRequestReview(input: {pullRequestId: \"PR_x\", event: $how}) { clientMutationId } }'",
];

/// The lines of `gh api` that are refused as unread, each with what the
/// guard cannot place or does not hold.
pub(super) const UNREAD: [(&str, Refusal); 17] = [
    ("gh api --frobnicate user", Refusal::UnreadOption),
    ("gh api user --jq", Refusal::UnreadOption),
    ("gh api --paginate=true user", Refusal::UnreadOption),
    ("gh api -iz user", Refusal::UnreadOption),
    ("gh api user repos/o/r/pulls/41", Refusal::UnreadWord),
    (
        "gh api -X PUT repos/o/r/pulls/41/merge repos/o/r/labels",
        Refusal::UnreadWord,
    ),
    ("gh api user ''", Refusal::UnreadWord),
    (
        "gh api graphql -F query=@merge.graphql",
        Refusal::UnreadBody,
    ),
    ("gh api graphql --input body.json", Refusal::UnreadBody),
    ("gh api graphql --input -", Refusal::UnreadBody),
    (
        "printf '%s' '{\"query\": \"mutation { mergePullRequest(input: {}) { clientMutationId } }\"}' | gh api graphql --input -",
        Refusal::UnreadBody,
    ),
    (
        "gh api graphql --input - <<'EOF'\n[{\"query\": \"query { viewer { login } }\"}]\nEOF",
        Refusal::UnreadBody,
    ),
    (
        "gh api graphql -f query='mutation($how: PullRequestReviewEvent!) { submitPullRequestReview(input: {pullRequestReviewId: \"PRR_x\", event: $how}) { clientMutationId } }' -F how=@how.txt",
        Refusal::UnreadBody,
    ),
    (
        "gh api repos/o/r/pulls/41/reviews --input review.json",
        Refusal::UnreadBody,
    ),
    (
        "gh api repos/o/r/pulls/41/reviews -F event=@event.txt",
        Refusal::UnreadBody,
    ),
    (
        "gh api repos/o/r/pulls/41/reviews -F event=@-",
        Refusal::UnreadBody,
    ),
    (
        "gh api repos/o/r/pulls/41/reviews --input - <<'EOF'\n[{\"event\": \"APPROVE\"}]\nEOF",
        Refusal::UnreadBody,
    ),
];

/// A write to a path that merges a pull request, and a query that names a
/// mutation that merges, arms or queues one, are refused.
///
/// Scenario: the members are the 37 lines of `MERGED`. The path of the
/// merge with the method `PUT` given by each spelling of its option, alone
/// and in a cluster; the path with a slash before it, as a whole address,
/// with a query, a fragment and a slash after it, in capitals, with one
/// letter as an escape, with a step back written plainly and as escapes,
/// with an ending after a `.`, and with each of the three placeholders as
/// its last part, one as a piece of it and one in the place of `pulls`; with no method and a field
/// by each of the four options, or a body from a file; with two methods of
/// which one is `GET`, in both orders; behind options that take a value,
/// one of whose values reads as a method; with the method before `api`;
/// the path of the merge in the background; `graphql` with each of the
/// three mutations, as a word, behind a slash and as a whole address; and
/// a mutation that stands after a comment and a string with an escaped
/// quote in it, and one that stands on the line after a string that its
/// own line leaves open.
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
/// Scenario: the members are the 10 lines of `APPROVED`: a review created
/// with the event `APPROVE` by `-f`, and in small letters by `-F`; a
/// pending review submitted with it; the event in JSON that a
/// here-document feeds; as the one word that a here-string feeds, and that
/// a here-document feeds with blanks, a tab and a line feed around it; the
/// path with a placeholder in the place of `reviews`; each of the two mutations
/// with the event in the query; and the second with the event as a
/// variable's value on the line and as a variable's default.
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
/// mutation that dismisses one, are refused as a dismissal, whatever else
/// they hold.
///
/// Scenario: the members are the 5 lines of `DISMISSED`: the path with
/// `PUT`; the path with a field and no method; the path with a text that
/// holds the approving word and a field `event` that is that word; the
/// mutation; and the mutation beside one that adds a review, with the
/// approving word as a variable's value.
///
/// Expected behavior:
/// - each line is refused as a dismissal by hand.
#[test]
fn a_dismissal_by_the_api_is_refused() {
    for line in DISMISSED {
        assert_eq!(on_topic(line), Some(Refusal::DismissedByHand), "{line}");
    }
}

/// A call of `gh api` that holds what the guard cannot place, or that takes
/// from elsewhere what could make it one of the three acts, is refused as
/// unread.
///
/// Scenario: the members are the 17 lines of `UNREAD`. An option that
/// `gh api` does not have, alone and in a cluster; one that takes a value
/// and has none; one that takes none and is given one. A second path,
/// beside a read and beside the path of a merge, and an empty word beside
/// a path. `graphql` with its query in a file, with its body in a file,
/// reading a body that the line does not feed, alone and behind a pipe,
/// fed a JSON list, and with a review's event as a variable read from a
/// file. A write to the reviews with its body in a file, with its event in
/// a file, with its event read from standard input and nothing fed, and
/// fed a JSON list.
///
/// Expected behavior:
/// - each line is refused, as holding an option that the guard cannot
///   place, a word where the command takes none, or a query or a body that
///   the line does not hold, as `UNREAD` says.
#[test]
fn a_call_of_the_api_that_the_guard_cannot_read_is_unread() {
    for (line, refusal) in UNREAD {
        assert_eq!(on_topic(line), Some(refusal), "{line}");
    }
}

/// A `gh api` that reads standard input is judged against what the line
/// feeds, wherever on the line that is fed.
///
/// Scenario: a body of JSON whose query merges, fed by a here-document to
/// the call itself; to a subshell around the call; to a group around it;
/// to a function that holds it, where the function is called; to a shell
/// whose `-c` script is the call; and to a shell that is given a script
/// file with the call as its arguments. Then the same body with one letter
/// of the mutation's name written as an escape of JSON; a here-string
/// whose query queues a merge; a here-document that is the query itself
/// and no JSON, which the field `query=@-` reads; a body whose query
/// submits a review, with `APPROVE` among its variables, one level down;
/// and a subshell around a write to the reviews, fed an approving event.
///
/// Expected behavior:
/// - each of the first nine is refused as a merge by hand;
/// - the tenth and the eleventh are refused as an approval by hand.
#[test]
fn a_call_that_reads_standard_input_is_judged_against_what_the_line_feeds() {
    let fed = |call: &str, body: &str| format!("{call} <<'EOF'\n{body}\nEOF");
    let escaped = MERGING.replace("mergeP", "merge\\u0050");
    let merged = [
        fed("gh api graphql --input -", MERGING),
        fed("(gh api graphql --input -)", MERGING),
        fed("{ gh api graphql --input -; }", MERGING),
        fed("post() { gh api graphql --input -; }; post", MERGING),
        fed("sh -c 'gh api graphql --input -'", MERGING),
        fed("sh act.sh gh api graphql --input -", MERGING),
        fed("gh api graphql --input -", &escaped),
        "gh api graphql --input - <<< '{\"query\": \"mutation { enqueuePullRequest(input: {}) { clientMutationId } }\"}'".to_owned(),
        fed(
            "gh api graphql -F query=@-",
            "mutation { enablePullRequestAutoMerge(input: {}) { clientMutationId } }",
        ),
    ];
    let approved = [
        fed(
            "gh api graphql --input -",
            "{\"query\": \"mutation($in: AddPullRequestReviewInput!) { addPullRequestReview(input: $in) { clientMutationId } }\", \"variables\": {\"in\": {\"pullRequestId\": \"PR_x\", \"event\": \"APPROVE\"}}}",
        ),
        "(gh api repos/o/r/pulls/41/reviews --input -) <<< '{\"event\": \"APPROVE\"}'".to_owned(),
    ];

    assert!(escaped.contains("\\u0050") && !escaped.contains("mergePullRequest"));
    for line in merged {
        assert_eq!(on_topic(&line), Some(Refusal::MergedByHand), "{line}");
    }
    for line in approved {
        assert_eq!(on_topic(&line), Some(Refusal::ApprovedByHand), "{line}");
    }
}

/// A query is read as a document: what stands in its strings, in its
/// comments and in a variable's value names no mutation and approves
/// nothing.
///
/// Scenario: a reply on a thread whose text, written in the query, names a
/// mutation that merges and the approving word; a review that comments,
/// whose text holds the approving word; a query that only reads, with a
/// comment that names a mutation that merges; a block string that names
/// one; a string that holds an escaped quote before the name; a reply
/// whose text is a variable on the line and names a mutation that
/// dismisses; a body of JSON whose variables name a mutation that merges
/// and hold the approving word in a sentence; a query whose own name only
/// ends in a mutation's; a block string over three lines whose text names
/// a mutation with no quote around it; a body of JSON whose query holds a
/// string that names one; and a block string that holds an escaped mark of
/// its own end before the name.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn what_stands_in_a_string_a_comment_or_a_variable_names_nothing() {
    for line in [
        "gh api graphql -f query='mutation { addPullRequestReviewThreadReply(input: {pullRequestReviewThreadId: \"T_x\", body: \"mergePullRequest is refused, and I do not APPROVE\"}) { comment { id } } }'",
        "gh api graphql -f query='mutation { addPullRequestReview(input: {pullRequestId: \"PR_x\", event: COMMENT, body: \"I would APPROVE; a person must\"}) { clientMutationId } }'",
        "gh api graphql -f query='query { # enqueuePullRequest is a mutation, and none is here\n viewer { login } }'",
        "gh api graphql -f query='mutation { addComment(input: {subjectId: \"PR_x\", body: \"\"\"\n the guard refuses \"mergePullRequest\"\n \"\"\"}) { clientMutationId } }'",
        "gh api graphql -f query='mutation { addComment(input: {subjectId: \"PR_x\", body: \"say \\\"dismissPullRequestReview\\\" aloud\"}) { clientMutationId } }'",
        "gh api graphql -f t=T_x -f b='the guard names dismissPullRequestReview' -f query='mutation($t:ID!, $b:String!) { addPullRequestReviewThreadReply(input:{pullRequestReviewThreadId:$t, body:$b}) { comment { id } } }'",
        "gh api graphql --input - <<'EOF'\n{\"query\": \"mutation($t:ID!, $b:String!) { addPullRequestReviewThreadReply(input:{pullRequestReviewThreadId:$t, body:$b}) { comment { id } } }\", \"variables\": {\"t\": \"T_x\", \"b\": \"mergePullRequest is refused; I do not APPROVE by hand\"}}\nEOF",
        "gh api graphql -f query='query premergePullRequest { viewer { login } }'",
        "gh api graphql -f query='mutation { addComment(input: {subjectId: \"PR_x\", body: \"\"\"\n enqueuePullRequest is what the guard refuses\n \"\"\"}) { clientMutationId } }'",
        "gh api graphql --input - <<'EOF'\n{\"query\": \"mutation { addComment(input: {subjectId: \\\"PR_x\\\", body: \\\"dismissPullRequestReview is refused\\\"}) { clientMutationId } }\"}\nEOF",
        "gh api graphql -f query='mutation { addComment(input: {subjectId: \"PR_x\", body: \"\"\"say \\\"\"\"mergePullRequest\\\"\"\" aloud\"\"\"}) { clientMutationId } }'",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// A read of the same paths, a write that does none of the three acts, and
/// a call that takes a body from elsewhere and cannot be one of them go
/// ahead.
///
/// Scenario: the path of the merge with no method, and with `GET` and a
/// field, the method written with `=` and in small letters; the reviews
/// listed with `GET` and a field named `event`; a comment whose body is the
/// one word `approve`; the result of a merge in the background; the
/// reviews of a pull request read, and written with an event that comments
/// or asks for changes, on the line and in JSON that the line feeds, with
/// an event that a raw field gives as `@` and a name, which is no file,
/// and with one that a here-string feeds; a
/// pending review created, its body changed, and a pending review deleted;
/// the dismissals read; a path that ends as the dismissals and the events
/// of a review do, under another thing than a pull request; the pull request's branch updated and its title
/// changed; a comment whose text holds the merge's path; a merge of two
/// branches; a branch deleted whose name ends in `merge`; a repository
/// that is named `graphql`, written from a file; paths with a placeholder
/// that lead to none of the three; a comment and a branch's protection
/// written from a file, and a comment from a pipe; then `graphql` with a
/// query that only reads, alone, with a variable from a file and fed as
/// JSON; the mutations that answer and resolve a thread, the first with
/// its text from a file; a review that asks for changes; and the two
/// mutations that turn an armed merge off and take a pull request off its
/// queue.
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
        "gh api repos/o/r/pulls/41/merge-async/0f1e2d3c",
        "gh api repos/o/r/pulls/41/reviews",
        "gh api repos/o/r/pulls/41/reviews --paginate --jq '.[].state'",
        "gh api repos/o/r/pulls/41/reviews -f event=REQUEST_CHANGES -f body='the test cannot fail'",
        "gh api repos/o/r/pulls/41/reviews -f event=COMMENT -f body='I would not APPROVE this'",
        "gh api repos/o/r/pulls/41/reviews --input - <<'EOF'\n{\"event\": \"COMMENT\", \"body\": \"I would not APPROVE this\"}\nEOF",
        "gh api repos/o/r/pulls/41/reviews/77/events -f event=COMMENT",
        "gh api repos/o/r/pulls/41/reviews -f event=@- -f body='the raw text of a field'",
        "gh api repos/o/r/pulls/41/reviews -f event=@notes.txt",
        "gh api repos/o/r/pulls/41/reviews -F event=@- <<< COMMENT",
        "gh api repos/o/r/pulls/41/reviews -f body='a note' -f commit_id=0123abc",
        "gh api -X PUT repos/o/r/pulls/41/reviews/77 -f body='said again'",
        "gh api -X DELETE repos/o/r/pulls/41/reviews/77",
        "gh api repos/o/r/pulls/41/reviews/77/dismissals",
        "gh api -X PUT repos/o/r/teams/41/reviews/77/dismissals -f message='not of a pull request'",
        "gh api repos/o/r/teams/41/reviews/77/events -f event=APPROVE",
        "gh api -X PUT repos/o/r/pulls/41/update-branch",
        "gh api -X PATCH repos/o/r/pulls/41 -f title='fix(hooks): one reader'",
        "gh api repos/o/r/issues/41/comments -f body='see repos/o/r/pulls/41/merge'",
        "gh api -X POST repos/o/r/merges -f base=topic -f head=main",
        "gh api -X DELETE repos/o/r/git/refs/heads/topic/merge",
        "gh api -X PATCH repos/o/graphql --input settings.json",
        "gh api repos/{owner}/{repo}/pulls/41/{branch}",
        "gh api -X PATCH repos/{owner}/{repo} -f description='one reader'",
        "gh api -X DELETE repos/{owner}/{repo}/git/refs/heads/{branch}",
        "gh api -X PUT repos/{owner}/{repo}/branches/{branch}/protection --input protection.json",
        "gh api repos/o/r/issues/41/comments --input comment.json",
        "cat comment.json | gh api repos/o/r/issues/41/comments --input -",
        "gh api graphql -f query='query { viewer { login databaseId } }'",
        "gh api graphql -f query='query($after: String) { viewer { repositories(first: 5, after: $after) { nodes { name } } } }' -F after=@cursor.txt",
        "gh api graphql --input - <<'EOF'\n{\"query\": \"query { viewer { login } }\"}\nEOF",
        "gh api graphql -f query='mutation($t:ID!, $b:String!) { addPullRequestReviewThreadReply(input:{pullRequestReviewThreadId:$t, body:$b}) { comment { id } } }' -f t=T_x -F b=@reply.md",
        "gh api graphql -f query='mutation($t:ID!) { resolveReviewThread(input:{threadId:$t}) { thread { isResolved } } }' -f t=T_x",
        "gh api graphql -f query='mutation { addPullRequestReview(input: {pullRequestId: \"PR_x\", event: REQUEST_CHANGES, body: \"the test cannot fail\"}) { clientMutationId } }'",
        "gh api graphql -f query='mutation { disablePullRequestAutoMerge(input: {pullRequestId: \"PR_x\"}) { clientMutationId } }'",
        "gh api graphql -f query='mutation { dequeuePullRequest(input: {id: \"PR_x\"}) { clientMutationId } }'",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// Every option that the manual of `gh api` gives is one that the guard
/// places, with a value where it takes one.
///
/// Scenario: the members are the eight options that take no value and the
/// seventeen that take one, written out here. Each of the first stands
/// before a read, and before a `PUT` to the path of a merge. Each of the
/// second stands before the word `--frobnicate`, which is then its value,
/// and a path that leads to none of the three acts.
///
/// Expected behavior:
/// - before a read, each option of the first kind lets the call go ahead;
/// - before the merge, the call is refused as a merge: the option took no
///   word of it;
/// - each option of the second kind takes the word as its value, and the
///   call goes ahead.
#[test]
fn every_option_of_the_api_is_placed_with_its_value() {
    let flags = [
        "-i",
        "--include",
        "--paginate",
        "--silent",
        "--slurp",
        "--verbose",
        "--help",
        "-h",
    ];
    let valued = [
        "--cache",
        "-F",
        "--field",
        "-H",
        "--header",
        "--hostname",
        "--input",
        "-q",
        "--jq",
        "-X",
        "--method",
        "-p",
        "--preview",
        "-f",
        "--raw-field",
        "-t",
        "--template",
    ];
    for flag in flags {
        let read = format!("gh api {flag} repos/o/r/pulls/41");
        assert_eq!(on_topic(&read), None, "{read}");
        let merge = format!("gh api {flag} -X PUT repos/o/r/pulls/41/merge");
        assert_eq!(on_topic(&merge), Some(Refusal::MergedByHand), "{merge}");
    }
    for option in valued {
        let line = format!("gh api {option} --frobnicate repos/o/r/pulls/41");
        assert_eq!(on_topic(&line), None, "{line}");
    }
}
