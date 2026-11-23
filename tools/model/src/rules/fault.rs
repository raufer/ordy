// SPDX-License-Identifier: MIT OR Apache-2.0
//! Faults planted in the model itself, for the tests alone: each, switched on in one thread, changes the model's answers there, so that a second reading of the pages is seen to stand apart from the model.

use std::cell::Cell;

use crate::graph::Certainty;

use super::breach::{Breach, Identity, Proof};
use super::verdict::Verdict;

/// A fault that the model can be made to carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    /// An acyclic breach names its later member first.
    SwapsAcyclicMembers,
    /// A broken rule's judgment lists its certain breaches alone.
    DropsPossibleBreaches,
    /// A certain breach carries the strict reading's proof.
    ProvesOnTheStrictReading,
    /// An upper side's count that has risen is owed.
    OwesARisenCount,
    /// A route followed up to `at-import` follows the edges that load
    /// later.
    FollowsLaterAtImport,
    /// A point includes the one hop word of its name alone, as a set of hop
    /// words and not a threshold: `loaded` the edges that load later,
    /// `mentioned` those for types only.
    PointIsASet,
    /// A rule that says nothing of tests judges them too.
    JudgesTestsByDefault,
    /// A file names the parent packages loaded on the way, as it names a
    /// module by an import statement.
    NamesAParentPackage,
    /// What a file names ignores the point of a rule or of an imports, as
    /// though every file named up to `mentioned`.
    NamesIgnoreThePoint,
    /// A rule that names its universe is judged as one that says nothing of
    /// tests, on the source files alone.
    IgnoresANamedUniverse,
}

thread_local! {
    /// The fault that the model carries in this thread, if any.
    static CARRIED: Cell<Option<Fault>> = const { Cell::new(None) };
}

/// Clears the fault when dropped, so that a run that unwinds leaves none.
struct Cleared;

impl Drop for Cleared {
    fn drop(&mut self) {
        CARRIED.with(|carried| carried.set(None));
    }
}

/// Returns what `run` returns, with the model carrying `fault` in this
/// thread while it runs.
pub(crate) fn carrying<T>(fault: Fault, run: impl FnOnce() -> T) -> T {
    CARRIED.with(|carried| carried.set(Some(fault)));
    let _cleared = Cleared;
    run()
}

/// Returns whether the model carries `fault` in this thread.
pub(crate) fn carries(fault: Fault) -> bool {
    CARRIED.with(Cell::get) == Some(fault)
}

/// Returns the proof of a certain breach: the lenient reading's `proof`, or
/// the strict reading's where the fault carried asks and it has one.
pub(crate) fn proved(proof: &Proof, strict: Option<&Proof>) -> Proof {
    match strict {
        Some(strict) if carries(Fault::ProvesOnTheStrictReading) => strict.clone(),
        Some(_) | None => proof.clone(),
    }
}

/// Changes a judgment's listed breaches as the fault carried asks.
pub(crate) fn listed(verdict: Verdict, breaches: &mut Vec<Breach>) {
    if carries(Fault::DropsPossibleBreaches) && verdict == Verdict::Broken {
        breaches.retain(|breach| breach.certainty == Certainty::Certain);
    }
    if carries(Fault::SwapsAcyclicMembers) {
        for breach in breaches {
            if let Identity::Acyclic { first, second, .. } = &mut breach.identity {
                std::mem::swap(first, second);
            }
        }
    }
}
