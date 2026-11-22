// SPDX-License-Identifier: MIT OR Apache-2.0
//! The plan of a run, through `cargo xtask plan` on the fake machine: what
//! it prints for the workflow on `main` and on a pull request, what the
//! planner of the base adds, and the command lines it refuses.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, Run, exits};

/// Runs `cargo xtask` with `args`, each one word of the command line as the
/// shell passes it, a word with spaces among them.
pub(crate) fn ask(args: &[&str], fake: &Fake) -> Run {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit: Exit = xtask::run(&args, fake, &mut out, &mut err);
    let lines = |bytes: Vec<u8>| {
        String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::to_owned)
            .collect()
    };
    Run {
        exit,
        out: lines(out),
        err: lines(err),
    }
}

/// The base of the pull request, as the event names it.
pub(super) const BASE: &str = "0123456789abcdef0123456789abcdef01234567";

/// A machine inside a git repository whose change against [`BASE`] is one
/// document.
pub(super) fn pull_request() -> Fake {
    Fake::clean()
        .in_git("M\0README.md\0", "")
        .answering(&format!("quiet {BASE}"), exits(0, &format!("{BASE}\n")))
}

/// On `main` the plan is `plan`, `verify` and `scan`, judged against the
/// pushed commit, and no change is read.
///
/// Scenario: `plan --stage main`, on a machine outside a git repository.
///
/// Expected behavior:
/// - it prints the two lines that the workflow takes as outputs: `plan`,
///   `verify` and `scan` as due, and not `listed`, which has no base to
///   compare with on `main`; and `HEAD` as what `verify` judges against;
/// - it adds no note, and asks git nothing.
#[test]
fn on_main_the_plan_is_plan_verify_and_scan_against_the_pushed_commit() {
    let fake = Fake::clean();

    let run = ask(&["plan", "--stage", "main"], &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, ["due=plan verify scan", "against=HEAD"]);
    assert_eq!(run.err, Vec::<String>::new());
    assert!(!fake.ran("git"));
}

/// On a pull request the plan is what this planner and the planner of the
/// base name, judged against the pull request's base.
///
/// Scenario: a pull request that changes one document. The planner of the
/// base printed, in turn, the same plan, with its second line; a plan of
/// fewer jobs, as a base that holds no `scan` yet prints; nothing; and a
/// plan that names one job more. Then no answer of the base is given.
///
/// Expected behavior:
/// - each prints the jobs as due and the base as given;
/// - the same plan adds no note, and neither does the narrower one: this
///   planner's `scan` stays due;
/// - no answer of the base gives every job that the table names, in the
///   table's order, `listed` among them though the change holds no path
///   that it watches, and a note that says that the base could not be
///   asked;
/// - a wider plan of the base adds its job after this planner's, and a
///   note that names it;
/// - with no `--main`, this planner answers alone, and adds no note.
#[test]
fn on_a_pull_request_the_plan_is_what_either_planner_names() {
    let against = format!("against={BASE}");
    let silent = "note: the planner of the base could not be asked, so this run owes every job that the plan's table names, whatever the change holds. The base said nothing in place of a plan.";
    let wider = "note: the planner of the base adds `listed` to the plan.";
    for (mains, due, notes) in [
        (
            Some("due=plan verify scan\nagainst=HEAD\n"),
            "due=plan verify scan",
            vec![],
        ),
        (Some("due=plan verify\n"), "due=plan verify scan", vec![]),
        (Some(""), "due=plan verify listed scan", vec![silent]),
        (
            Some("due=plan verify listed scan\n"),
            "due=plan verify scan listed",
            vec![wider],
        ),
        (None, "due=plan verify scan", vec![]),
    ] {
        let fake = pull_request();
        let mut args = vec!["plan", "--stage", "pr", "--base", BASE];
        args.extend(mains.iter().flat_map(|mains| ["--main", mains]));

        let run = ask(&args, &fake);

        assert_eq!(run.exit, Exit::Clean, "{mains:?}");
        assert_eq!(run.out, [due, against.as_str()], "{mains:?}");
        assert_eq!(run.err, notes, "{mains:?}");
    }
}

/// A pull request that changes a file of a crate is due `listed` as well.
///
/// Scenario: a pull request that changes a document and a file of a crate;
/// the planner of the base printed `plan` and `verify`.
///
/// Expected behavior:
/// - it prints `plan`, `verify`, `listed` and `scan` as due, and the base
///   as given;
/// - it adds no note: the base adds nothing to this planner's jobs.
#[test]
fn a_pull_request_that_changes_a_crate_is_due_listed_as_well() {
    let fake = Fake::clean()
        .in_git("M\0README.md\0M\0crates/formats/src/lib.rs\0", "")
        .answering(&format!("quiet {BASE}"), exits(0, &format!("{BASE}\n")));

    let run = ask(
        &[
            "plan",
            "--stage",
            "pr",
            "--base",
            BASE,
            "--main",
            "due=plan verify\n",
        ],
        &fake,
    );

    let against = format!("against={BASE}");
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, ["due=plan verify listed scan", against.as_str()]);
    assert_eq!(run.err, Vec::<String>::new());
}

/// The plan reads git for the paths of the change, and nothing of the
/// workspace that it is run in.
///
/// Scenario: a pull request that changes one document is planned on a
/// machine where `cargo` is not to be found, as in a folder whose workspace
/// cannot be read; the planner of the base printed `plan` and `verify`.
///
/// Expected behavior:
/// - it exits clean and prints `plan`, `verify` and `scan` as due;
/// - no command line that it started names `cargo`.
#[test]
fn the_plan_reads_git_for_the_change_and_nothing_of_the_workspace() {
    let fake = pull_request().answering("cargo", Answer::Missing);

    let run = ask(
        &[
            "plan",
            "--stage",
            "pr",
            "--base",
            BASE,
            "--main",
            "due=plan verify\n",
        ],
        &fake,
    );

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.out.first().map(String::as_str),
        Some("due=plan verify scan")
    );
    assert!(!fake.ran("cargo"));
}

/// With the two commits named, the plan is of the paths that differ between
/// them, read from git alone.
///
/// Scenario: `plan` is given the base and, with `--head`, the commit that
/// holds the change; git knows both, says where they part, and says that a
/// file of a crate differs between that commit and the head. No answer of
/// the base is given.
///
/// Expected behavior:
/// - it exits clean, and prints `plan`, `verify`, `listed` and `scan` as
///   due and the base as given;
/// - git was asked exactly the five things below, in order: the top of the
///   repository, each of the two commits, where they part, and the paths
///   that differ from there to the head, by its commit, with the options
///   ended before any path;
/// - it was asked nothing of the working tree: no file that git does not
///   track is listed.
#[test]
fn with_the_two_commits_named_the_plan_is_of_the_paths_that_differ_between_them() {
    let head = "89abcdef0123456789abcdef0123456789abcdef";
    let fake = Fake::clean()
        .in_git("M\0crates/formats/src/lib.rs\0", "")
        .answering(&format!("quiet {BASE}"), exits(0, &format!("{BASE}\n")))
        .answering(&format!("quiet {head}"), exits(0, &format!("{head}\n")));

    let run = ask(
        &["plan", "--stage", "pr", "--base", BASE, "--head", head],
        &fake,
    );

    let against = format!("against={BASE}");
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, ["due=plan verify listed scan", against.as_str()]);
    assert_eq!(
        fake.lines("git"),
        [
            "git rev-parse --show-toplevel".to_owned(),
            format!("git rev-parse --verify --quiet {BASE}^{{commit}}"),
            format!("git rev-parse --verify --quiet {head}^{{commit}}"),
            format!("git merge-base {BASE} {head}"),
            format!("git diff --name-status -z --no-renames 0123456789abcdef0123 {head} --"),
        ]
    );
    assert!(!fake.ran("ls-files"));
}

/// A head that names no commit leaves no plan.
///
/// Scenario: `plan` is given a base that git knows and, with `--head`, a
/// name that git does not know.
///
/// Expected behavior:
/// - it ends as a failed tool of git, which names the head as given;
/// - it prints no line on standard output, so the run has no plan.
#[test]
fn a_head_that_names_no_commit_leaves_no_plan() {
    let fake = pull_request().answering("quiet nowhere", exits(1, ""));

    let run = ask(
        &["plan", "--stage", "pr", "--base", BASE, "--head", "nowhere"],
        &fake,
    );

    assert_eq!((run.exit, run.out), (Exit::ToolFailed, Vec::new()));
    assert_eq!(
        run.err,
        [
            "tool `git` failed: `--head nowhere` names no commit. — fix: Name a branch, a tag or a commit that `git rev-parse` knows."
        ]
    );
}

/// A pull request whose base names no commit has no plan.
///
/// Scenario: `plan --stage pr` with a base that git does not know.
///
/// Expected behavior:
/// - it ends as a failed tool of git, which names the base;
/// - it prints no line on standard output, so the run has no plan.
#[test]
fn a_pull_request_whose_base_names_no_commit_has_no_plan() {
    let fake = Fake::clean()
        .in_git("", "")
        .answering("quiet nowhere", exits(1, ""));

    let run = ask(
        &["plan", "--stage", "pr", "--base", "nowhere", "--main", ""],
        &fake,
    );

    assert_eq!((run.exit, run.out), (Exit::ToolFailed, Vec::new()));
    assert_eq!(
        run.err,
        [
            "tool `git` failed: `--base nowhere` names no commit. — fix: Name a branch, a tag or a commit that `git rev-parse` knows, such as `--base main`."
        ]
    );
}

/// A command line of `plan` that cannot be read is refused, and prints no
/// plan.
///
/// Scenario: `plan` with no stage; with a stage that is neither; on a pull
/// request with no base; on `main` with a base, with an answer of the base,
/// with a head, and with a summary; with `--stage` twice; with `--base`
/// given no value, and given another argument as its value; with `--head`
/// given no value; with an argument that it does not take, and with one
/// that `verdict` takes.
///
/// Expected behavior:
/// - each ends as a failed tool, with nothing on standard output;
/// - a stage that is neither is named in what is refused;
/// - a pull request with no base is refused as the last line below says:
///   `plan` needs `--base`.
#[test]
fn a_command_line_of_plan_that_cannot_be_read_is_refused() {
    for args in [
        &["plan"][..],
        &["plan", "--stage", "queue"],
        &["plan", "--stage", "pr"],
        &["plan", "--stage", "main", "--base", BASE],
        &["plan", "--stage", "main", "--main", "due=plan"],
        &["plan", "--stage", "main", "--head", BASE],
        &["plan", "--stage", "main", "--summary", "summary.md"],
        &["plan", "--stage", "pr", "--base", BASE, "--head"],
        &["plan", "--stage", "main", "--stage", "main"],
        &["plan", "--stage", "pr", "--base"],
        &["plan", "--stage", "pr", "--base", "--main"],
        &["plan", "--stage", "main", "--format", "json"],
        &["plan", "--stage", "main", "--due", "plan"],
    ] {
        let run = ask(args, &pull_request());

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{args:?}"
        );
    }
    let run = ask(&["plan", "--stage", "queue"], &pull_request());

    assert_eq!(
        run.err,
        [
            "tool `xtask` failed: `--stage queue` names no stage. — fix: Run `cargo xtask plan --stage pr --base REF [--head REF] [--main PLAN] [--summary FILE]`, `cargo xtask plan --stage main`, `cargo xtask listed --base REF --base-tree DIR --before FILE --after FILE`, `cargo xtask verdict --due JOBS --jobs FILE`, `cargo xtask drift --expected FILE --answer FILE [--summary FILE]` or `cargo xtask scanned --stream FILE [--report FILE] [--plain FILE] [--summary FILE]`."
        ]
    );
    let run = ask(&["plan", "--stage", "pr"], &pull_request());

    assert_eq!(
        run.err,
        [
            "tool `xtask` failed: `plan` needs `--base`. — fix: Run `cargo xtask plan --stage pr --base REF [--head REF] [--main PLAN] [--summary FILE]`, `cargo xtask plan --stage main`, `cargo xtask listed --base REF --base-tree DIR --before FILE --after FILE`, `cargo xtask verdict --due JOBS --jobs FILE`, `cargo xtask drift --expected FILE --answer FILE [--summary FILE]` or `cargo xtask scanned --stream FILE [--report FILE] [--plain FILE] [--summary FILE]`."
        ]
    );
}
