// SPDX-License-Identifier: MIT OR Apache-2.0
//! Keeps each text that a builder is given once, under a number.

use std::collections::HashMap;

/// The texts given so far, each once, numbered in the order in which each
/// first arrived. The table is only ever looked up, never walked, so no
/// answer depends on its order.
#[derive(Clone, Debug, Default)]
pub(super) struct Interner {
    /// The number of each text.
    numbers: HashMap<Box<str>, u32>,
    /// The texts, each at its number.
    texts: Vec<Box<str>>,
}

impl Interner {
    /// Returns the number of `text`, which it keeps from its first
    /// arrival; none where the texts are past what a number of 4 bytes
    /// counts.
    pub(super) fn number(&mut self, text: &str) -> Option<u32> {
        if let Some(number) = self.numbers.get(text) {
            return Some(*number);
        }
        let number = u32::try_from(self.texts.len()).ok()?;
        self.numbers.insert(text.into(), number);
        self.texts.push(text.into());
        Some(number)
    }

    /// Returns how many texts are kept.
    pub(super) const fn len(&self) -> usize {
        self.texts.len()
    }

    /// Returns the text at `number`; the empty text where none is kept
    /// there.
    pub(super) fn text(&self, number: u32) -> &str {
        usize::try_from(number)
            .ok()
            .and_then(|at| self.texts.get(at))
            .map_or("", |text| text)
    }

    /// Returns for each number its text's place among the texts in order,
    /// counting only the texts whose number `counted` admits; none for a
    /// number that it does not admit.
    pub(super) fn ranks(&self, counted: impl Fn(u32) -> bool) -> Vec<Option<u32>> {
        let mut order: Vec<u32> = (0..u32::try_from(self.texts.len()).unwrap_or(u32::MAX))
            .filter(|number| counted(*number))
            .collect();
        order.sort_unstable_by_key(|number| self.text(*number));
        let mut ranks = vec![None; self.texts.len()];
        for (rank, number) in order.into_iter().enumerate() {
            let slot = usize::try_from(number)
                .ok()
                .and_then(|at| ranks.get_mut(at));
            if let Some(slot) = slot {
                *slot = u32::try_from(rank).ok();
            }
        }
        ranks
    }
}
