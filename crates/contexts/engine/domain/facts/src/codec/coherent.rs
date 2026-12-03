// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether facts hold together, as no type of theirs can say: the one check
//! that the writer and the reader share, so that the writer refuses exactly
//! what the reader would.

use crate::file::{Anchor, Facts, Folded, ParseStatus, Values};

/// What is said of facts of a file whose text was not read that say
/// something.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list, a cap, a string, a chain, a fixture, a request, a pragma or a folded string";

/// What is said of facts that name an enclosure that they do not hold.
const STANDS_NOWHERE: &str = "a definition, an import, a string, a chain, a fixture, a request, a folded string or an enclosure stands in an enclosure that the facts do not hold before it, or a fixture's body is none of them";

/// What is said of a folded string that names an import that the facts do
/// not hold, or whose known strings are not each once, in order.
const MISREAD: &str = "a folded string starts with an import that the facts do not hold, or its known strings are not each once and in order";

/// Returns what `facts` say that cannot be, and nothing where they hold
/// together: a file whose text was not read says nothing; whatever stands
/// in an enclosure names one that the facts hold, an enclosure one before
/// itself, as a fixture's body is one that they hold; and a folded string
/// names an import that they hold, and lists its known strings each once,
/// in order.
pub(super) fn incoherent(facts: &Facts) -> Option<&'static str> {
    let read_nothing = match facts.header.parse {
        ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. } => true,
        ParseStatus::Valid | ParseStatus::Invalid(_) => false,
    };
    let said = !(facts.enclosures.is_empty()
        && facts.definitions.is_empty()
        && facts.imports.is_empty()
        && facts.lazy_modules.is_empty()
        && facts.all.is_empty()
        && facts.header.caps.is_empty()
        && facts.strings.is_empty()
        && facts.chains.is_empty()
        && facts.fixtures.is_empty()
        && facts.requests.is_empty()
        && facts.pytest_plugins.is_empty()
        && facts.pragmas.is_empty()
        && facts.folded.is_empty());
    if read_nothing && said {
        return Some(SAYS_NOTHING);
    }
    let held = |index: Option<u32>, below: usize| {
        index.is_none_or(|index| usize::try_from(index).is_ok_and(|index| index < below))
    };
    let enclosures = facts
        .enclosures
        .iter()
        .enumerate()
        .all(|(at, enclosure)| held(enclosure.inside, at));
    let all = facts.enclosures.len();
    let definitions = facts.definitions.iter().all(|each| held(each.within, all));
    let imports = facts.imports.iter().all(|each| held(each.within, all));
    let strings = facts.strings.iter().all(|each| held(each.within, all));
    let chains = facts.chains.iter().all(|each| held(each.within, all));
    let fixtures = facts
        .fixtures
        .iter()
        .all(|each| held(each.within, all) && held(Some(each.body), all));
    let requests = facts.requests.iter().all(|each| held(each.within, all));
    let folded = facts.folded.iter().all(|each| held(each.within, all));
    let stands =
        enclosures && definitions && imports && strings && chains && fixtures && requests && folded;
    if !stands {
        return Some(STANDS_NOWHERE);
    }
    let read = facts
        .folded
        .iter()
        .all(|each| reads(each, facts.imports.len()));
    (!read).then_some(MISREAD)
}

/// Returns whether `folded` names an import among the first `imports`, if
/// it names one, and lists its known strings each once, in order.
fn reads(folded: &Folded, imports: usize) -> bool {
    let named = match folded.start {
        Some(Anchor::Imported(index)) => usize::try_from(index).is_ok_and(|index| index < imports),
        Some(Anchor::Module | Anchor::Package) | None => true,
    };
    let ordered = match &folded.value {
        Values::Known(strings) => strings.is_sorted_by(|one, next| one < next),
        Values::Open { .. } => true,
    };
    named && ordered
}
