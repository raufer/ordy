// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seeded strategies: a text, an expression, a value within a width, and a value that is at most another.

use fastrand::Rng;
use importa_fold::{Absent, At, Edge, Keep, Kind, Part, Value, Width};

use crate::census::Census;
use crate::domain::Kept;
use crate::tree::{Expr, Piece};

/// Texts over three characters that share starts and ends, so that a join
/// past a width leaves a prefix or a suffix often.
const POOL: [&str; 16] = [
    "", "a", "b", ".", "a.", "a.a", "a.b", "ab", "ba", "b.a", "aa", "..", "a.a.", "aba", ".a",
    "b.b",
];

/// The separators that a cut is drawn with: the empty one, one of one
/// character and three of two.
const SEPARATORS: [&str; 6] = ["", ".", "a", "a.", "ab", ".."];

/// Returns a text: three times in four one of [`POOL`], and else up to
/// three characters of `a`, `b` and `.`.
pub(crate) fn text(rng: &mut Rng) -> String {
    if rng.u8(0..4) == 0 {
        return (0..rng.usize(0..=3))
            .map(|_| rng.choice(['a', 'b', '.']).unwrap_or('.'))
            .collect();
    }
    rng.choice(POOL).unwrap_or("").to_owned()
}

/// Returns a separator, one of [`SEPARATORS`].
pub(crate) fn separator(rng: &mut Rng) -> String {
    rng.choice(SEPARATORS).unwrap_or("").to_owned()
}

/// Returns an occurrence, a side and what an absent separator gives.
pub(crate) fn sides(rng: &mut Rng) -> (At, Keep, Absent) {
    (
        if rng.bool() { At::First } else { At::Last },
        if rng.bool() {
            Keep::Before
        } else {
            Keep::After
        },
        if rng.bool() {
            Absent::Whole
        } else {
            Absent::Empty
        },
    )
}

/// Returns a place, up to four characters from either end.
pub(crate) fn edge(rng: &mut Rng) -> Edge {
    let count = rng.usize(0..=4);
    if rng.bool() {
        Edge::Start(count)
    } else {
        Edge::End(count)
    }
}

/// Returns a join of two to four literals that share their start and
/// their end: each is one lead, one of four middles and one tail, no
/// middle twice. So a width of fewer strings leaves a prefix, a suffix or
/// both; and with the empty lead, anything.
fn kin(rng: &mut Rng) -> Expr {
    let lead = rng.choice(["", "a", "a.", "ab."]).unwrap_or("");
    let tail = rng.choice(["", ".b", "a"]).unwrap_or("");
    let mut middles = ["", "a", "b", "."];
    rng.shuffle(&mut middles);
    middles
        .into_iter()
        .take(rng.usize(2..=4))
        .map(|middle| Expr::Literal(format!("{lead}{middle}{tail}")))
        .reduce(|made, next| Expr::Join(Box::new(made), Box::new(next)))
        .unwrap_or(Expr::Nothing)
}

/// Returns an expression with no operand of its own to draw: five times in
/// ten a literal, three times an unknown operand that is really up to two
/// texts, once a join of kin literals, and once the expression of no string.
fn leaf(rng: &mut Rng) -> Expr {
    match rng.u8(0..10) {
        0..=4 => Expr::Literal(text(rng)),
        5..=7 => Expr::Unknown((0..rng.usize(0..=2)).map(|_| text(rng)).collect()),
        8 => kin(rng),
        _ => Expr::Nothing,
    }
}

/// Returns an expression of at most `depth` operations one above the
/// other, each operation drawn with a weight: two in fourteen each for the
/// join, the concatenation, the template, the cut at a separator, the cut
/// between two places and a join of kin literals, one for the sequence,
/// and one for a leaf. Two operands that are combined hold one such
/// operation each at most, so that the strings of a tree stay few enough
/// to enumerate.
pub(crate) fn tree(rng: &mut Rng, depth: usize) -> Expr {
    let Some(below) = depth.checked_sub(1) else {
        return leaf(rng);
    };
    let side = |rng: &mut Rng| Box::new(tree(rng, below.min(1)));
    match rng.u8(0..14) {
        0 | 1 => Expr::Join(side(rng), side(rng)),
        2 | 3 => Expr::Concat(side(rng), side(rng)),
        4 | 5 => Expr::Fill(
            (0..rng.usize(0..=3))
                .map(|_| {
                    if rng.bool() {
                        Piece::Text(text(rng))
                    } else {
                        Piece::Hole(leaf(rng))
                    }
                })
                .collect(),
        ),
        6 => Expr::Joined(
            Box::new(leaf(rng)),
            (0..rng.usize(0..=3)).map(|_| leaf(rng)).collect(),
        ),
        7 | 8 => {
            let (at, keep, absent) = sides(rng);
            Expr::Cut(Box::new(tree(rng, below)), separator(rng), at, keep, absent)
        }
        9 | 10 => Expr::Slice(Box::new(tree(rng, below)), edge(rng), edge(rng)),
        11 | 12 => kin(rng),
        _ => leaf(rng),
    }
}

/// Returns the join of one fewer than `side`, `side` or one more than
/// `side` literals, each `lead` and then two of the four characters `a`,
/// `b`, `c` and `.`, no literal twice.
fn wide(rng: &mut Rng, lead: &str, side: usize) -> Expr {
    let mut ends: Vec<String> = "abc."
        .chars()
        .flat_map(|one| {
            "abc."
                .chars()
                .map(move |other| format!("{lead}{one}{other}"))
        })
        .collect();
    rng.shuffle(&mut ends);
    ends.truncate(side - 1 + rng.usize(0..3));
    ends.into_iter()
        .map(Expr::Literal)
        .reduce(|made, next| Expr::Join(Box::new(made), Box::new(next)))
        .unwrap_or(Expr::Nothing)
}

/// Returns a concatenation of two wide joins whose pairs are all distinct,
/// so that it holds about `side` times `side` strings: fewer than, exactly
/// or more than a width of that many. Its left strings share the start
/// `a`, `a.` or none.
fn grid(rng: &mut Rng, side: usize) -> Expr {
    let lead = rng.choice(["", "a", "a."]).unwrap_or("");
    Expr::Concat(
        Box::new(wide(rng, lead, side)),
        Box::new(wide(rng, "", side)),
    )
}

/// Returns an expression for a width: a tree of at most three operations
/// one above the other; and, for a width of 16 to 225 strings, once in
/// three a grid about as large as the width, alone, cut, or joined with a
/// leaf, so that the width's edge and the fall past it are drawn often
/// there too.
pub(crate) fn drawn(rng: &mut Rng, width: Width) -> Expr {
    let side = width.strings().isqrt();
    if !(4..=15).contains(&side) || rng.u8(0..3) != 0 {
        return tree(rng, 3);
    }
    let grid = Box::new(grid(rng, side));
    match rng.u8(0..4) {
        0 => {
            let (at, keep, absent) = sides(rng);
            Expr::Cut(grid, separator(rng), at, keep, absent)
        }
        1 => Expr::Join(grid, Box::new(leaf(rng))),
        _ => *grid,
    }
}

/// Returns a value within `width`: what a drawn expression is in the
/// crate's own domain.
pub(crate) fn value(rng: &mut Rng, width: Width) -> Value {
    drawn(rng, width).folded(&Kept(width), &mut Census::default())
}

/// Returns the value of `texts` joined within `width`.
pub(crate) fn known<'a>(texts: impl IntoIterator<Item = &'a str>, width: Width) -> Value {
    texts.into_iter().fold(Value::nothing(), |made, text| {
        made.join(&Value::literal(text, width), width)
    })
}

/// Returns a value that is meant to be at most `above`: some of its known
/// strings; or, for an open value, itself, an open value with longer ends,
/// or known strings that start with its prefix and end with its suffix.
pub(crate) fn below(rng: &mut Rng, above: &Value, width: Width) -> Value {
    match above.kind() {
        Kind::Nothing => Value::nothing(),
        Kind::Exact(_) if rng.bool() => Value::nothing(),
        Kind::Exact(_) => above.clone(),
        Kind::Several(strings) => known(
            strings.iter().map(String::as_str).filter(|_| rng.bool()),
            width,
        ),
        Kind::Prefix { prefix, suffix } => within(rng, above, (prefix, suffix), width),
        Kind::Anything { suffix } => within(rng, above, ("", suffix), width),
    }
}

/// Returns a value that is meant to be at most the open value `above` of
/// the two `ends`.
fn within(rng: &mut Rng, above: &Value, ends: (&str, &str), width: Width) -> Value {
    let (prefix, suffix) = ends;
    match rng.u8(0..3) {
        0 => above.clone(),
        1 => {
            let (start, end) = (
                format!("{prefix}{}", text(rng)),
                format!("{}{suffix}", text(rng)),
            );
            Value::fill(
                &[
                    Part::Text(&start),
                    Part::Hole(&Value::anything()),
                    Part::Text(&end),
                ],
                width,
            )
        }
        _ => {
            let members: Vec<String> = (0..rng.usize(0..=2).min(width.strings()))
                .map(|_| member(rng, prefix, suffix))
                .collect();
            known(members.iter().map(String::as_str), width)
        }
    }
}

/// Returns a string that starts with `prefix` and ends with `suffix`: the
/// two with a text between them, or, where the prefix ends as the suffix
/// starts, the two sharing those characters.
fn member(rng: &mut Rng, prefix: &str, suffix: &str) -> String {
    let ends: Vec<char> = suffix.chars().collect();
    let mut shared: Vec<String> = (1..=ends.len())
        .filter(|&count| prefix.ends_with(&ends.iter().take(count).collect::<String>()))
        .map(|count| format!("{prefix}{}", ends.iter().skip(count).collect::<String>()))
        .collect();
    shared.push(format!("{prefix}{}{suffix}", text(rng)));
    shared.swap_remove(rng.usize(0..shared.len()))
}
