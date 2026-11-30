// SPDX-License-Identifier: MIT OR Apache-2.0
//! Trees drawn from a seed whose links add about what the bound allows,
//! in paths or in bytes, a path or a byte to either side of it, and
//! trees whose links lead round.

use fastrand::Rng;
use ordy_ports::{Entry, Stands};

use super::small::entry;

/// Returns the entry of a link at the path that `text` spells, to
/// `target`.
fn link(text: String, target: &str) -> Option<Entry> {
    entry(text, Stands::Link(target.as_bytes().to_vec()))
}

/// What a tree drawn near the bound in paths holds.
pub(super) struct Stacked {
    /// The entries, in a drawn order.
    pub(super) entries: Vec<Entry>,
    /// Whether a nested tree stands in the folder that the links lead to.
    pub(super) nested: bool,
    /// How many paths the links would add together, with no bound.
    pub(super) would_add: usize,
}

/// Draws a tree whose links add about the bound's 10,000 paths: a folder
/// `box` of 100, 125, 200, 250, 500 or 1,000 entries, and as many links
/// to it at the top, `to000` on, as add 10,000 paths together. The folder
/// holds files and, drawn each one time in two, a nested tree, a link to
/// nothing and a link to one of its files, each in the place of a file.
/// Then, one time in three each, the folder holds one entry more, so
/// that the links pass the bound by as many paths as they are, or one
/// fewer; and, one time in four, one link more leads to it.
pub(super) fn stacked(rng: &mut Rng) -> Stacked {
    let nominal = rng.choice([100, 125, 200, 250, 500, 1_000]).unwrap_or(100);
    let held: usize = match rng.u8(..3) {
        0 => nominal + 1,
        1 => nominal - 1,
        _ => nominal,
    };
    let mut entries = Vec::new();
    let nested = rng.bool();
    if nested {
        entries.extend(entry("box/vendored", Stands::Nested));
    }
    if rng.bool() {
        entries.extend(link("box/gone".to_owned(), "absent"));
    }
    if rng.bool() {
        entries.extend(link("box/same.py".to_owned(), "f0000.py"));
    }
    for number in 0..held.saturating_sub(entries.len()) {
        entries.extend(entry(format!("box/f{number:04}.py"), Stands::File));
    }
    let links = 10_000 / nominal + usize::from(rng.u8(..4) == 0);
    for number in 0..links {
        entries.extend(link(format!("to{number:03}"), "box"));
    }
    rng.shuffle(&mut entries);
    Stacked {
        entries,
        nested,
        would_add: held * links,
    }
}

/// Draws a tree whose links add about the bound's 1,048,576 bytes: a
/// folder `w` of 1,024 files whose names hold 125 bytes, so that a path
/// under a link of two bytes holds 128, and eight links to it, `k0` to
/// `k7`, which add exactly the bound; then, one time in three each, one
/// name a byte longer, so that the eighth link passes the bound, or a
/// byte shorter. Returns the entries and how many bytes the links would
/// add together, with no bound.
pub(super) fn heavy(rng: &mut Rng) -> (Vec<Entry>, usize) {
    let (odd, digits) = match rng.u8(..3) {
        0 => (rng.usize(..1_024), 123),
        1 => (rng.usize(..1_024), 121),
        _ => (0, 122),
    };
    let mut entries = Vec::new();
    for number in 0..1_024 {
        let digits = if number == odd { digits } else { 122 };
        entries.extend(entry(format!("w/{number:0digits$}.py"), Stands::File));
    }
    for number in 0..8 {
        entries.extend(link(format!("k{number}"), "w"));
    }
    rng.shuffle(&mut entries);
    (entries, 8 * (1_023 * 128 + digits + 6))
}

/// Draws a tree whose links lead round: five to nine folders, named so
/// that the name of one in three opens the names of the two after it,
/// that each hold a file and a link to some of the others, and at times a
/// nested tree.
pub(super) fn round(rng: &mut Rng) -> Vec<Entry> {
    let named = |number: usize| {
        if number.is_multiple_of(3) {
            format!("d{number}")
        } else {
            format!("d{}x{number}", number - number % 3)
        }
    };
    let mut entries = Vec::new();
    let folders = rng.usize(5..10);
    for from in 0..folders {
        entries.extend(entry(format!("{}/f.py", named(from)), Stands::File));
        if rng.u8(..5) == 0 {
            entries.extend(entry(format!("{}/v", named(from)), Stands::Nested));
        }
        for to in (0..folders).filter(|to| *to != from) {
            if rng.u8(..10) < 6 {
                entries.extend(link(
                    format!("{}/to{to}", named(from)),
                    &format!("../{}", named(to)),
                ));
            }
        }
    }
    rng.shuffle(&mut entries);
    entries
}
