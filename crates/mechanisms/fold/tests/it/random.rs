// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seeded strategies: a text, an expression, a value within a width, and a value that is at most another.

use fastrand::Rng;
use ordy_fold::{Absent, At, Keep, Mark, Part, Shape, Value, Width};

use crate::census::{
    A_DRAWN_TEXT_PAST_ASCII, A_GRID, A_LEAF_S_KIN, A_POOL_TEXT_PAST_ASCII, A_TREE_S_KIN, Census,
};
use crate::domain::Kept;
use crate::tree::{Expr, Piece};

/// The characters that a text is drawn from: `a`, `b` and `.`, of one
/// byte; `é`, of two; `中`, of three; `𝄞`, of four; and the combining
/// acute accent, a character of its own, of two.
pub(crate) const ALPHABET: [char; 7] = ['a', 'b', '.', 'é', '中', '𝄞', '\u{301}'];

/// Texts that share starts and ends, so that a join past a width leaves a
/// prefix or a suffix often: sixteen over `a`, `b` and `.`, and eleven that
/// hold a character of more than one byte.
const POOL: [&str; 27] = [
    "", "a", "b", ".", "a.", "a.a", "a.b", "ab", "ba", "b.a", "aa", "..", "a.a.", "aba", ".a",
    "b.b", "é", "é.", "é.a", "a.é", "é中", "中", "a𝄞", "𝄞", "é.𝄞", "e\u{301}", "\u{301}",
];

/// The separators that a cut is drawn with: the empty one; five over `a`,
/// `b` and `.` that do not overlap themselves; three that do, `..`, `aa`
/// and `.a.`; and four that hold a character of more than one byte.
const SEPARATORS: [&str; 13] = [
    "", ".", "a", "a.", "ab", "b.", "..", "aa", ".a.", "é", "é.", "中", "\u{301}",
];

/// Returns a text: three times in four one of [`POOL`], and else up to
/// three characters of [`ALPHABET`]. `census` counts each text past ASCII
/// by which of the two drew it.
pub(crate) fn text(rng: &mut Rng, census: &mut Census) -> String {
    let (text, drew) = if rng.u8(0..4) == 0 {
        let drawn = (0..rng.usize(0..=3)).map(|_| rng.choice(ALPHABET).unwrap_or('.'));
        (drawn.collect::<String>(), A_DRAWN_TEXT_PAST_ASCII)
    } else {
        (
            rng.choice(POOL).unwrap_or("").to_owned(),
            A_POOL_TEXT_PAST_ASCII,
        )
    };
    if !text.is_ascii() {
        census.saw(drew);
    }
    text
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

/// Returns a mark, up to four characters from either end.
pub(crate) fn mark(rng: &mut Rng) -> Mark {
    let count = rng.usize(0..=4);
    if rng.bool() {
        Mark::Start(count)
    } else {
        Mark::End(count)
    }
}

/// Returns a join of two to four literals that share their start and
/// their end: each is one lead, one of five middles and one tail, no
/// middle twice. So a width of fewer strings leaves a prefix, a suffix or
/// both; and with the empty lead and the empty tail, anything.
fn kin(rng: &mut Rng) -> Expr {
    let lead = rng.choice(["", "", "a", "a.", "ab.", "é."]).unwrap_or("");
    let tail = rng
        .choice(["", "", ".b", "a", "中", "\u{301}"])
        .unwrap_or("");
    let mut middles = ["", "a", "b", ".", "é"];
    rng.shuffle(&mut middles);
    middles
        .into_iter()
        .take(rng.usize(2..=4))
        .map(|middle| Expr::Literal(format!("{lead}{middle}{tail}")))
        .reduce(|made, next| Expr::Join(Box::new(made), Box::new(next)))
        .unwrap_or(Expr::Nothing)
}

/// Returns an unknown operand that is really up to two texts: none, one or
/// two are drawn, each as often, and two draws of one text are one text.
fn unknown(rng: &mut Rng, census: &mut Census) -> Expr {
    Expr::Unknown((0..rng.usize(0..=2)).map(|_| text(rng, census)).collect())
}

/// Returns an expression with no operand of its own to draw: five times in
/// ten a literal, three times an unknown operand that is really up to two
/// texts, once a join of kin literals, and once the expression of no string.
fn leaf(rng: &mut Rng, census: &mut Census) -> Expr {
    match rng.u8(0..10) {
        0..=4 => Expr::Literal(text(rng, census)),
        5..=7 => unknown(rng, census),
        8 => {
            census.saw(A_LEAF_S_KIN);
            kin(rng)
        }
        _ => Expr::Nothing,
    }
}

/// Returns an expression whose strings are not known, and whose two ends
/// are: a start, an unknown operand that is really up to two texts, and an
/// end, in one template. So a cut of it meets its separator within an end,
/// across one, or in the far end alone, often.
fn ended(rng: &mut Rng, census: &mut Census) -> Expr {
    Expr::Fill(vec![
        Piece::Text(text(rng, census)),
        Piece::Hole(unknown(rng, census)),
        Piece::Text(text(rng, census)),
    ])
}

/// Returns an expression of at most `depth` operations one above the
/// other, each operation drawn with a weight: two in sixteen each for the
/// join, the concatenation, the template, the cut at a separator, the cut
/// between two marks, a join of kin literals and a cut of an expression of
/// two known ends, one for the sequence, and one for a leaf. Two operands
/// that are combined hold one such operation each at most, so that the
/// strings of a tree stay few enough to enumerate. `census` counts each
/// join of kin literals by what drew it.
pub(crate) fn tree(rng: &mut Rng, depth: usize, census: &mut Census) -> Expr {
    let Some(below) = depth.checked_sub(1) else {
        return leaf(rng, census);
    };
    let side = |rng: &mut Rng, census: &mut Census| Box::new(tree(rng, below.min(1), census));
    match rng.u8(0..16) {
        0 | 1 => Expr::Join(side(rng, census), side(rng, census)),
        2 | 3 => Expr::Concat(side(rng, census), side(rng, census)),
        4 | 5 => Expr::Fill(
            (0..rng.usize(0..=3))
                .map(|_| {
                    if rng.bool() {
                        Piece::Text(text(rng, census))
                    } else {
                        Piece::Hole(leaf(rng, census))
                    }
                })
                .collect(),
        ),
        6 => Expr::Joined(
            Box::new(leaf(rng, census)),
            (0..rng.usize(0..=3)).map(|_| leaf(rng, census)).collect(),
        ),
        7 | 8 => {
            let (at, keep, absent) = sides(rng);
            Expr::Cut(
                Box::new(tree(rng, below, census)),
                separator(rng),
                at,
                keep,
                absent,
            )
        }
        9 | 10 => Expr::Slice(Box::new(tree(rng, below, census)), mark(rng), mark(rng)),
        11 | 12 => {
            census.saw(A_TREE_S_KIN);
            kin(rng)
        }
        13 => {
            let (at, keep, absent) = sides(rng);
            Expr::Cut(
                Box::new(ended(rng, census)),
                separator(rng),
                at,
                keep,
                absent,
            )
        }
        14 => Expr::Slice(Box::new(ended(rng, census)), mark(rng), mark(rng)),
        _ => leaf(rng, census),
    }
}

/// Returns the join of one fewer than `side`, `side` or one more than
/// `side` literals, each `lead`, then two of the four characters `a`, `b`,
/// `c` and `.`, then `tail`, no literal twice.
fn wide(rng: &mut Rng, lead: &str, tail: &str, side: usize) -> Expr {
    let mut ends: Vec<String> = "abc."
        .chars()
        .flat_map(|one| {
            "abc."
                .chars()
                .map(move |other| format!("{lead}{one}{other}{tail}"))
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
/// or more than a width of that many. Its left strings share the lead `a`,
/// `a.` or, twice in four, none; its right strings the tail `b`, `.é` or,
/// twice in four, none: so past the width it is a prefix, a suffix alone,
/// or anything.
fn grid(rng: &mut Rng, side: usize) -> Expr {
    let lead = rng.choice(["", "", "a", "a."]).unwrap_or("");
    let tail = rng.choice(["", "", "b", ".é"]).unwrap_or("");
    Expr::Concat(
        Box::new(wide(rng, lead, "", side)),
        Box::new(wide(rng, "", tail, side)),
    )
}

/// Returns an expression for a width: a tree of at most three operations
/// one above the other; and, for a width of 16 to 225 strings, once in
/// three a grid about as large as the width, alone, cut, or joined with a
/// leaf, so that a result of exactly the width's strings and the fall past
/// it are drawn often there too. `census` counts each grid, and each join
/// of kin literals.
pub(crate) fn drawn(rng: &mut Rng, width: Width, census: &mut Census) -> Expr {
    let side = width.strings().isqrt();
    if !(4..=15).contains(&side) || rng.u8(0..3) != 0 {
        return tree(rng, 3, census);
    }
    census.saw(A_GRID);
    let grid = Box::new(grid(rng, side));
    match rng.u8(0..4) {
        0 => {
            let (at, keep, absent) = sides(rng);
            Expr::Cut(grid, separator(rng), at, keep, absent)
        }
        1 => Expr::Join(grid, Box::new(leaf(rng, census))),
        _ => *grid,
    }
}

/// Returns a value within `width`: what a drawn expression is in the
/// crate's own domain.
pub(crate) fn value(rng: &mut Rng, width: Width) -> Value {
    let unread = &mut Census::default();
    drawn(rng, width, unread).folded(&Kept(width), unread)
}

/// Returns the value of `texts` joined within `width`.
pub(crate) fn known<'a>(texts: impl IntoIterator<Item = &'a str>, width: Width) -> Value {
    texts.into_iter().fold(Value::nothing(), |made, text| {
        made.join(&Value::literal(text, width), width)
    })
}

/// Returns a value that is meant to be at most `above`: some of its known
/// strings; or, for an open value and for anything, itself, an open value
/// with longer ends, or known strings that start with its prefix and end
/// with its suffix.
pub(crate) fn below(rng: &mut Rng, above: &Value, width: Width) -> Value {
    match above.shape() {
        Shape::Nothing => Value::nothing(),
        Shape::Exact(_) if rng.bool() => Value::nothing(),
        Shape::Exact(_) => above.clone(),
        Shape::Several(strings) => known(
            strings.iter().map(String::as_str).filter(|_| rng.bool()),
            width,
        ),
        Shape::Open { prefix, suffix } => within(rng, above, (prefix, suffix), width),
        Shape::Anything => within(rng, above, ("", ""), width),
    }
}

/// Returns a value that is meant to be at most the value `above` of the
/// two `ends`.
fn within(rng: &mut Rng, above: &Value, ends: (&str, &str), width: Width) -> Value {
    let (prefix, suffix) = ends;
    match rng.u8(0..3) {
        0 => above.clone(),
        1 => {
            let (start, end) = (
                format!("{prefix}{}", text(rng, &mut Census::default())),
                format!("{}{suffix}", text(rng, &mut Census::default())),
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
    shared.push(format!(
        "{prefix}{}{suffix}",
        text(rng, &mut Census::default())
    ));
    shared.swap_remove(rng.usize(0..shared.len()))
}
