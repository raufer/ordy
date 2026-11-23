// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether facts hold together, as no type of theirs can say: the one check
//! that the writer and the reader share, so that the writer refuses exactly
//! what the reader would.

use crate::file::{Facts, ParseStatus};

/// Returns what `facts` say that cannot be, and nothing where they hold
/// together: a file that is not UTF-8 says nothing.
pub(super) fn incoherent(facts: &Facts) -> Option<&'static str> {
    let read_nothing = matches!(facts.header.parse, ParseStatus::NotUtf8 { .. });
    let said = !(facts.definitions.is_empty()
        && facts.imports.is_empty()
        && facts.lazy_modules.is_empty()
        && facts.all.is_empty()
        && facts.header.caps.is_empty());
    (read_nothing && said).then_some(
        "a file that is not UTF-8 says nothing, and these facts hold a definition, an import, a name list or a cap",
    )
}
