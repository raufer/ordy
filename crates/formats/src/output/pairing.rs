// SPDX-License-Identifier: MIT OR Apache-2.0
//! Pairs the alternatives of a `oneOf`, an `anyOf` or an `allOf` across two schemas, in three passes: those equal by their content, those that one alone on each side shares what tells it from the others, and the rest so that the fewest breaks result.

use serde_json::{Map, Value};

use crate::breaks;

/// Returns what tells an alternative from the others of its list: the
/// target of its `$ref`, else the `const` of each of its properties that
/// states one, else the names it requires, else the alternative whole.
fn identity(alternative: &Value) -> Value {
    if let Some(target) = alternative.get("$ref") {
        return serde_json::json!({ "$ref": target });
    }
    let constants: Map<String, Value> = alternative
        .get("properties")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(name, schema)| Some((name.clone(), schema.get("const")?.clone())))
        .collect();
    if !constants.is_empty() {
        return serde_json::json!({ "const": constants });
    }
    alternative.get("required").map_or_else(
        || alternative.clone(),
        |names| serde_json::json!({ "required": names }),
    )
}

/// What a committed alternative left over costs a reader: a break when it
/// leaves an `allOf`, none when it leaves a `oneOf` or an `anyOf`.
fn dropped(keyword: &str) -> usize {
    usize::from(keyword == "allOf")
}

/// What a new alternative left over costs a reader: a break when it joins a
/// `oneOf` or an `anyOf`, none when it joins an `allOf`.
fn joined(keyword: &str) -> usize {
    usize::from(keyword != "allOf")
}

/// The most alternatives left over by the first two passes, committed and
/// new together, whose pairing is chosen by trying each; past it, the
/// cheapest pair is taken one at a time.
pub(crate) const TRIED: usize = 8;

/// Holds the pairs found so far between the alternatives of two lists.
struct Pairs {
    /// For each committed alternative, the place of its pair among the new ones.
    picks: Vec<Option<usize>>,
    /// For each new alternative, whether it is paired.
    taken: Vec<bool>,
}

impl Pairs {
    /// Pairs the committed alternative at `old` with the new one at `new`.
    fn pair(&mut self, old: usize, new: usize) {
        if let (Some(pick), Some(take)) = (self.picks.get_mut(old), self.taken.get_mut(new)) {
            *pick = Some(new);
            *take = true;
        }
    }

    /// Returns whether the committed alternative at `old` is unpaired.
    fn old_free(&self, old: usize) -> bool {
        self.picks.get(old) == Some(&None)
    }

    /// Returns whether the new alternative at `new` is unpaired.
    fn new_free(&self, new: usize) -> bool {
        self.taken.get(new) == Some(&false)
    }
}

/// Returns, for each alternative of `was` in its order, the place in `now`
/// of the one it is paired with, in the three passes of this file's doc.
pub(super) fn pairing(keyword: &str, was: &[Value], now: &[Value]) -> Vec<Option<usize>> {
    let mut pairs = Pairs {
        picks: vec![None; was.len()],
        taken: vec![false; now.len()],
    };
    for (old, alternative) in was.iter().enumerate() {
        let equal = now
            .iter()
            .enumerate()
            .find(|(new, candidate)| pairs.new_free(*new) && *candidate == alternative)
            .map(|(new, _)| new);
        if let Some(new) = equal {
            pairs.pair(old, new);
        }
    }
    for (old, alternative) in was.iter().enumerate() {
        if !pairs.old_free(old) {
            continue;
        }
        let key = identity(alternative);
        let olds = was
            .iter()
            .enumerate()
            .filter(|(other, candidate)| pairs.old_free(*other) && identity(candidate) == key)
            .count();
        let news: Vec<usize> = now
            .iter()
            .enumerate()
            .filter(|(new, candidate)| pairs.new_free(*new) && identity(candidate) == key)
            .map(|(new, _)| new)
            .collect();
        if let ([new], 1) = (news.as_slice(), olds) {
            pairs.pair(old, *new);
        }
    }
    let olds: Vec<usize> = (0..was.len()).filter(|old| pairs.old_free(*old)).collect();
    let news: Vec<usize> = (0..now.len()).filter(|new| pairs.new_free(*new)).collect();
    for (old, new) in fewest(keyword, (was, &olds), (now, &news)) {
        pairs.pair(old, new);
    }
    pairs.picks
}

/// Returns the pairs, by their places, of the committed alternatives at
/// `olds` of `was` and the new ones at `news` of `now`, that give a reader
/// the fewest breaks, each left over costing what its direction costs.
fn fewest(
    keyword: &str,
    (was, olds): (&[Value], &[usize]),
    (now, news): (&[Value], &[usize]),
) -> Vec<(usize, usize)> {
    let committed: Vec<&Value> = olds.iter().filter_map(|old| was.get(*old)).collect();
    let new: Vec<&Value> = news.iter().filter_map(|new| now.get(*new)).collect();
    let costs: Vec<Vec<usize>> = committed
        .iter()
        .map(|was| new.iter().map(|now| breaks(was, now).len()).collect())
        .collect();
    let picks = if olds.len() + news.len() <= TRIED {
        let mut search = Search {
            keyword,
            costs: &costs,
            used: vec![false; news.len()],
            picks: Vec::new(),
            best: None,
        };
        search.go(0);
        search.best.map_or_default(|(_, picks)| picks)
    } else {
        greedy(keyword, &costs, news.len())
    };
    picks
        .iter()
        .zip(olds)
        .filter_map(|(pick, old)| Some((*old, *news.get((*pick)?)?)))
        .collect()
}

/// Holds a search of every pairing: what each pair costs, which new
/// alternatives are paired, the picks made so far, and the cheapest whole
/// pairing found, the first of the cheapest in the lists' order.
struct Search<'a> {
    /// The keyword of the list, which sets what a leftover costs.
    keyword: &'a str,
    /// What each pair costs, a row for each committed alternative.
    costs: &'a [Vec<usize>],
    /// For each new alternative, whether the picks so far pair it.
    used: Vec<bool>,
    /// For each committed alternative searched so far, its pick.
    picks: Vec<Option<usize>>,
    /// The cheapest whole pairing found, with what it costs.
    best: Option<(usize, Vec<Option<usize>>)>,
}

impl Search<'_> {
    /// Tries each pick of the next committed alternative, a pair before none, given what the picks so far cost.
    fn go(&mut self, spent: usize) {
        let costs = self.costs;
        let Some(row) = costs.get(self.picks.len()) else {
            let left = self.used.iter().filter(|used| !**used).count() * joined(self.keyword);
            if self
                .best
                .as_ref()
                .is_none_or(|(cheapest, _)| spent + left < *cheapest)
            {
                self.best = Some((spent + left, self.picks.clone()));
            }
            return;
        };
        for (new, cost) in row.iter().enumerate() {
            if self.used.get(new) != Some(&false) {
                continue;
            }
            self.take(new);
            self.picks.push(Some(new));
            self.go(spent + cost);
            self.picks.pop();
            self.free(new);
        }
        self.picks.push(None);
        self.go(spent + dropped(self.keyword));
        self.picks.pop();
    }

    /// Marks the new alternative at `new` as paired.
    fn take(&mut self, new: usize) {
        if let Some(used) = self.used.get_mut(new) {
            *used = true;
        }
    }

    /// Marks the new alternative at `new` as free again.
    fn free(&mut self, new: usize) {
        if let Some(used) = self.used.get_mut(new) {
            *used = false;
        }
    }
}

/// Returns, for each committed alternative of `costs`, the new one it is
/// paired with, the cheapest pair taken one at a time while it costs no more
/// than leaving both, the first in the lists' order winning a tie.
fn greedy(keyword: &str, costs: &[Vec<usize>], news: usize) -> Vec<Option<usize>> {
    let mut picks: Vec<Option<usize>> = vec![None; costs.len()];
    let mut used = vec![false; news];
    let worth = dropped(keyword) + joined(keyword);
    loop {
        let mut cheapest: Option<(usize, usize, usize)> = None;
        for (old, row) in costs.iter().enumerate() {
            if picks.get(old) != Some(&None) {
                continue;
            }
            for (new, cost) in row.iter().enumerate() {
                let free = used.get(new) == Some(&false);
                if free && *cost <= worth && cheapest.is_none_or(|(least, _, _)| *cost < least) {
                    cheapest = Some((*cost, old, new));
                }
            }
        }
        let Some((_, old, new)) = cheapest else {
            return picks;
        };
        if let (Some(pick), Some(paired)) = (picks.get_mut(old), used.get_mut(new)) {
            *pick = Some(new);
            *paired = true;
        }
    }
}
