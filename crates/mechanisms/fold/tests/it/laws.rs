// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each law as a function of any domain: it draws its cases from a range of seeds, and says what broke it first.

use std::ops::Range;

use fastrand::Rng;
use ordy_fold::{Absent, At, Keep, Mark, Part, Shape, Value, Width};

use crate::census::Census;
use crate::domain::Domain;
use crate::random::{below, drawn, mark, separator, sides, text, value};

/// What a law gives: nothing where it held on every case, and else the
/// first case that broke it.
pub(crate) type Held = Result<(), String>;

/// Folding approximates in one direction: a value admits every string that
/// its expression can be. For each seed an expression is drawn, every
/// string that it can be is enumerated, and its value in the domain is
/// asked each. Returns what the run drew.
pub(crate) fn a_value_admits_every_string_of_its_expression(
    domain: &impl Domain,
    seeds: Range<u64>,
) -> Result<Census, String> {
    let mut census = Census::default();
    for seed in seeds {
        let tree = drawn(&mut Rng::with_seed(seed), domain.width(), &mut census);
        let value = tree.folded(domain, &mut census);
        if let Some(missed) = tree.exact().iter().find(|text| !value.admits(text)) {
            return Err(format!(
                "seed {seed}: {tree:?} can be {missed:?}, which {value:?} does not admit"
            ));
        }
    }
    Ok(census)
}

/// A join is at least each of its sides.
pub(crate) fn a_join_is_at_least_each_side(domain: &impl Domain, seeds: Range<u64>) -> Held {
    for seed in seeds {
        let rng = &mut Rng::with_seed(seed);
        let (one, other) = (value(rng, domain.width()), value(rng, domain.width()));
        let join = domain.join(&one, &other);
        if !domain.at_most(&one, &join) || !domain.at_most(&other, &join) {
            return Err(format!(
                "seed {seed}: the join of {one:?} and {other:?} is {join:?}"
            ));
        }
    }
    Ok(())
}

/// A join is the least value of its width that is at least both sides:
/// it is at most every such value. For each seed a value is drawn, and two
/// values that are at most it, made without a join of their own.
pub(crate) fn a_join_is_at_most_every_value_above_both(
    domain: &impl Domain,
    seeds: Range<u64>,
) -> Held {
    for seed in seeds {
        let rng = &mut Rng::with_seed(seed);
        let above = value(rng, domain.width());
        let (one, other) = (
            below(rng, &above, domain.width()),
            below(rng, &above, domain.width()),
        );
        if !one.at_most(&above) || !other.at_most(&above) {
            return Err(format!(
                "seed {seed}: the strategy gave {one:?} and {other:?} for {above:?}"
            ));
        }
        let join = domain.join(&one, &other);
        if !domain.at_most(&join, &above) {
            return Err(format!(
                "seed {seed}: the join of {one:?} and {other:?} is {join:?}, past {above:?}"
            ));
        }
    }
    Ok(())
}

/// What an operation is applied with, beside the value under test.
struct With {
    /// Another operand.
    other: Value,
    /// A text of a template.
    text: String,
    /// A cut's separator and its three choices.
    cut: (String, At, Keep, Absent),
    /// The two marks of a cut between marks.
    marks: (Mark, Mark),
}

/// Returns what an operation is applied with, drawn for `width`.
fn with(rng: &mut Rng, width: Width) -> With {
    let (at, keep, absent) = sides(rng);
    With {
        other: value(rng, width),
        text: text(rng, &mut Census::default()),
        cut: (separator(rng), at, keep, absent),
        marks: (mark(rng), mark(rng)),
    }
}

/// Returns each operation of the domain applied to `value`, as each of
/// the operation's operands in turn, under the operation's name.
fn applied(domain: &impl Domain, value: &Value, with: &With) -> [(&'static str, Value); 9] {
    let (other, text) = (&with.other, with.text.as_str());
    let (separator, at, keep, absent) = &with.cut;
    let template = [
        Part::Text(text),
        Part::Hole(value),
        Part::Hole(other),
        Part::Text(text),
    ];
    let items = [value.clone(), other.clone(), value.clone()];
    [
        ("join, on the left", domain.join(value, other)),
        ("join, on the right", domain.join(other, value)),
        ("concat, on the left", domain.concat(value, other)),
        ("concat, on the right", domain.concat(other, value)),
        ("fill", domain.fill(&template)),
        ("joined, as an item", domain.joined(other, &items)),
        (
            "joined, as the separator",
            domain.joined(value, &[other.clone(), other.clone()]),
        ),
        ("cut", domain.cut(value, separator, *at, *keep, *absent)),
        ("slice", domain.slice(value, with.marks.0, with.marks.1)),
    ]
}

/// Every operation is monotone: applied to a value that is at most
/// another, it gives a value that is at most what it gives of the other.
pub(crate) fn every_operation_is_monotone(domain: &impl Domain, seeds: Range<u64>) -> Held {
    for seed in seeds {
        let rng = &mut Rng::with_seed(seed);
        let above = value(rng, domain.width());
        let under = below(rng, &above, domain.width());
        if !under.at_most(&above) {
            return Err(format!(
                "seed {seed}: the strategy gave {under:?} for {above:?}"
            ));
        }
        let with = with(rng, domain.width());
        let pairs = applied(domain, &under, &with)
            .into_iter()
            .zip(applied(domain, &above, &with));
        for ((name, less), (_, more)) in pairs {
            if !domain.at_most(&less, &more) {
                return Err(format!(
                    "seed {seed}: {name} of {under:?} is {less:?}, and of {above:?} is {more:?}"
                ));
            }
        }
    }
    Ok(())
}

/// Returns whether `value` stands within `width`: no more known strings
/// than it holds, and no known string, prefix or suffix of more characters.
pub(crate) fn fits(value: &Value, width: Width) -> bool {
    let short = |text: &str| text.chars().count() <= width.length();
    let ends = match value.shape() {
        Shape::Open { prefix, suffix } => short(prefix) && short(suffix),
        Shape::Nothing | Shape::Exact(_) | Shape::Several(_) | Shape::Anything => true,
    };
    ends && value.strings().count() <= width.strings() && value.strings().all(short)
}

/// Every result of an operation stands within the domain's width.
pub(crate) fn every_result_fits_the_width(domain: &impl Domain, seeds: Range<u64>) -> Held {
    for seed in seeds {
        let rng = &mut Rng::with_seed(seed);
        let value = value(rng, domain.width());
        let with = with(rng, domain.width());
        for (name, result) in applied(domain, &value, &with) {
            if !fits(&result, domain.width()) {
                return Err(format!("seed {seed}: {name} of {value:?} is {result:?}"));
            }
        }
    }
    Ok(())
}

/// Returns every text of up to `length` characters of `a`, `b`, `.` and
/// `é`, the shorter first.
pub(crate) fn texts(length: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut last = all.clone();
    for _ in 0..length {
        last = last
            .iter()
            .flat_map(|text| ['a', 'b', '.', 'é'].map(|next| format!("{text}{next}")))
            .collect();
        all.extend(last.iter().cloned());
    }
    all
}

/// The domain's order is an order, and says what the values admit: a value
/// is at most itself; two values that are each at most the other are one
/// value; a value at most a second that is at most a third is at most the
/// third; and a value that is at most another admits no text that the
/// other does not, of the texts of up to four characters of `a`, `b`, `.`
/// and `é`.
pub(crate) fn the_order_is_an_order_of_what_values_admit(
    domain: &impl Domain,
    seeds: Range<u64>,
) -> Held {
    let texts = texts(4);
    let width = domain.width();
    for seed in seeds {
        let rng = &mut Rng::with_seed(seed);
        let (top, apart) = (value(rng, width), value(rng, width));
        let middle = below(rng, &top, width);
        let bottom = below(rng, &middle, width);
        if !(domain.at_most(&top, &top) && domain.at_most(&apart, &apart)) {
            return Err(format!(
                "seed {seed}: {top:?} or {apart:?} is not at most itself"
            ));
        }
        if domain.at_most(&top, &apart) && domain.at_most(&apart, &top) && top != apart {
            return Err(format!(
                "seed {seed}: {top:?} and {apart:?} are each at most the other"
            ));
        }
        if !(bottom.at_most(&middle) && middle.at_most(&top)) {
            return Err(format!(
                "seed {seed}: the strategy gave {bottom:?}, {middle:?} for {top:?}"
            ));
        }
        if !domain.at_most(&bottom, &top) {
            return Err(format!(
                "seed {seed}: {bottom:?} is not at most {top:?}, through {middle:?}"
            ));
        }
        for (less, more) in [
            (&bottom, &middle),
            (&middle, &top),
            (&top, &apart),
            (&apart, &top),
        ] {
            let missed = texts
                .iter()
                .find(|text| less.admits(text) && !more.admits(text));
            if let (true, Some(text)) = (domain.at_most(less, more), missed) {
                return Err(format!(
                    "seed {seed}: {less:?} is at most {more:?}, which does not admit {text:?}"
                ));
            }
        }
    }
    Ok(())
}
