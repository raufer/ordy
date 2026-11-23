// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `land` asks GitHub, through the program `gh` and nothing else, and
//! the one merge it makes.
//!
//! Every question names the repository by `gh`'s own placeholders,
//! `{owner}` and `{repo}`, which `gh` fills from the checkout it runs in.
//! A question of the REST API keeps only the fields that `land` reads, by
//! `gh`'s `--jq`, and one of GraphQL asks for those fields alone; a list is
//! read over every page. `main`'s tip is read first, then the head, and
//! every later question that GitHub can answer for a commit names it. No
//! call has a time limit, since the machine runs a program to its end: a
//! `gh` that hangs hangs `land`.
//!
//! The trailers of the branch's commits are read by git's own parser,
//! `git interpret-trailers --parse --no-divider`, which reads a message as
//! `git log --format=%(trailers)` does: each commit that is no merge has
//! its message written to a file of its own under the target directory,
//! and git is given every file at once. The composed message is read back
//! by the same parser ([`read_back`]).

use std::path::Path;

use crate::changed;
use crate::finding::{ToolFailure, sentence};
use crate::json;
use crate::known::branch::{Trailer, read_trailers};
use crate::system::{Invocation, RunError, System};

use super::answers::{self, Answers, Changed, Commit, Review};
use super::checkout;
use super::judge::short;
use super::message::Message;

/// The program that every question and the merge go through.
pub const PROGRAM: &str = "gh";

/// What a fix says when `gh` cannot start.
const INSTALL: &str = "Install GitHub's command line, `gh`, and sign it in with `gh auth login`, or give it a token in `GH_TOKEN`";

/// What a fix says when a question is not answered.
const ASK_AGAIN: &str = "Mend what `gh` said, such as its sign-in or the pull request's number, and run `cargo xtask land --check` again";

/// The fields of the pull request that are read.
pub const PULL: &str = "{state,merged,draft,base:.base.ref,head:.head.sha,author:.user.login,author_id:.user.id,title,body,commits,changed_files}";

/// The fields of each changed file that are read.
pub const FILES: &str = ".[]|{filename,previous_filename}";

/// The fields of each commit that are read.
pub const COMMITS: &str = ".[]|{sha,parents:(.parents|length),message:.commit.message}";

/// The fields of each review that are read.
pub const REVIEWS: &str = ".[]|{login:.user.login,state}";

/// `main`'s tip, how far the head is behind it, and the runs of one check
/// in the head's check suites of one app, filtered on GitHub's side: no
/// other app's suite is read, since GitHub refuses an installation's token
/// the app of an organisation whose IP allow list it is not on.
pub const TIP: &str = "query($owner:String!,$repo:String!,$head:String!,$check:String!,$app:Int!){repository(owner:$owner,name:$repo){ref(qualifiedName:\"refs/heads/main\"){target{oid} compare(headRef:$head){behindBy}} object(expression:$head){... on Commit{checkSuites(first:100,filterBy:{appId:$app}){nodes{app{databaseId} checkRuns(first:100,filterBy:{checkName:$check}){nodes{databaseId status conclusion}}}}}}}}";

/// The endpoint that gives `main`'s tip, and the field of it that is read.
pub const MAIN: [&str; 3] = [
    "repos/{owner}/{repo}/git/ref/heads/main",
    "--jq",
    ".object.sha",
];

/// Whether each review thread is resolved, a page at a time.
pub const THREADS: &str = "query($owner:String!,$repo:String!,$number:Int!,$endCursor:String){repository(owner:$owner,name:$repo){pullRequest(number:$number){reviewThreads(first:100,after:$endCursor){nodes{isResolved} pageInfo{hasNextPage endCursor}}}}}";

/// The repository's two placeholders, as GraphQL's variables.
const REPOSITORY: [&str; 4] = ["-F", "owner={owner}", "-F", "repo={repo}"];

/// Reads everything that the answer for pull request `number` needs, in
/// `root`: first `main`'s tip, which the checkout must hold as its code,
/// and the check and the code owners at that tip; then what GitHub says of
/// the pull request. Each commit's message is written under `scratch` for
/// git to read its trailers.
///
/// # Errors
///
/// Returns the failure of `gh` or of git, of a checkout whose code is not
/// `main`'s, of a `main` that moved while it was read, or of a question
/// whose answer is not what `land` reads.
pub fn read(
    system: &dyn System,
    root: &Path,
    scratch: &Path,
    number: u64,
) -> Result<Answers, ToolFailure> {
    let asked = |args: &[&str], what: &str| answer(system, root, args, what);
    let what = "`main`'s tip";
    let mut main_args = vec!["api"];
    main_args.extend(MAIN);
    let main = read_as(&asked(&main_args, what)?, answers::main, what)?;
    checkout::judged_here(system, root, &main)?;
    let (check, owners) = checkout::at_tip(system, root, &main)?;
    let endpoint = format!("repos/{{owner}}/{{repo}}/pulls/{number}");
    let what = "the pull request";
    let pull = read_as(
        &asked(&["api", &endpoint, "--jq", PULL], what)?,
        answers::pull,
        what,
    )?;
    let query = format!("query={TIP}");
    let head = format!("head={}", pull.head);
    let checked = format!("check={}", check.name);
    let app = format!("app={}", check.app);
    let mut tip_args = vec!["api", "graphql", "-f", &query];
    tip_args.extend(REPOSITORY);
    tip_args.extend(["-f", &head, "-f", &checked, "-F", &app]);
    let what = "`main`'s tip and the head's checks";
    let tip = read_as(&asked(&tip_args, what)?, answers::tip, what)?;
    if tip.main != main {
        return Err(ToolFailure::new(
            "xtask",
            &format!(
                "GitHub gave `main`'s tip as `{}` and then as `{}`: `main` moved while it was read.",
                short(&main),
                short(&tip.main)
            ),
            &format!(
                "Run `cargo xtask land --check {number}` again from a checkout at `main`'s tip."
            ),
        ));
    }
    let (files, commits, reviews, unresolved) = listed(system, root, number)?;
    let trailers = trailers(system, root, scratch, &commits)?;
    Ok(Answers {
        number,
        pull,
        tip,
        check,
        owners,
        files,
        commits,
        reviews,
        unresolved,
        trailers,
    })
}

/// The lists of a pull request: its changed files, its commits, its
/// reviews, and how many of its review threads are unresolved.
type Lists = (Vec<Changed>, Vec<Commit>, Vec<Review>, usize);

/// Reads the lists of pull request `number`, each over every page: its
/// changed files, its commits, its reviews, and how many of its review
/// threads are unresolved.
fn listed(system: &dyn System, root: &Path, number: u64) -> Result<Lists, ToolFailure> {
    let asked = |args: &[&str], what: &str| answer(system, root, args, what);
    let pages = |rest: &str, fields: &str, what: &str| {
        let endpoint = format!("repos/{{owner}}/{{repo}}/pulls/{number}{rest}?per_page=100");
        asked(&["api", "--paginate", &endpoint, "--jq", fields], what)
    };
    let what = "the changed files";
    let files = read_as(&pages("/files", FILES, what)?, answers::files, what)?;
    let what = "the commits";
    let commits = read_as(&pages("/commits", COMMITS, what)?, answers::commits, what)?;
    let what = "the reviews";
    let reviews = read_as(&pages("/reviews", REVIEWS, what)?, answers::reviews, what)?;
    let query = format!("query={THREADS}");
    let numbered = format!("number={number}");
    let mut thread_args = vec!["api", "graphql", "--paginate", "-f", &query];
    thread_args.extend(REPOSITORY);
    thread_args.extend(["-F", &numbered]);
    let what = "the review threads";
    let unresolved = read_as(&asked(&thread_args, what)?, answers::unresolved, what)?;
    Ok((files, commits, reviews, unresolved))
}

/// Returns the trailers that git's own parser reads from `message`, which
/// is written under `scratch` for it: the check that the message holds no
/// trailer that `land` did not write.
///
/// # Errors
///
/// Returns the failure of the write or of git.
pub fn read_back(
    system: &dyn System,
    root: &Path,
    scratch: &Path,
    message: &Message,
) -> Result<Vec<Trailer>, ToolFailure> {
    let file = scratch.join("message.txt");
    let text = format!("{}\n", message.lines().join("\n"));
    system
        .write(&file, &text)
        .map_err(|why| unwritten(&file, &why))?;
    let path = file.to_string_lossy().into_owned();
    let args = [
        "interpret-trailers",
        "--parse",
        "--no-divider",
        "--",
        path.as_str(),
    ];
    let parsed = changed::git(
        system,
        root,
        &args,
        "the trailers of the squashed commit's message",
    )?;
    Ok(read_trailers(&parsed.stdout))
}

/// The failure of a message that cannot be written to `file`.
fn unwritten(file: &Path, why: &str) -> ToolFailure {
    ToolFailure::new(
        "xtask",
        &format!("A message cannot be written to `{}`: {why}", file.display()),
        "Free the target directory for writing, and run `cargo xtask land` again.",
    )
}

/// Squashes pull request `number` onto `main` with `message`, naming `head`,
/// so that GitHub merges nothing when the head is another commit; returns
/// the commit that the squash made.
///
/// # Errors
///
/// Returns the failure of `gh` when GitHub does not merge, such as when the
/// head moved, with what `gh` said.
pub fn squash(
    system: &dyn System,
    root: &Path,
    number: u64,
    head: &str,
    message: &Message,
) -> Result<String, ToolFailure> {
    let endpoint = format!("repos/{{owner}}/{{repo}}/pulls/{number}/merge");
    let sha = format!("sha={head}");
    let title = format!("commit_title={}", message.subject);
    let body = format!("commit_message={}", message.body);
    let args = [
        "api",
        "--method",
        "PUT",
        &endpoint,
        "-f",
        "merge_method=squash",
        "-f",
        &sha,
        "-f",
        &title,
        "-f",
        &body,
    ];
    let what = "the merge";
    let answered = answer(system, root, &args, what).map_err(|failed| {
        ToolFailure::new(
            PROGRAM,
            &failed.message,
            &format!(
                "Run `cargo xtask land --check {number}`: it says whether the head moved or another reason holds the pull request. `land` merges nothing that it has not judged."
            ),
        )
    })?;
    read_as(&answered, merged, what)
}

/// Reads GitHub's answer to the merge: the commit it made.
fn merged(text: &str) -> Result<String, String> {
    let value: serde_json::Value = json::read(text).map_err(|why| sentence(&why))?;
    match (
        value.get("merged").and_then(serde_json::Value::as_bool),
        value.get("sha").and_then(serde_json::Value::as_str),
    ) {
        (Some(true), Some(sha)) => Ok(sha.to_owned()),
        (Some(_) | None, _) => Err("It does not say that the pull request was merged.".to_owned()),
    }
}

/// Reads `text`, the answer about `what`, with `reader`.
fn read_as<T>(
    text: &str,
    reader: fn(&str) -> Result<T, String>,
    what: &str,
) -> Result<T, ToolFailure> {
    reader(text).map_err(|why| {
        ToolFailure::new(
            PROGRAM,
            &format!("GitHub's answer for {what} is not what `land` reads. {why}"),
            "Run `gh --version`, and use a `gh` that answers in GitHub's own JSON; then run `cargo xtask land --check` again.",
        )
    })
}

/// Runs `gh` with `args` in `root`, and returns what it printed; `what`
/// says what was asked.
fn answer(
    system: &dyn System,
    root: &Path,
    args: &[&str],
    what: &str,
) -> Result<String, ToolFailure> {
    let invocation = Invocation::new(PROGRAM, args, root);
    match system.run(&invocation) {
        Ok(output) if output.succeeded() => Ok(output.stdout),
        Ok(output) => {
            let ended = output.code.map_or_else(
                || "was ended by a signal".to_owned(),
                |code| format!("exited {code}"),
            );
            Err(ToolFailure::new(
                PROGRAM,
                &format!(
                    "GitHub did not answer for {what}: `{}` {ended}, and said: {}",
                    invocation.short(),
                    output.last_words()
                ),
                ASK_AGAIN,
            ))
        }
        Err(RunError::NotFound) => Err(ToolFailure::new(
            PROGRAM,
            "The program `gh` was not found on `PATH`.",
            INSTALL,
        )),
        Err(RunError::Refused(why)) => Err(ToolFailure::new(
            PROGRAM,
            &format!("The program `gh` could not start: {why}"),
            INSTALL,
        )),
    }
}

/// Reads the trailers of each commit of `commits` that is no merge, by
/// git's own parser, from its message written under `scratch`.
fn trailers(
    system: &dyn System,
    root: &Path,
    scratch: &Path,
    commits: &[Commit],
) -> Result<Vec<Trailer>, ToolFailure> {
    let mut files = Vec::new();
    for commit in commits.iter().filter(|commit| commit.parents < 2) {
        let file = scratch.join(format!("{}.txt", commit.sha));
        system
            .write(&file, &commit.message)
            .map_err(|why| unwritten(&file, &why))?;
        files.push(file.to_string_lossy().into_owned());
    }
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let mut args = vec!["interpret-trailers", "--parse", "--no-divider", "--"];
    args.extend(files.iter().map(String::as_str));
    let parsed = changed::git(system, root, &args, "the trailers of the branch's commits")?;
    Ok(read_trailers(&parsed.stdout))
}
