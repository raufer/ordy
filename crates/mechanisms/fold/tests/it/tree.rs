// SPDX-License-Identifier: MIT OR Apache-2.0
//! An expression that computes a string: every string that it can be, by enumeration, and its value in a domain.

use std::collections::BTreeSet;

use ordy_fold::{Absent, At, Keep, Mark, Part, Value};

use crate::census::Census;
use crate::domain::Domain;
use crate::exact;

/// An expression that computes a string.
#[derive(Clone, Debug)]
pub(crate) enum Expr {
    /// One string, as written.
    Literal(String),
    /// An operand that no domain is told: the strings that it really is.
    Unknown(BTreeSet<String>),
    /// An expression that gives no string.
    Nothing,
    /// One of two alternatives.
    Join(Box<Expr>, Box<Expr>),
    /// One expression followed by another.
    Concat(Box<Expr>, Box<Expr>),
    /// A template, its parts in a row.
    Fill(Vec<Piece>),
    /// A separator, and the items that it joins.
    Joined(Box<Expr>, Vec<Expr>),
    /// An expression cut at a separator.
    Cut(Box<Expr>, String, At, Keep, Absent),
    /// An expression cut between two marks.
    Slice(Box<Expr>, Mark, Mark),
}

/// One part of a template.
#[derive(Clone, Debug)]
pub(crate) enum Piece {
    /// Text as written.
    Text(String),
    /// A hole, and the expression that fills it.
    Hole(Expr),
}

/// Returns every string of `lefts` followed by every string of `rights`.
fn pairs(lefts: &BTreeSet<String>, rights: &BTreeSet<String>) -> BTreeSet<String> {
    lefts
        .iter()
        .flat_map(|left| rights.iter().map(move |right| format!("{left}{right}")))
        .collect()
}

impl Expr {
    /// Returns every string that the expression can be, by enumeration:
    /// each operation is applied to every string, or every pair of strings,
    /// of what it is applied to.
    pub(crate) fn exact(&self) -> BTreeSet<String> {
        let one = |text: &str| BTreeSet::from([text.to_owned()]);
        match self {
            Self::Literal(text) => one(text),
            Self::Unknown(strings) => strings.clone(),
            Self::Nothing => BTreeSet::new(),
            Self::Join(left, right) => left.exact().union(&right.exact()).cloned().collect(),
            Self::Concat(left, right) => pairs(&left.exact(), &right.exact()),
            Self::Fill(pieces) => pieces.iter().fold(one(""), |made, piece| match piece {
                Piece::Text(text) => pairs(&made, &one(text)),
                Piece::Hole(hole) => pairs(&made, &hole.exact()),
            }),
            Self::Joined(separator, items) => {
                let Some((first, rest)) = items.split_first() else {
                    return one("");
                };
                let between = separator.exact();
                rest.iter().fold(first.exact(), |made, item| {
                    pairs(&pairs(&made, &between), &item.exact())
                })
            }
            Self::Cut(inner, separator, at, keep, absent) => inner
                .exact()
                .iter()
                .map(|text| exact::cut(text, separator, *at, *keep, *absent))
                .collect(),
            Self::Slice(inner, from, to) => inner
                .exact()
                .iter()
                .map(|text| exact::slice(text, *from, *to))
                .collect(),
        }
    }

    /// Returns the expression's value in `domain`, and counts each
    /// operation in `census`. An unknown operand is the value of any
    /// string: the domain is told nothing of it.
    pub(crate) fn folded(&self, domain: &impl Domain, census: &mut Census) -> Value {
        let width = domain.width();
        match self {
            Self::Literal(text) => {
                let value = domain.literal(text);
                census.operation("literal", &[], &value, width);
                value
            }
            Self::Unknown(strings) => {
                census.unknown(strings.len());
                Value::anything()
            }
            Self::Nothing => {
                census.saw("nothing");
                Value::nothing()
            }
            Self::Join(left, right) => {
                let (left, right) = (left.folded(domain, census), right.folded(domain, census));
                let value = domain.join(&left, &right);
                census.operation("join", &[&left, &right], &value, width);
                value
            }
            Self::Concat(left, right) => {
                let (left, right) = (left.folded(domain, census), right.folded(domain, census));
                let value = domain.concat(&left, &right);
                census.operation("concat", &[&left, &right], &value, width);
                value
            }
            Self::Fill(pieces) => filled(pieces, domain, census),
            Self::Joined(separator, items) => {
                let separator = separator.folded(domain, census);
                let items: Vec<Value> = items
                    .iter()
                    .map(|item| item.folded(domain, census))
                    .collect();
                let value = domain.joined(&separator, &items);
                let mut operands: Vec<&Value> = items.iter().collect();
                operands.push(&separator);
                census.operation("joined", &operands, &value, width);
                value
            }
            Self::Cut(inner, separator, at, keep, absent) => {
                let inner = inner.folded(domain, census);
                let value = domain.cut(&inner, separator, *at, *keep, *absent);
                census.operation("cut", &[&inner], &value, width);
                census.cut(&inner, separator, (*at, *keep, *absent));
                value
            }
            Self::Slice(inner, from, to) => {
                let inner = inner.folded(domain, census);
                let value = domain.slice(&inner, *from, *to);
                census.operation("slice", &[&inner], &value, width);
                census.slice(&inner, *from, *to);
                value
            }
        }
    }
}

/// Returns a template's value in `domain`: each hole's value first, then
/// the template filled.
fn filled(pieces: &[Piece], domain: &impl Domain, census: &mut Census) -> Value {
    let holes: Vec<Option<Value>> = pieces
        .iter()
        .map(|piece| match piece {
            Piece::Text(_) => None,
            Piece::Hole(hole) => Some(hole.folded(domain, census)),
        })
        .collect();
    let parts: Vec<Part<'_>> = pieces
        .iter()
        .zip(&holes)
        .filter_map(|(piece, hole)| match piece {
            Piece::Text(text) => Some(Part::Text(text)),
            Piece::Hole(_) => hole.as_ref().map(Part::Hole),
        })
        .collect();
    let value = domain.fill(&parts);
    let operands: Vec<&Value> = holes.iter().flatten().collect();
    census.operation("fill", &operands, &value, domain.width());
    value
}
