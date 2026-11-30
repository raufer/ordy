// SPDX-License-Identifier: MIT OR Apache-2.0
//! The links that a tree holds and its codebase leaves out, each at a path at which it stands, with why, and whether the reading of the tree's links is cut at the bound: as a reader holds them, their JSON value, and how they are read (5.7 and 5.10 to 5.12 of `docs/spec/profile.md`).

use serde_json::{Map, Value, json};

use super::listed::Bounded;
use super::parts::{bounded, text};
use super::read::{ProfileError, refuse};

/// The list of the links left out, by its path in a profile.
const LINKS: &str = "unread.left_out.links";

/// Why a link is left out at a path (1.64 of `docs/spec/graph.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotThrough {
    /// It leads outside the tree.
    Outside,
    /// It leads to nothing.
    Nothing,
    /// It is a loop there.
    Loop,
    /// It is past the bound there.
    Bound,
}

impl NotThrough {
    /// Each why, in the page's order.
    pub const ALL: [Self; 4] = [Self::Outside, Self::Nothing, Self::Loop, Self::Bound];

    /// Returns the word that a profile writes for this why.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Outside => "outside",
            Self::Nothing => "nothing",
            Self::Loop => "loop",
            Self::Bound => "bound",
        }
    }

    /// Returns the why that a profile writes as `word`, or `None` for another word.
    #[must_use]
    pub fn worded(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|why| why.word() == word)
    }
}

/// A link left out, at a path at which it stands, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftLink {
    /// The path at which the link is left out, written in the tree's form for a path: the link's own, or a path under a link that is read through.
    pub path: String,
    /// Why it is left out there.
    pub why: NotThrough,
}

/// Returns `links` as a JSON value: a list whose items, under `links`, each hold a `path` and a `why`.
pub(super) fn value(links: &Bounded<LeftLink>) -> Value {
    links.value("links", |link| {
        let mut fields = Map::new();
        fields.insert("path".to_owned(), json!(link.path));
        fields.insert("why".to_owned(), json!(link.why.word()));
        Value::Object(fields)
    })
}

/// Returns the links left out that `part` states, held together: a list that names its first links, each with a path that is not empty and one of the four whys, the paths each once and in their order.
pub(super) fn links(part: &Map<String, Value>) -> Result<Bounded<LeftLink>, ProfileError> {
    let links = bounded(part, "links", LINKS, |link| {
        Some(LeftLink {
            path: text(link, "path")?,
            why: NotThrough::worded(link.get("why")?.as_str()?)?,
        })
    })?;
    let ordered = links
        .items()
        .windows(2)
        .all(|pair| matches!(pair, [before, after] if before.path < after.path));
    if ordered {
        Ok(links)
    } else {
        Err(refuse(
            LINKS,
            "links in the order of their written paths, each path once",
        ))
    }
}

/// Returns whether the reading is cut at the bound, as `unread` states it under `cut_at_bound`, held to `links`: `true` where a link that the list names is left out for `bound`, and `false` where the list names every link and none is (1.65 of `docs/spec/graph.md`).
pub(super) fn cut(
    unread: &Map<String, Value>,
    links: &Bounded<LeftLink>,
) -> Result<bool, ProfileError> {
    let field = "unread.cut_at_bound";
    let cut = unread
        .get("cut_at_bound")
        .and_then(Value::as_bool)
        .ok_or(refuse(field, "`true` or `false`"))?;
    let past = links
        .items()
        .iter()
        .any(|link| link.why == NotThrough::Bound);
    if past != cut && (past || !links.truncated()) {
        return Err(refuse(
            field,
            "`true` where a link of `unread.left_out.links` is left out for `bound`, and `false` where that list names every link and none is",
        ));
    }
    Ok(cut)
}
