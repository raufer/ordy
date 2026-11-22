// SPDX-License-Identifier: MIT OR Apache-2.0
//! The harness: a property run over a range of seeds, held like a guard, so that no outcome but a law that held reads as a pass.

use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};

use super::random::Random;

/// What one case of a property gives when the law is not broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// The case met a premise of the law, and the law held.
    Held,
    /// The case met no premise of the law, so it judged nothing.
    Vacuous,
}

/// What a run of a property over a range of seeds gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Every case held or was vacuous, and at least one held.
    Held {
        /// How many cases ran.
        cases: u64,
        /// How many of them met a premise of the law.
        met: u64,
    },
    /// A case broke the law: the first such seed, and what it found.
    Broken {
        /// The seed of the case.
        seed: u64,
        /// What the case found, for a reader.
        found: String,
    },
    /// Every case ran and none met a premise of the law: nothing was judged.
    Vacuous {
        /// How many cases ran.
        cases: u64,
    },
    /// The range of seeds holds no seed, being empty or reversed: nothing ran.
    NoSeed {
        /// The first seed of the range.
        start: u64,
        /// The seed after the last.
        end: u64,
    },
    /// A case crashed, in the property or in the implementation it asks: a
    /// failed tool, never a pass.
    Crashed {
        /// The seed of the case.
        seed: u64,
        /// What the crash said, where it said a text.
        said: String,
    },
}

impl Outcome {
    /// Returns the exit of the outcome, in the repository's contract: `0`
    /// for a law that held, `1` for a law broken, `2` for a run that judged
    /// nothing or crashed.
    #[must_use]
    pub const fn exit(&self) -> u8 {
        match self {
            Self::Held { .. } => 0,
            Self::Broken { .. } => 1,
            Self::Vacuous { .. } | Self::NoSeed { .. } | Self::Crashed { .. } => 2,
        }
    }

    /// Returns whether the outcome is a pass: a law that held on at least
    /// one case that met its premise.
    #[must_use]
    pub const fn passes(&self) -> bool {
        self.exit() == 0
    }
}

/// Returns the outcome of `property` run once for each seed of `seeds`, each
/// case on its own [`Random`] of that seed, stopping at the first case that
/// breaks the law or crashes.
pub fn check(seeds: Range<u64>, property: impl Fn(&mut Random) -> Result<Case, String>) -> Outcome {
    if seeds.is_empty() {
        return Outcome::NoSeed {
            start: seeds.start,
            end: seeds.end,
        };
    }
    let (mut cases, mut met) = (0, 0);
    for seed in seeds {
        let mut random = Random::new(seed);
        cases += 1;
        match catch_unwind(AssertUnwindSafe(|| property(&mut random))) {
            Ok(Ok(Case::Held)) => met += 1,
            Ok(Ok(Case::Vacuous)) => {}
            Ok(Err(found)) => return Outcome::Broken { seed, found },
            Err(payload) => {
                let said = payload
                    .downcast_ref::<&str>()
                    .map(|text| (*text).to_owned())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_default();
                return Outcome::Crashed { seed, said };
            }
        }
    }
    if met == 0 {
        Outcome::Vacuous { cases }
    } else {
        Outcome::Held { cases, met }
    }
}
