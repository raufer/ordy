// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change can reach, joined: what the domain's selection says of the head and each base, with the grounds on which every test is owed (`docs/spec/impact.md`).

use std::collections::BTreeSet;

use graph::{Alignment, Graph, Head, Selector};
use impact::{Change, Reason, Selection, Start, select};

use crate::build::Said;
use crate::question::sure;
use crate::resolve::Resolved;

use super::answer::{Cause, End, Ground, Impacted, Owed, Owing, Unimpacted};
use super::asked;

/// One base of a change: its graph aligned with the head's, and the files
/// that the change touches against it.
pub(crate) type Against<'base, 'head> = (Alignment<'base, 'head>, BTreeSet<String>);

/// Returns why a test is owed, in the engine's own words, where `said`
/// names the calls whose names their files do not work out.
fn owing(reason: &Reason, said: &Said) -> Owing {
    match reason {
        Reason::Changed => Owing::Changed,
        Reason::Reached {
            certainty,
            start,
            hops,
        } => Owing::Reached {
            sure: sure(*certainty),
            end: match start {
                Start::Touched(path) => End::Touched(path.clone()),
                Start::Differing(path) => End::Moved(path.clone()),
                Start::LoadsAny(path) => said
                    .unresolved
                    .iter()
                    .find(|each| &each.file == path)
                    .map_or_else(
                        || End::LoadsAny(path.clone()),
                        |each| End::UnresolvedCall {
                            path: path.clone(),
                            called: each.called.clone(),
                            line: each.line,
                        },
                    ),
            },
            hops: *hops,
        },
    }
}

/// Returns the grounds on which every test is owed: no recording is read;
/// and the change touches, against one of `bases`, a file of `unread`, those
/// that the head does not read whole.
fn grounds(unread: &BTreeSet<&str>, bases: &[Against<'_, '_>]) -> Vec<Ground> {
    let touched = |path: &&str| bases.iter().any(|(_, touched)| touched.contains(*path));
    let files: Vec<String> = unread
        .iter()
        .copied()
        .filter(touched)
        .map(str::to_owned)
        .collect();
    let unparsed = (!files.is_empty()).then_some(Ground::Unparsed { files });
    std::iter::once(Ground::Unrecorded)
        .chain(unparsed)
        .collect()
}

/// Returns the tests that the change of `head` against each of `bases` can
/// reach, with what `said` says of the head's codebase: each file of it not
/// read whole that the change leaves alone is one that may load any file,
/// and so is each file with a call that loads a module whose name it does
/// not work out (2.86 of `docs/spec/graph.md`), which no change of it owes
/// every test for.
/// `resolved` holds the commits, `working` whether the head is the working
/// tree, and `test` the test asked about, where one is.
///
/// # Errors
///
/// [`Unimpacted::NoTest`], where no test module stands at the path asked
/// about.
pub(crate) fn impacted(
    (head, said): (&Graph<'_, Head>, &Said),
    bases: &[Against<'_, '_>],
    (resolved, working): (Resolved, bool),
    test: Option<&Selector>,
) -> Result<Impacted, Unimpacted> {
    let unread: BTreeSet<&str> = said
        .not_admitted
        .iter()
        .chain(&said.capped)
        .map(String::as_str)
        .collect();
    let loads_any: BTreeSet<&str> = unread
        .iter()
        .copied()
        .chain(said.unresolved.iter().map(|each| each.file.as_str()))
        .collect();
    let changes: Vec<Change<'_, '_, '_>> = bases
        .iter()
        .map(|(aligned, touched)| {
            let touched = touched.iter().map(String::as_str);
            Change::new(aligned, touched, loads_any.iter().copied())
        })
        .collect();
    let selection = select(head, &changes);
    let asked = test
        .map(|test| asked::sought(test, head, &changes, &selection))
        .transpose()?;
    let Selection {
        suite,
        tests,
        causes,
        untested,
    } = selection;
    let standing = causes
        .iter()
        .map(|cause| cause.start.as_str())
        .find(|start| head.file(start).is_some() && !graph::test_module(start))
        .map(str::to_owned);
    Ok(Impacted {
        commit: resolved.head,
        working,
        base: resolved.base,
        grounds: grounds(&unread, bases),
        suite,
        tests: tests
            .into_iter()
            .map(|test| Owed {
                why: owing(&test.reason, said),
                path: test.path,
            })
            .collect(),
        causes: causes
            .into_iter()
            .map(|cause| Cause {
                start: cause.start,
                tests: cause.tests,
            })
            .collect(),
        standing,
        untested,
        asked,
    })
}
