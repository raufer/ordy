// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fields of a line of explanations as written, each in its order, so that a field given twice is seen.

use std::collections::BTreeSet;
use std::fmt;

use serde::de::{Deserializer as _, IgnoredAny, MapAccess, Visitor};

/// Collects the names of an object's fields as the line writes them, a name given twice twice.
struct Written;

impl<'de> Visitor<'de> for Written {
    type Value = Vec<String>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut names = Vec::new();
        while let Some((name, IgnoredAny)) = map.next_entry::<String, IgnoredAny>()? {
            names.push(name);
        }
        Ok(names)
    }
}

/// Returns the first field that `text`, one JSON object, gives a second time, or none.
pub(crate) fn repeated(text: &str) -> Option<String> {
    let names = serde_json::Deserializer::from_str(text)
        .deserialize_map(Written)
        .ok()?;
    let mut seen = BTreeSet::new();
    names.into_iter().find(|name| !seen.insert(name.clone()))
}
