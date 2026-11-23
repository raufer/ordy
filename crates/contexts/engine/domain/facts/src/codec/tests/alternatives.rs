// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every alternative of every sum, by the index that minor 0 writes for it.
//! Each index is given by a `match` that names every alternative, so that an
//! alternative added anywhere, at the end too, stops this file from
//! building: an alternative added is a new major, and `VERSION` changes in
//! the change that adds an arm here.

use std::num::NonZeroU32;

use serde::Serialize;

use crate::{
    Body, Cap, Change, Clause, Defined, Extent, Guard, Imported, Origin, ParseStatus, VERSION,
    Version, Within,
};

/// Returns the first byte that the codec writes for `value`: the index of its alternative.
fn written<T: Serialize>(value: &T) -> u8 {
    postcard::to_allocvec(value).unwrap()[0]
}

/// Returns the index of `clause`.
const fn clause(clause: Clause) -> u8 {
    match clause {
        Clause::Try { .. } => 0,
        Clause::Except { .. } => 1,
        Clause::Else { .. } => 2,
        Clause::Finally => 3,
    }
}

/// Returns the index of `guard`.
const fn guard(guard: Guard) -> u8 {
    match guard {
        Guard::TypeChecking => 0,
        Guard::Try(_) => 1,
        Guard::If => 2,
        Guard::With => 3,
        Guard::For => 4,
        Guard::While => 5,
        Guard::Match => 6,
    }
}

/// Returns the index of `body`.
const fn body(body: &Body) -> u8 {
    match body {
        Body::Class { .. } => 0,
        Body::Function { .. } => 1,
        Body::Method { .. } => 2,
    }
}

/// Returns the index of `within`.
const fn within(within: &Within) -> u8 {
    match within {
        Within::Body(_) => 0,
        Within::Guard(_) => 1,
    }
}

/// Returns the index of `imported`.
const fn imported(imported: &Imported) -> u8 {
    match imported {
        Imported::Module { .. } => 0,
        Imported::Name { .. } => 1,
        Imported::Star { .. } => 2,
    }
}

/// Returns the index of `origin`.
const fn origin(origin: &Origin) -> u8 {
    match origin {
        Origin::Absolute { .. } => 0,
        Origin::Relative { .. } => 1,
    }
}

/// Returns the index of `parse`.
const fn parse(parse: &ParseStatus) -> u8 {
    match parse {
        ParseStatus::Valid => 0,
        ParseStatus::NotUtf8 { .. } => 1,
        ParseStatus::Invalid(_) => 2,
        ParseStatus::Encoded { .. } => 3,
    }
}

/// Returns the index of the other sums' alternatives, each by a match in full.
const fn others(cap: Cap, defined: Defined, change: Change, extent: Extent) -> [u8; 4] {
    let cap = match cap {
        Cap::Depth { .. } => 0,
    };
    let defined = match defined {
        Defined::Class => 0,
        Defined::Function => 1,
        Defined::Assignment => 2,
    };
    let change = match change {
        Change::Sets => 0,
        Change::Extends => 1,
        Change::Removes => 2,
        Change::Deletes => 3,
    };
    let extent = match extent {
        Extent::Whole => 0,
        Extent::Partial => 1,
    };
    [cap, defined, change, extent]
}

/// Returns, for every alternative of `Clause`, `Guard`, `Body` and
/// `Within`, in the order that its type declares, the first byte that the
/// codec writes for it and the index that this file's matches give it.
fn where_a_statement_stands() -> Vec<(u8, u8)> {
    let clauses = [
        Clause::Try { finally: false },
        Clause::Try { finally: true },
        Clause::Except { finally: false },
        Clause::Except { finally: true },
        Clause::Else { finally: false },
        Clause::Else { finally: true },
        Clause::Finally,
    ];
    let guards = [
        Guard::TypeChecking,
        Guard::Try(Clause::Finally),
        Guard::If,
        Guard::With,
        Guard::For,
        Guard::While,
        Guard::Match,
    ];
    let bodies = [
        Body::Class {
            name: String::new(),
        },
        Body::Function {
            name: String::new(),
        },
        Body::Method {
            name: String::new(),
        },
    ];
    let withins = [Within::Body(bodies[0].clone()), Within::Guard(Guard::If)];

    let mut seen: Vec<(u8, u8)> = Vec::new();
    seen.extend(clauses.map(|value| (written(&value), clause(value))));
    seen.extend(guards.map(|value| (written(&value), guard(value))));
    seen.extend(bodies.iter().map(|value| (written(value), body(value))));
    seen.extend(withins.iter().map(|value| (written(value), within(value))));
    seen
}

/// Returns, for every alternative of `Imported`, `Origin`, `ParseStatus`,
/// `Cap`, `Defined`, `Change` and `Extent`, in that order and each in the
/// order that its type declares, the first byte that the codec writes for
/// it and the index that this file's matches give it.
fn what_a_file_says() -> Vec<(u8, u8)> {
    let origins = [
        Origin::Absolute {
            module: String::new(),
        },
        Origin::Relative {
            level: NonZeroU32::MIN,
            module: None,
        },
    ];
    let importeds = [
        Imported::Module {
            module: String::new(),
            alias: None,
        },
        Imported::Name {
            origin: origins[0].clone(),
            name: String::new(),
            alias: None,
        },
        Imported::Star {
            origin: origins[0].clone(),
        },
    ];
    let parses = [
        ParseStatus::Valid,
        ParseStatus::NotUtf8 { offset: 0 },
        ParseStatus::Invalid(Vec::new()),
        ParseStatus::Encoded {
            encoding: String::new(),
        },
    ];
    let cap = Cap::Depth {
        bound: 0,
        line: NonZeroU32::MIN,
    };
    let rest = [
        (cap, Defined::Class, Change::Sets, Extent::Whole),
        (cap, Defined::Function, Change::Extends, Extent::Partial),
        (cap, Defined::Assignment, Change::Removes, Extent::Whole),
        (cap, Defined::Assignment, Change::Deletes, Extent::Partial),
    ];

    let mut seen: Vec<(u8, u8)> = Vec::new();
    seen.extend(
        importeds
            .iter()
            .map(|value| (written(value), imported(value))),
    );
    seen.extend(origins.iter().map(|value| (written(value), origin(value))));
    seen.extend(parses.iter().map(|value| (written(value), parse(value))));
    for (cap, defined, change, extent) in rest {
        let wrote = [
            written(&cap),
            written(&defined),
            written(&change),
            written(&extent),
        ];
        seen.extend(wrote.into_iter().zip(others(cap, defined, change, extent)));
    }
    seen
}

/// Every alternative of every sum is written as the index that minor 0 gives it, in the order that its type declares.
///
/// Scenario: every alternative of each of the eleven sums is encoded alone, and its first byte is read beside the index that this file's matches give it.
///
/// Expected behavior:
/// - the version that the indices belong to is 2.0;
/// - `Clause` writes 0 to 3, each of the first three with and without a `finally`, `Guard` 0 to 6, `Body` 0 to 2, `Within` 0 and 1, `Imported` 0 to 2, `Origin` 0 and 1, `ParseStatus` 0 to 3, `Cap` 0, `Defined` 0 to 2, `Change` 0 to 3 and `Extent` 0 and 1, each its match's index.
#[test]
fn every_alternative_of_every_sum_is_written_as_the_index_that_minor_0_gives_it() {
    let mut seen = where_a_statement_stands();
    seen.extend(what_a_file_says());

    assert_eq!(VERSION, Version { major: 2, minor: 0 });
    let indices: Vec<u8> = seen.iter().map(|(_, index)| *index).collect();
    assert_eq!(
        indices,
        [
            0, 0, 1, 1, 2, 2, 3, 0, 1, 2, 3, 4, 5, 6, 0, 1, 2, 0, 1, 0, 1, 2, 0, 1, 0, 1, 2, 3, 0,
            0, 0, 0, 0, 1, 1, 1, 0, 2, 2, 0, 0, 2, 3, 1
        ]
    );
    for (wrote, index) in &seen {
        assert_eq!(wrote, index);
    }
}
