// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a record holds together, section 6 of `docs/spec/record.md`: a reader refuses a record that does not hold each statement, the first in their order.

use std::collections::BTreeSet;

use crate::{Finding, Record, RecordError, RuleRecord, Shown, Split, State, Verdict};

/// Returns the refusal of statement `statement` at `name`.
fn unheld(statement: &'static str, name: &str) -> RecordError {
    RecordError::Unheld {
        statement,
        name: name.to_owned(),
    }
}

/// Returns every finding that `record` names: those of `findings`, then those of `owed`.
fn named(record: &Record) -> impl Iterator<Item = &Finding> {
    let owed = record.owed.iter().flat_map(Shown::items);
    record.findings.iter().chain(owed)
}

/// Returns whether `rule`'s verdict fits the findings that `record` names of it, and, where `owed` names fewer than it counts, its counts (6.3).
fn fits(record: &Record, rule: &RuleRecord) -> bool {
    let mut found = named(record).filter(|finding| finding.code == rule.id);
    let cut = record.owed.as_ref().is_some_and(crate::Shown::truncated);
    let counted = |pick: fn(Split) -> u64| {
        rule.counts
            .is_some_and(|counts| pick(counts.new) + pick(counts.owed) > 0)
    };
    match rule.verdict {
        Verdict::Kept | Verdict::NotJudged => found.next().is_none() && !counted(Split::total),
        Verdict::Broken => {
            found.any(|finding| finding.verdict == Verdict::Broken)
                || (cut && counted(|split| split.certain))
        }
        Verdict::PossiblyBroken => {
            let mut found = found.peekable();
            let any = found.peek().is_some() || (cut && counted(|split| split.possible));
            any && found.all(|finding| finding.verdict != Verdict::Broken)
                && !counted(|split| split.certain)
        }
    }
}

/// Returns the split of `findings` that are of `code` and in `state`, certain and possible.
fn split_of<'f>(findings: impl Iterator<Item = &'f Finding>, code: &str, state: State) -> Split {
    let mut split = Split::default();
    for finding in findings.filter(|finding| finding.code == code && finding.state == state) {
        match finding.verdict {
            Verdict::Broken => split.certain += 1,
            Verdict::PossiblyBroken | Verdict::Kept | Verdict::NotJudged => split.possible += 1,
        }
    }
    split
}

/// Returns whether the rules' counts add up to what `record` names (6.7): each rule's new breaches are its new findings, its owed ones at least those that `owed` names and exactly those where `owed` names every one, and `owed` and `paid` count the rules' owed and paid breaches together.
fn adds_up(record: &Record) -> Result<(), RecordError> {
    let owed: Vec<&Finding> = record.owed.iter().flat_map(Shown::items).collect();
    let (mut all_owed, mut all_paid) = (0_u64, 0_u64);
    for rule in &record.rules {
        let Some(counts) = rule.counts else {
            continue;
        };
        let new = split_of(record.findings.iter(), &rule.id, State::New);
        let named = split_of(owed.iter().copied(), &rule.id, State::Owed);
        let cut = record.owed.as_ref().is_some_and(crate::Shown::truncated);
        let owed_fits = if cut {
            named.certain <= counts.owed.certain && named.possible <= counts.owed.possible
        } else {
            named == counts.owed
        };
        if new != counts.new || !owed_fits {
            return Err(unheld("6.7", &rule.id));
        }
        all_owed = all_owed.saturating_add(counts.owed.total());
        all_paid = all_paid.saturating_add(counts.paid.total());
    }
    let totals = (
        record.owed.as_ref().map(crate::Shown::total),
        record.paid.as_ref().map(crate::Shown::total),
    );
    match totals {
        (Some(owed), _) if owed != all_owed => Err(unheld("6.7", "owed")),
        (_, Some(paid)) if paid != all_paid => Err(unheld("6.7", "paid")),
        (Some(_) | None, Some(_) | None) => Ok(()),
    }
}

/// Returns whether `record` holds each statement of section 6 of the page, or the refusal of the first that it does not, at the first name that shows it.
pub(super) fn held(record: &Record) -> Result<(), RecordError> {
    let mut ids = BTreeSet::new();
    if let Some(twice) = record
        .rules
        .iter()
        .find(|rule| !ids.insert(rule.id.as_str()))
    {
        return Err(unheld("6.1", &twice.id));
    }
    for finding in named(record) {
        let Some(rule) = record.rules.iter().find(|rule| rule.id == finding.code) else {
            return Err(unheld("6.2", &finding.code));
        };
        if rule.mode != finding.mode {
            return Err(unheld("6.2", &finding.code));
        }
    }
    if let Some(rule) = record.rules.iter().find(|rule| !fits(record, rule)) {
        return Err(unheld("6.3", &rule.id));
    }
    let mut breaches = BTreeSet::new();
    if let Some(twice) =
        named(record).find(|finding| !breaches.insert((&finding.code, &finding.fingerprint)))
    {
        return Err(unheld("6.4", &twice.code));
    }
    let based = record.base.is_some();
    if let Some(owed) = record
        .findings
        .iter()
        .find(|finding| finding.state == State::Owed)
    {
        return Err(unheld("6.5", &owed.code));
    }
    let parts = [record.owed.is_some(), record.paid.is_some()];
    let counted = record
        .rules
        .iter()
        .find(|rule| rule.counts.is_some() != based);
    if parts != [based, based] || counted.is_some() {
        let name = counted.map_or("base", |rule| rule.id.as_str());
        return Err(unheld("6.5", name));
    }
    if let Some(owed) = record
        .owed
        .iter()
        .flat_map(Shown::items)
        .find(|finding| finding.state != State::Owed || finding.cause.is_some())
    {
        return Err(unheld("6.5", &owed.code));
    }
    for finding in &record.findings {
        let places = finding.cause.as_deref().unwrap_or_default();
        let rising = places.windows(2).all(|pair| pair.first() < pair.last());
        let within = places
            .iter()
            .all(|place| usize::try_from(*place).is_ok_and(|place| place < finding.chain.len()));
        let given = finding.cause.is_some();
        if given != (based && finding.state == State::New) || !rising || !within {
            return Err(unheld("6.6", &finding.code));
        }
    }
    adds_up(record)?;
    if let Some(rule) = record
        .rules
        .iter()
        .find(|rule| rule.refused.is_some() && rule.verdict != Verdict::NotJudged)
    {
        return Err(unheld("6.8", &rule.id));
    }
    Ok(())
}
