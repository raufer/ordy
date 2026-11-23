// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads what `gh` printed for each question of [`super::github`]: JSON, one
//! value or a run of values, read by `serde_json`. A reader returns why, as a
//! sentence, when the text is not the answer it reads; a key that is missing
//! is such a text, never a default.

use serde_json::Value;

use crate::finding::sentence;
use crate::json;
use crate::known::branch::Trailer;

/// Names where a pull request stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// It is open.
    Open,
    /// It was closed without being merged.
    Closed,
    /// It was merged.
    Merged,
}

/// Holds what is read of a pull request itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pull {
    /// Where it stands.
    pub state: State,
    /// Whether it is a draft.
    pub draft: bool,
    /// The branch it is to merge into.
    pub base: String,
    /// The commit at its head.
    pub head: String,
    /// Who opened it, by login; empty for an account that is gone.
    pub author: String,
    /// The id of the account that opened it, which GitHub keeps through a
    /// change of the account's login; none for an account that is gone.
    pub author_id: Option<u64>,
    /// Its title.
    pub title: String,
    /// Its description, empty when it has none.
    pub body: String,
    /// How many commits it counts.
    pub commits: u64,
    /// How many files it counts as changed.
    pub files: u64,
}

/// Holds what is read of `main` and of the head together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tip {
    /// The commit at `main`'s tip.
    pub main: String,
    /// How many commits `main` holds that the head does not.
    pub behind: u64,
    /// The head's check suites, each with its app and the check runs of the
    /// one check that was asked about.
    pub suites: Vec<Suite>,
}

/// Holds one check suite of the head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suite {
    /// The app that reports it, by its `databaseId`.
    pub app: u64,
    /// Its check runs of the check that was asked about.
    pub runs: Vec<Run>,
}

/// Holds one check run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// Its `databaseId`: a later run of a check has a higher one.
    pub id: u64,
    /// `COMPLETED`, `IN_PROGRESS`, `QUEUED` and the rest, as GitHub spells it.
    pub status: String,
    /// How it ended, as GitHub spells it; `None` while it has not.
    pub conclusion: Option<String>,
}

/// Holds one changed file of the pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changed {
    /// Its path, from the repository's root.
    pub path: String,
    /// Its path before, for a file that was renamed.
    pub before: Option<String>,
}

/// Holds one commit of the pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    /// Its id.
    pub sha: String,
    /// How many parents it has: more than one is a merge.
    pub parents: u64,
    /// Its whole message.
    pub message: String,
}

/// Holds one review of the pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    /// Who left it; empty for an account that is gone.
    pub login: String,
    /// `APPROVED`, `CHANGES_REQUESTED`, `COMMENTED`, `DISMISSED` or
    /// `PENDING`, as GitHub spells it.
    pub state: String,
}

/// Holds the check that must succeed on the head, and the app whose report
/// of it counts, as `.github/rules.toml` at `main`'s tip states them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// The check's name.
    pub name: String,
    /// The app's `databaseId`.
    pub app: u64,
}

/// Holds the file of code owners that GitHub reads at `main`'s tip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owners {
    /// Its path from the repository's root.
    pub path: String,
    /// Its text.
    pub text: String,
}

/// Holds everything that is read of GitHub for one pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answers {
    /// The pull request's number.
    pub number: u64,
    /// The pull request itself.
    pub pull: Pull,
    /// `main`'s tip, and the head's checks.
    pub tip: Tip,
    /// The check that must succeed on the head, from `main`'s tip.
    pub check: Check,
    /// The file of code owners at `main`'s tip; `None` when the tip holds
    /// none in any place that GitHub reads one.
    pub owners: Option<Owners>,
    /// The changed files.
    pub files: Vec<Changed>,
    /// Its commits, in GitHub's order, the oldest first.
    pub commits: Vec<Commit>,
    /// Its reviews, in GitHub's order, the oldest first.
    pub reviews: Vec<Review>,
    /// How many of its review threads are unresolved.
    pub unresolved: usize,
    /// The trailers of its commits that are no merge, as git's own parser
    /// reads them.
    pub trailers: Vec<Trailer>,
}

/// Reads every JSON value of `text`, one after another, with or without
/// white space between them.
fn values(text: &str) -> Result<Vec<Value>, String> {
    json::values(text).map_err(|why| sentence(&why))
}

/// Reads the one JSON value of `text`.
fn one(text: &str) -> Result<Value, String> {
    let mut read = values(text)?;
    match (read.pop(), read.is_empty()) {
        (Some(value), true) => Ok(value),
        (Some(_), false) => Err("It holds more than one value.".to_owned()),
        (None, _) => Err("It is empty.".to_owned()),
    }
}

/// Returns the text at `key` of `value`.
fn text_at(value: &Value, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("It holds no text `{key}`."))
}

/// Returns the number at `key` of `value`.
fn number_at(value: &Value, key: &str) -> Result<u64, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("It holds no number `{key}`."))
}

/// Returns the flag at `key` of `value`.
fn flag_at(value: &Value, key: &str) -> Result<bool, String> {
    value
        .get(key)
        .and_then(Value::as_bool)
        .ok_or_else(|| format!("It holds no `true` or `false` at `{key}`."))
}

/// Returns `data`, from a GraphQL answer that holds no error.
fn data(value: &Value) -> Result<&Value, String> {
    if let Some(errors) = value.get("errors").filter(|errors| !errors.is_null()) {
        return Err(format!("It holds errors: {errors}."));
    }
    value
        .get("data")
        .and_then(|data| data.get("repository"))
        .filter(|repository| !repository.is_null())
        .ok_or_else(|| "It holds no `data.repository`.".to_owned())
}

/// Reads the pull request, as the projection of [`super::github`] gives it.
///
/// # Errors
///
/// Returns why when the text is not that answer.
pub fn pull(text: &str) -> Result<Pull, String> {
    let value = one(text)?;
    let state = match (
        text_at(&value, "state")?.as_str(),
        flag_at(&value, "merged")?,
    ) {
        ("open", _) => State::Open,
        ("closed", true) => State::Merged,
        ("closed", false) => State::Closed,
        (other, _) => return Err(format!("It names the state `{other}`.")),
    };
    Ok(Pull {
        state,
        draft: flag_at(&value, "draft")?,
        base: text_at(&value, "base")?,
        head: text_at(&value, "head")?,
        // An account that is gone answers `null`, and is no one's.
        author: value
            .get("author")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        author_id: value.get("author_id").and_then(Value::as_u64),
        title: text_at(&value, "title")?,
        // A pull request with no description answers `null`.
        body: value
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        commits: number_at(&value, "commits")?,
        files: number_at(&value, "changed_files")?,
    })
}

/// Reads `main`'s tip, how far the head is behind it, and the head's
/// check suites.
///
/// # Errors
///
/// Returns why when the text is not that answer.
pub fn tip(text: &str) -> Result<Tip, String> {
    let value = one(text)?;
    let repository = data(&value)?;
    let main = repository
        .get("ref")
        .filter(|found| !found.is_null())
        .ok_or("It names no branch `main`.")?;
    let target = main
        .get("target")
        .ok_or("It holds no `target` of `main`.")?;
    let compared = main
        .get("compare")
        .filter(|found| !found.is_null())
        .ok_or("It holds no comparison of `main` with the head.")?;
    let head = repository
        .get("object")
        .filter(|found| !found.is_null())
        .ok_or("It names no commit at the head.")?;
    let listed = head
        .get("checkSuites")
        .and_then(|suites| suites.get("nodes"))
        .and_then(Value::as_array)
        .ok_or("It holds no list of the head's check suites.")?;
    let mut suites = Vec::new();
    for suite in listed {
        let app = suite
            .get("app")
            .filter(|app| !app.is_null())
            .map(|app| number_at(app, "databaseId"))
            .transpose()?;
        let runs = suite
            .get("checkRuns")
            .and_then(|runs| runs.get("nodes"))
            .and_then(Value::as_array)
            .ok_or("A check suite holds no list of check runs.")?;
        let runs = runs
            .iter()
            .map(|run| {
                Ok(Run {
                    id: number_at(run, "databaseId")?,
                    status: text_at(run, "status")?,
                    conclusion: run
                        .get("conclusion")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                })
            })
            .collect::<Result<Vec<Run>, String>>()?;
        // A suite that no app reports counts for no app.
        if let Some(app) = app {
            suites.push(Suite { app, runs });
        }
    }
    Ok(Tip {
        main: text_at(target, "oid")?,
        behind: number_at(compared, "behindBy")?,
        suites,
    })
}

/// Reads `main`'s tip, as the projection of [`super::github`] prints it:
/// the commit's id alone.
///
/// # Errors
///
/// Returns why when the text is not a commit's id.
pub fn main(text: &str) -> Result<String, String> {
    let sha = text.trim();
    if sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Ok(sha.to_owned())
    } else {
        Err(format!("It is `{sha}`, which is no commit's id."))
    }
}

/// Reads the changed files, each with its name before for one that was
/// renamed.
///
/// # Errors
///
/// Returns why when a line is not a file of that answer.
pub fn files(text: &str) -> Result<Vec<Changed>, String> {
    values(text)?
        .iter()
        .map(|file| {
            Ok(Changed {
                path: text_at(file, "filename")?,
                before: file
                    .get("previous_filename")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            })
        })
        .collect()
}

/// Reads the commits, in the order that GitHub lists them.
///
/// # Errors
///
/// Returns why when a line is not a commit of that answer.
pub fn commits(text: &str) -> Result<Vec<Commit>, String> {
    values(text)?
        .iter()
        .map(|commit| {
            Ok(Commit {
                sha: text_at(commit, "sha")?,
                parents: number_at(commit, "parents")?,
                message: text_at(commit, "message")?,
            })
        })
        .collect()
}

/// Reads the reviews, in the order that GitHub lists them.
///
/// # Errors
///
/// Returns why when a line is not a review of that answer.
pub fn reviews(text: &str) -> Result<Vec<Review>, String> {
    values(text)?
        .iter()
        .map(|review| {
            Ok(Review {
                // An account that is gone answers `null`, and approves nothing.
                login: review
                    .get("login")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                state: text_at(review, "state")?,
            })
        })
        .collect()
}

/// Reads how many review threads are unresolved, over every page.
///
/// # Errors
///
/// Returns why when a page is not that answer.
pub fn unresolved(text: &str) -> Result<usize, String> {
    let mut count = 0;
    for page in values(text)? {
        let threads = data(&page)?
            .get("pullRequest")
            .and_then(|pull| pull.get("reviewThreads"))
            .and_then(|threads| threads.get("nodes"))
            .and_then(Value::as_array)
            .ok_or("A page holds no list of review threads.")?;
        for thread in threads {
            if !flag_at(thread, "isResolved")? {
                count += 1;
            }
        }
    }
    Ok(count)
}
