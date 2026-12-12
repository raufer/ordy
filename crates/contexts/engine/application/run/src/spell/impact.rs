// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of the tests that a change can reach: the engine's answer, as the published result of `impact`, each ground and each test with its sentence (section 3 of `docs/spec/impact.md`).

use formats::{
    Ground, GroundBy, PROGRAM, Pull, Reachable, ReachableBy, Refusal, Shown, Suite, echo,
};

use super::native::base;
use super::question::{edge, hop};
use super::refused::Refused;
use crate::engine::{Asked, Engine};
use crate::impact::{self, End, Impacted, Owed, Owing, Unimpacted};
use crate::question::Sure;

/// The option that names the one test asked about.
const TEST: &str = "--test";

/// What a ground of no recording says.
const UNRECORDED: &str = "No recording of a run of the suite is read, so what a test uses besides the modules that it loads, such as a data file that it opens, is not known.";

/// What to do of a ground of no recording.
const RUN_ALL: &str =
    "Run every test; `tests` and `causes` say which the change can reach, to run first.";

/// What to do of a ground of changed files that are not read whole.
const MEND: &str = "Mend each file of `paths` so that the whole of it reads as Python: `ordy profile` lists it under `unread`, as not admitted or capped.";

/// What a face is handed of the tests that a change can reach: the result in
/// the published language, and the file that a next action may ask about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaching {
    /// The result.
    pub impact: formats::Impact,
    /// The file that pulls the most tests, of the causes that the head holds
    /// and that are no test, where one is.
    pub standing: Option<String>,
}

/// Returns `count` as the published language writes a number.
fn counted(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// Returns `ground` in the published language.
fn ground(ground: &impact::Ground) -> Ground {
    match ground {
        impact::Ground::Unrecorded => Ground {
            by: GroundBy::Unrecorded,
            says: UNRECORDED.to_owned(),
            fix: RUN_ALL.to_owned(),
        },
        impact::Ground::Unparsed { files } => Ground {
            by: GroundBy::Unparsed(Shown::of(files.clone())),
            says: match files.len() {
                1 => "The change touches a file that is not read whole, so what it loads is not known.".to_owned(),
                many => format!("The change touches {many} files that are not read whole, so what they load is not known."),
            },
            fix: MEND.to_owned(),
        },
    }
}

/// Returns the sentence of the test at `path`, whose chain of `hops` hops
/// ends at `end`, as surely as `sure` says.
fn reaches(path: &str, sure: Sure, end: &End, hops: usize) -> String {
    let reaches = match sure {
        Sure::Certain => "reaches",
        Sure::Possible => "may reach",
    };
    match (end, hops) {
        (End::Touched(end), _) => {
            format!("`{path}` {reaches} `{end}`, which the change touches.")
        }
        (End::Moved(_), 0) => {
            format!("The change leaves `{path}` alone and moves what it loads.")
        }
        (End::Moved(end), _) => format!(
            "`{path}` {reaches} `{end}`, which the change leaves alone and whose imports it moves."
        ),
        (End::LoadsAny(_), 0) => {
            format!("`{path}` is not read whole, so it may load any file.")
        }
        (End::LoadsAny(end), _) => {
            format!("`{path}` {reaches} `{end}`, which is not read whole, so it may load any file.")
        }
        (End::UnresolvedCall { called, line, .. }, 0) => format!(
            "`{path}` calls `{called}` on line {line} with a module's name that is not worked out, so it may load any file; `# ordy: loads(<module>)` on that call's lines would say what it loads."
        ),
        (
            End::UnresolvedCall {
                path: end,
                called,
                line,
            },
            _,
        ) => format!(
            "`{path}` {reaches} `{end}`, whose call of `{called}` on line {line} loads a module whose name is not worked out, so it may load any file; `# ordy: loads(<module>)` on that call's lines would say what it loads."
        ),
    }
}

/// Returns `test` in the published language, with `chain` where it was asked
/// about.
fn test(test: &Owed, chain: Option<&[crate::question::Hop]>) -> Reachable {
    let (by, says) = match &test.why {
        Owing::Changed => (
            ReachableBy::Changed,
            format!("The change touches `{}`.", test.path),
        ),
        Owing::Reached { sure, end, hops } => (
            ReachableBy::Reached {
                certainty: edge(*sure),
                start: end.path().to_owned(),
                hops: counted(*hops),
                chain: chain.map(|chain| chain.iter().map(hop).collect()),
            },
            reaches(&test.path, *sure, end, *hops),
        ),
    };
    Reachable {
        path: test.path.clone(),
        by,
        says,
    }
}

/// Returns the tests of `impacted` that the result names: the one asked
/// about, where the change owes it, or each one owed.
fn tests(impacted: &Impacted) -> Vec<Reachable> {
    let Some(asked) = &impacted.asked else {
        return impacted.tests.iter().map(|owed| test(owed, None)).collect();
    };
    impacted
        .tests
        .iter()
        .filter(|owed| owed.path == asked.path)
        .map(|owed| test(owed, asked.chain.as_deref()))
        .collect()
}

/// Returns `impacted` as the published result, as the program at `version`
/// writes it.
fn spelled(impacted: &Impacted, version: &str) -> formats::Impact {
    formats::Impact {
        producer: format!("{PROGRAM} {version}"),
        commit: impacted.commit.clone(),
        working: impacted.working,
        base: base(&impacted.base),
        grounds: impacted.grounds.iter().map(ground).collect(),
        suite: Suite {
            total: counted(impacted.suite),
            owed: counted(impacted.tests.len()),
        },
        tests: Shown::of(tests(impacted)),
        causes: Shown::of(
            impacted
                .causes
                .iter()
                .map(|cause| Pull {
                    start: cause.start.clone(),
                    tests: counted(cause.tests),
                })
                .collect(),
        ),
        untested: Shown::of(impacted.untested.clone()),
    }
}

/// Returns the refusal of a change of `folder` that has no answer, as
/// `unimpacted` says why, each text that it carries cut as an output cuts a
/// caller's text.
fn refused(folder: &str, unimpacted: Unimpacted) -> Refused {
    match unimpacted {
        Unimpacted::Unresolved(unresolved) => Refused::unresolved(folder, unresolved),
        Unimpacted::NoPath { at, why } => Refused::alone(Refusal::invalid_selector(
            TEST,
            &at.to_string(),
            &echo(&why),
        )),
        Unimpacted::NoTest { selector, nearest } => Refused {
            nearest,
            ..Refused::alone(Refusal::names_nothing(TEST, &echo(&selector)))
        },
    }
}

/// Returns what `engine` answers of which tests the change that `asked`
/// names can reach, against the base that `base` names, or the default
/// branch of the history's remote, as the program at `version` writes it;
/// and with the chain of the test at the path that `test` writes, where it
/// is given (`docs/spec/impact.md`).
///
/// # Errors
///
/// The refusal, in the published language: `invalid_selector`, where `test`
/// writes no one path; those of [`native`](crate::native()) that the folder,
/// the head, the base and a graph give; and `names_nothing`, where no test
/// stands at that path, with the nearest ones. A refusal is handed in a box.
pub fn impact(
    engine: &dyn Engine,
    asked: &Asked,
    base: Option<&str>,
    test: Option<&str>,
    version: &str,
) -> Result<Reaching, Box<Refused>> {
    engine
        .impact(asked, base, test)
        .map(|impacted| Reaching {
            impact: spelled(&impacted, version),
            standing: impacted.standing,
        })
        .map_err(|unimpacted| Box::new(refused(asked.folder(), unimpacted)))
}
