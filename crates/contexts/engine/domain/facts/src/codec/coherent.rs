// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether facts hold together, as no type of theirs can say: the one check
//! that the writer and the reader share, so that the writer refuses exactly
//! what the reader would.

use crate::file::{Facts, ParseStatus};

/// What is said of facts of a file whose text was not read that say
/// something.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list or a cap";

/// What is said of facts that name an enclosure that they do not hold.
const STANDS_NOWHERE: &str = "a definition, an import or an enclosure stands in an enclosure that the facts do not hold before it";

/// Returns what `facts` say that cannot be, and nothing where they hold
/// together: a file whose text was not read says nothing, and whatever
/// stands in an enclosure names one that the facts hold, an enclosure one
/// before itself.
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
        && facts.header.caps.is_empty());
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
    (!(enclosures && definitions && imports)).then_some(STANDS_NOWHERE)
}
