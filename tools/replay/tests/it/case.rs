// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case checked whole: read into its two layers, its first judged on an implementation of the pages, its second read, and what the second waits for held to the pages and to the sketches of its prose.

use model::Implementation;
use replay::cases::{Layer, Sketch, Unread, raw_html, read, sketches};

use crate::first::{Held, first_layer};
use crate::pages::{Pages, uncited};
use crate::second::{Cited, Line, second_layer};

/// What a case that held gives: what its first layer compared, and its
/// command lines.
pub(crate) type Checked = (Held, Vec<Line>);

/// Returns what the case `text`, at `case`, gives on `implementation`, with
/// `pages` the pages that its second layer may wait for; or each of its
/// failures, a line of the case.
pub(crate) fn checked(
    case: &str,
    text: &str,
    implementation: &dyn Implementation,
    pages: &Pages,
) -> Result<Checked, Vec<String>> {
    let layers = read(text).map_err(|unread| vec![unread_at(case, &unread)])?;
    let held = first_layer(case, &layers.first, implementation);
    let second = second_layer(case, &layers.second).map_err(|fault| vec![fault]);
    let sketched = sketches(text);
    let mut cited = second.as_ref().map_or_else(
        |_| Vec::new(),
        |(waits, _)| {
            let mut failures = uncited(case, waits, pages);
            failures.extend(unmatched(case, waits, &sketched.cited));
            failures
        },
    );
    cited.extend(raw_html(text).iter().map(|line| {
        format!("{case}:{line}: A case holds no raw HTML, which a reader of its Markdown takes otherwise: write the line in Markdown.")
    }));
    cited.extend(sketched.otherwise.iter().map(|line| {
        format!("{case}:{line}: A sketch is written in bold as `**Sketch, <page> <number>:**`, and this text opens with the word `Sketch` otherwise.")
    }));
    match (held, second) {
        (Ok(held), Ok((_, lines))) if cited.is_empty() => Ok((held, lines)),
        (held, second) => Err(held
            .err()
            .unwrap_or_default()
            .into_iter()
            .chain(second.err().unwrap_or_default())
            .chain(cited)
            .collect()),
    }
}

/// Returns a failure for each sketch of the case's prose that `waits` does
/// not name, at the sketch's line, and for each of `waits` that no sketch
/// cites, at its own line: the two are one set.
fn unmatched(case: &str, waits: &[Cited], sketched: &[Sketch]) -> Vec<String> {
    let mut failures: Vec<String> = sketched
        .iter()
        .filter(|sketch| !waits.iter().any(|cited| cited.named == sketch.cited))
        .map(|sketch| {
            format!(
                "{case}:{}: A sketch cites `{}`, and the second layer's `waits_for` does not name it.",
                sketch.line, sketch.cited
            )
        })
        .collect();
    failures.extend(
        waits
            .iter()
            .filter(|cited| !sketched.iter().any(|sketch| sketch.cited == cited.named))
            .map(|cited| {
                format!(
                    "{case}:{}: `waits_for` names `{}`, and no sketch of the case's prose cites it.",
                    cited.at, cited.named
                )
            }),
    );
    failures
}

/// Returns the failure of a case that could not be read into its two layers.
fn unread_at(case: &str, unread: &Unread) -> String {
    let named = |layer: &Layer| match layer {
        Layer::First => "first layer, `toml layer-1`",
        Layer::Second => "second layer, `toml layer-2`",
    };
    match unread {
        Unread::Empty => format!("{case}:1: The case holds nothing."),
        Unread::Missing(layer) => {
            format!("{case}:1: The case holds no block of its {}.", named(layer))
        }
        Unread::Twice(layer, line) => format!(
            "{case}:{line}: The case holds a second block of its {}.",
            named(layer)
        ),
    }
}
