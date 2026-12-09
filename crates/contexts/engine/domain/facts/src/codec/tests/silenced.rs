// SPDX-License-Identifier: MIT OR Apache-2.0
//! Facts of a file whose text was not read, which say nothing past their header: how the drawn facts tell them and make them so.

use crate::{Facts, ParseStatus};

/// Returns whether `facts` are of a file whose text was not read.
pub(super) fn not_read(facts: &Facts) -> bool {
    matches!(
        facts.header.parse,
        ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. }
    )
}

/// Leaves `facts` nothing but their header's extractor, content id and
/// parse status.
pub(super) fn silence(facts: &mut Facts) {
    facts.header.caps.clear();
    facts.enclosures.clear();
    facts.definitions.clear();
    facts.imports.clear();
    facts.lazy_modules.clear();
    facts.all.clear();
    facts.strings.clear();
    facts.chains.clear();
    facts.fixtures.clear();
    facts.requests.clear();
    facts.pytest_plugins.clear();
    facts.pragmas.clear();
    facts.folded.clear();
    facts.catching.clear();
    facts.installs = false;
}
