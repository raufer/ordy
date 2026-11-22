// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `land` answers for a pull request, from what GitHub answered for it: each
//! reason that holds it, in the order of the part's table, or the head and
//! the message it lands with. It reads nothing and runs nothing.

use crate::finding::Finding;
use crate::known::branch::Trailer;
use crate::stages::quoted;

use super::answers::{Answers, Check, State, Suite};
use super::description;
use super::message::{Message, TASK};
use super::{OWN, held, review, title};

/// The way a check run ends that lets a pull request land, as GitHub
/// spells it.
const SUCCESS: &str = "SUCCESS";

/// The status of a check run that has ended, as GitHub spells it.
const COMPLETED: &str = "COMPLETED";

/// Names what `land` answers for a pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Nothing holds the pull request: it lands at `head`, with `message`.
    Lands {
        /// The head that was judged, which the merge names.
        head: String,
        /// The squashed commit's message.
        message: Message,
    },
    /// Each reason that holds it, in order.
    Held(Vec<Finding>),
}

/// Returns the answer for the pull request of `answers`, which would land
/// with `message`, whose trailers git's own parser reads as `read`. A pull
/// request that is not open is held by that alone.
#[must_use]
pub fn answer(answers: &Answers, message: &Message, read: &[Trailer]) -> Answer {
    let number = answers.number;
    let pull = &answers.pull;
    match pull.state {
        State::Open => {}
        State::Merged => {
            return Answer::Held(vec![held_by(
                number,
                "The pull request is merged already, and nothing lands twice.",
                "Name a pull request that is open: `gh pr list --state open` lists them.",
            )]);
        }
        State::Closed => {
            return Answer::Held(vec![held_by(
                number,
                "The pull request is closed, and a closed pull request does not land.",
                &format!(
                    "Reopen it with `gh pr reopen {number}` if it is to land, and run `cargo xtask land --check {number}` again."
                ),
            )]);
        }
    }
    let mut found = opened(answers);
    found.extend(headed(answers));
    found.extend(checked(answers, &answers.check));
    found.extend(based(answers));
    found.extend(review::findings(number, &pull.body));
    found.extend(threads(answers));
    found.extend(held::findings(answers));
    found.extend(title::findings(number, &pull.title));
    found.extend(tasked(answers));
    found.extend(read_back(answers, message, read));
    if found.is_empty() {
        Answer::Lands {
            head: pull.head.clone(),
            message: message.clone(),
        }
    } else {
        Answer::Held(found)
    }
}

/// Returns the finding of `land` for pull request `number`: what holds it,
/// and what to do.
#[must_use]
pub fn held_by(number: u64, what: &str, fix: &str) -> Finding {
    Finding::new(OWN, &format!("pull/{number}"), 1, what, fix)
}

/// Returns the first ten characters of a commit's id, as the findings name
/// it.
#[must_use]
pub fn short(sha: &str) -> String {
    sha.chars().take(10).collect()
}

/// The first reason, for a pull request that is open: a draft, and a base
/// other than `main`.
fn opened(answers: &Answers) -> Vec<Finding> {
    let number = answers.number;
    let mut found = Vec::new();
    if answers.pull.draft {
        found.push(held_by(
            number,
            "The pull request is a draft.",
            &format!(
                "Mark it ready with `gh pr ready {number}` once it is, and run `cargo xtask land --check {number}` again."
            ),
        ));
    }
    let base = &answers.pull.base;
    if base != "main" {
        found.push(held_by(
            number,
            &format!("The pull request is to merge into `{base}`, and `land` lands on `main` alone."),
            &format!(
                "Change its base with `gh pr edit {number} --base main`, or leave it to whoever merges into `{base}`."
            ),
        ));
    }
    found
}

/// The second reason: the list of the commits is whole, and ends at the
/// head that every later question names.
fn headed(answers: &Answers) -> Vec<Finding> {
    let number = answers.number;
    let listed = answers.commits.len();
    let counted = answers.pull.commits;
    let whole = u64::try_from(listed).is_ok_and(|listed| listed >= counted);
    if !whole {
        return vec![held_by(
            number,
            &format!(
                "GitHub lists {listed} of the {counted} commits of the pull request, and the trailers of the rest cannot be read."
            ),
            "Split the change into pull requests of fewer commits: GitHub lists 250 commits of a pull request at most.",
        )];
    }
    let head = &answers.pull.head;
    let last = answers.commits.last().map(|commit| commit.sha.as_str());
    if last == Some(head.as_str()) {
        return Vec::new();
    }
    let ends = last.map_or_else(|| "no commit".to_owned(), |sha| format!("`{}`", short(sha)));
    vec![held_by(
        number,
        &format!(
            "GitHub gives `{}` as the head, and the list of the pull request's commits ends at {ends}: the head moved while it was read.",
            short(head)
        ),
        &format!(
            "Run `cargo xtask land --check {number}` again once nothing is pushed to the branch."
        ),
    )]
}

/// The third reason: the latest run of the check, among the suites of the
/// check's app, succeeded on the head.
fn checked(answers: &Answers, check: &Check) -> Vec<Finding> {
    let number = answers.number;
    let name = &check.name;
    let head = short(&answers.pull.head);
    let wait = format!(
        "Wait for the workflow's run on the head to report `{name}`, then run `cargo xtask land --check {number}` again: `land` waits for nothing."
    );
    let suites = &answers.tip.suites;
    let latest = suites
        .iter()
        .filter(|suite| suite.app == check.app)
        .flat_map(|suite| &suite.runs)
        .max_by_key(|run| run.id);
    let Some(latest) = latest else {
        let others = reporting(suites, check.app);
        let beside = if others.is_empty() {
            String::new()
        } else {
            format!(
                " The app(s) {} report one, and their report does not count.",
                crate::stages::quoted(&others)
            )
        };
        let what = format!(
            "No check `{name}` of the app `{}` is reported on the head `{head}`.{beside}",
            check.app
        );
        return vec![held_by(number, &what, &wait)];
    };
    if latest.status != COMPLETED {
        return vec![held_by(
            number,
            &format!(
                "The check `{name}` on the head `{head}` has not ended: it is `{}`.",
                latest.status
            ),
            &wait,
        )];
    }
    let ended = match latest.conclusion.as_deref() {
        Some(SUCCESS) => return Vec::new(),
        Some(other) => format!("ended `{other}`"),
        None => "ended with no conclusion".to_owned(),
    };
    vec![held_by(
        number,
        &format!("The check `{name}` on the head `{head}` {ended}, and only `{SUCCESS}` lands."),
        "Read the run's log, mend what it reports, and push: `land` judges the head that follows.",
    )]
}

/// The apps other than `app` whose suites hold a run of the check, sorted.
fn reporting(suites: &[Suite], app: u64) -> Vec<String> {
    let mut apps: Vec<u64> = suites
        .iter()
        .filter(|suite| suite.app != app && !suite.runs.is_empty())
        .map(|suite| suite.app)
        .collect();
    apps.sort_unstable();
    apps.dedup();
    apps.iter().map(u64::to_string).collect()
}

/// The fourth reason: the branch holds `main`'s tip.
fn based(answers: &Answers) -> Vec<Finding> {
    let number = answers.number;
    let behind = answers.tip.behind;
    if behind == 0 {
        return Vec::new();
    }
    vec![held_by(
        number,
        &format!(
            "The branch does not hold `main`'s tip `{}`: `main` holds {behind} commit(s) that the head `{}` does not.",
            short(&answers.tip.main),
            short(&answers.pull.head)
        ),
        &format!(
            "Merge `origin/main` into the branch and push it, then run `cargo xtask land --check {number}` again: `land` updates no branch and rewrites none."
        ),
    )]
}

/// The sixth reason: no review thread is unresolved.
fn threads(answers: &Answers) -> Vec<Finding> {
    let number = answers.number;
    let unresolved = answers.unresolved;
    if unresolved == 0 {
        return Vec::new();
    }
    vec![held_by(
        number,
        &format!("{unresolved} review thread(s) of the pull request are unresolved."),
        &format!(
            "Answer each thread and resolve it, as the skill `triaging-review` says, then run `cargo xtask land --check {number}` again."
        ),
    )]
}

/// The ninth reason: the description's `## Task` holds text, since that
/// text is the squashed commit's body. A comment is no text.
fn tasked(answers: &Answers) -> Vec<Finding> {
    let what = match description::section(&answers.pull.body, TASK) {
        Some(text) if !text.is_empty() => return Vec::new(),
        Some(_) => format!("The section `## {TASK}` of the description holds no text"),
        None => format!("The description holds no section `## {TASK}`"),
    };
    vec![held_by(
        answers.number,
        &format!("{what}, and its text is the squashed commit's body."),
        &format!(
            "Write under `## {TASK}` what holds on `main` once the change lands, and why, in the present tense, then run `cargo xtask land --check {}` again.",
            answers.number
        ),
    )]
}

/// The tenth reason: git's own parser reads from the squashed commit's
/// message the trailers that `land` wrote, and no other, so that `## Task`
/// puts no trailer on `main` that no commit carries.
fn read_back(answers: &Answers, message: &Message, read: &[Trailer]) -> Vec<Finding> {
    let read: Vec<String> = read
        .iter()
        .map(|trailer| format!("{}: {}", trailer.key, trailer.value))
        .collect();
    if read == message.trailers {
        return Vec::new();
    }
    let number = answers.number;
    let task = description::section(&answers.pull.body, TASK).unwrap_or_default();
    let foreign = read.iter().find(|line| !message.trailers.contains(line));
    let in_task = foreign.and_then(|line| {
        task.lines()
            .map(str::trim)
            .find(|text| same(text, line))
            .map(|text| (line, text))
    });
    if let Some((line, text)) = in_task {
        return vec![held_by(
            number,
            &format!(
                "Git reads `{line}` from the squashed commit's message as a trailer that no commit of the branch carries: it is the line `{text}` of `## {TASK}`."
            ),
            &format!(
                "Reword that line so that it is no `Key: value` line, or end `## {TASK}` with a sentence after it, then run `cargo xtask land --check {number}` again."
            ),
        )];
    }
    let listed = |lines: &[String]| {
        if lines.is_empty() {
            "none".to_owned()
        } else {
            quoted(lines)
        }
    };
    vec![held_by(
        number,
        &format!(
            "The trailers that git reads from the squashed commit's message are {}, and those that `land` wrote are {}.",
            listed(&read),
            listed(&message.trailers)
        ),
        &format!(
            "Read the message that `cargo xtask land --check {number}` composes with `git interpret-trailers --parse`, and mend `## {TASK}` so that the trailers are the ones that `land` wrote."
        ),
    )]
}

/// Returns whether two `Key: value` lines are one trailer: the same key,
/// whatever its case, and the same value, white space at its ends aside.
fn same(text: &str, line: &str) -> bool {
    match (text.split_once(':'), line.split_once(':')) {
        (Some((key, value)), Some((other, written))) => {
            key.trim().eq_ignore_ascii_case(other.trim()) && value.trim() == written.trim()
        }
        (Some(_) | None, _) => false,
    }
}
