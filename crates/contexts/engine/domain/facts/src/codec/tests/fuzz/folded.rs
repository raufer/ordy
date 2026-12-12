// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folded string and a call drawn at random, each of whose values may
//! name modules.

use super::random::Random;
use crate::{Anchor, Call, Callee, Folded, Values};

impl Random {
    /// Returns a folded string of any anchor and either kind of value, its
    /// known strings in order and each once, and an import that it names
    /// the first: [`Random::shaped`] names one that the facts hold.
    pub(super) fn folded(&mut self) -> Folded {
        let start = match self.below(4) {
            0 => None,
            1 => Some(Anchor::Module),
            2 => Some(Anchor::Package),
            _ => Some(Anchor::Imported(0)),
        };
        let value = if self.below(2) == 0 {
            let mut strings = self.some(Self::text);
            strings.sort();
            strings.dedup();
            Values::Known(strings)
        } else {
            Values::Open {
                prefix: self.text(),
                suffix: self.text(),
            }
        };
        Folded {
            start,
            value,
            place: self.place(),
            within: None,
        }
    }

    /// Returns a call of any callee, anchor and either kind of value, its
    /// known strings in order and each once, its last line at or after its
    /// first, and an import that it names the first: [`Random::shaped`]
    /// names one that the facts hold and puts the calls in order.
    pub(super) fn call(&mut self) -> Call {
        let callee = self.pick(&[
            Callee::WalkPackages,
            Callee::IterModules,
            Callee::ImportModule,
            Callee::Import,
            Callee::ImportOrSkip,
            Callee::FindSpec,
            Callee::ResolveName,
            Callee::Patch,
            Callee::Program,
            Callee::Pytest,
        ]);
        let Folded {
            start,
            value,
            place,
            within,
        } = self.folded();
        let last = place.line.saturating_add(self.number() % 3);
        Call {
            callee,
            called: self.maybe_text(),
            start,
            value,
            place,
            last,
            within,
        }
    }
}
