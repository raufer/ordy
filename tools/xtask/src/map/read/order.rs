// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the map's sections to the one order that the map's first comment
//! states: the rows, then the contexts, then the layers, each in the order
//! of its list; then the crates, by row in the order of `rows`, a context's
//! crates by their context and their layer in the orders of `contexts` and
//! `layers`, and by name within one row or one layer; then the tools, by
//! name.
//!
//! The sections that stay are a longest run of them, in the text's order,
//! that keeps the map's order; of several such runs, the one that keeps the
//! earliest sections. Each other section is the fewest that must move, and
//! is a fault at its own line: it names a section above it that comes after
//! it, or else one below it that comes before it, and its fix names where it
//! goes among the sections that stay. So one section moved is one fault,
//! however many it passed. A section whose name no list holds, and a
//! crate's at no crate's place, have no place in the order: the map read
//! whole refuses each of them instead.

use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::map::table::{Listed, Table, fault};
use crate::map::whole::is_place;

/// The kinds of section, in their order.
const KINDS: [&str; 5] = ["row", "context", "layer", "crate", "tool"];

/// Where a section comes in the order: its kind, then its places in the
/// lists, then its name.
type Rank = (usize, usize, usize, usize, String);

/// Holds one section as the map's text spells it.
struct Section {
    /// Its header, such as `[row.hosts]`.
    header: String,
    /// Where it comes in the order.
    rank: Rank,
    /// The byte of the text where its name stands.
    at: usize,
}

/// Returns a fault for each section of `document` that must move for the
/// sections to keep the map's order, at its line of `text`.
#[must_use]
pub(super) fn faults(
    document: &DeTable<'_>,
    table: &Table,
    listed: &Listed,
    text: &str,
) -> Vec<Finding> {
    let mut sections = sections(document, table, listed);
    sections.sort_by_key(|section| section.at);
    let ranks: Vec<&Rank> = sections.iter().map(|section| &section.rank).collect();
    let kept = kept(&ranks);
    let stay: Vec<&Section> = sections
        .iter()
        .zip(&kept)
        .filter_map(|(section, keep)| keep.then_some(section))
        .collect();
    let mut found = Vec::new();
    for (index, (section, _)) in sections
        .iter()
        .zip(&kept)
        .enumerate()
        .filter(|(_, (_, keep))| !**keep)
    {
        let (above, below) = sections.split_at(index);
        let passed = above
            .iter()
            .find(|earlier| earlier.rank > section.rank)
            .map(|earlier| ("below", earlier, "after"))
            .or_else(|| {
                below
                    .iter()
                    .find(|later| later.rank < section.rank)
                    .map(|later| ("above", later, "before"))
            });
        let goes = stay
            .iter()
            .find(|staying| staying.rank > section.rank)
            .map(|staying| ("above", staying))
            .or_else(|| stay.last().map(|staying| ("below", staying)));
        if let (Some((stands, other, comes)), Some((side, place))) = (passed, goes) {
            found.push(fault(
                text,
                section.at,
                &format!(
                    "`{}` stands {stands} `{}`, which comes {comes} it in the order of the map's sections.",
                    section.header, other.header
                ),
                &format!(
                    "Move `{}` {side} `{}`: the map's first comment states the order.",
                    section.header, place.header
                ),
            ));
        }
    }
    found
}

/// Returns, for each of `ranks` in the text's order, whether its section
/// stays: it is one of a longest run whose ranks rise, of several such runs
/// the one that keeps the earliest sections.
fn kept(ranks: &[&Rank]) -> Vec<bool> {
    let mut longest: Vec<usize> = vec![1; ranks.len()];
    for (index, rank) in ranks.iter().enumerate().rev() {
        let from_here = longest
            .iter()
            .zip(ranks)
            .skip(index + 1)
            .filter(|(_, later)| *later > rank)
            .map(|(length, _)| length + 1)
            .max()
            .unwrap_or(1);
        if let Some(slot) = longest.get_mut(index) {
            *slot = from_here;
        }
    }
    // The first section of each length, from the longest down, is the next
    // that stays: a later one of that length could not rank below it, since
    // the two would then start a longer run.
    let mut wanted = longest.iter().copied().max().unwrap_or(0);
    longest
        .iter()
        .map(|length| {
            let keep = wanted > 0 && *length == wanted;
            if keep {
                wanted -= 1;
            }
            keep
        })
        .collect()
}

/// Every section of `document`, each with its rank.
fn sections(document: &DeTable<'_>, table: &Table, listed: &Listed) -> Vec<Section> {
    let mut found = Vec::new();
    for (key, value) in document {
        let kind = key.get_ref().as_ref();
        let (Some(order), DeValue::Table(entries)) = (
            KINDS.iter().position(|known| *known == kind),
            value.get_ref(),
        ) else {
            continue;
        };
        for (named, _) in entries {
            let (name, at) = (named.get_ref().as_ref(), named.span().start);
            let header = if kind == "crate" {
                format!("[crate.\"{name}\"]")
            } else {
                format!("[{kind}.{name}]")
            };
            if let Some(rank) = rank(order, kind, name, table, listed) {
                found.push(Section { header, rank, at });
            }
        }
    }
    found
}

/// Where the section `name` of the kind `kind`, the `order`th, comes; none
/// when no list holds its name, or a crate's is at no crate's place.
fn rank(order: usize, kind: &str, name: &str, table: &Table, listed: &Listed) -> Option<Rank> {
    let place = |list: &[String], wanted: &str| list.iter().position(|listed| listed == wanted);
    Some(match kind {
        "row" => (order, place(&listed.rows, name)?, 0, 0, String::new()),
        "context" => (order, place(&listed.contexts, name)?, 0, 0, String::new()),
        "layer" => (order, place(&listed.layers, name)?, 0, 0, String::new()),
        "crate" if !is_place(table, name) => return None,
        "crate" => match name.split('.').collect::<Vec<_>>().as_slice() {
            [context, layer, own] => {
                let row = table.contexts_row().map(|row| row.name.as_str())?;
                (
                    order,
                    place(&listed.rows, row)?,
                    place(&listed.contexts, context)?,
                    place(&listed.layers, layer)?,
                    (*own).to_owned(),
                )
            }
            [row, own] => (order, place(&listed.rows, row)?, 0, 0, (*own).to_owned()),
            _ => (order, place(&listed.rows, name)?, 0, 0, String::new()),
        },
        _ => (order, 0, 0, 0, name.to_owned()),
    })
}

#[cfg(test)]
mod tests {
    use crate::map::read::read;

    /// The head of a map of the tests' own: two rows, two contexts and two
    /// layers.
    const HEAD: &str = "rows = [\"contexts\", \"utils\"]\ncontexts = [\"engine\", \"session\"]\nlayers = [\"application\", \"domain\"]\n";

    /// The sections of that map, each with its text, in their one order. The
    /// session's crate sorts before the engine's by name, and comes after
    /// them by its context.
    const SECTIONS: [(&str, &str); 13] = [
        (
            "[row.contexts]",
            "says = \"The contexts.\"\nholds = \"contexts\"\nmay_depend_on = [\"utils\"]\n",
        ),
        (
            "[row.utils]",
            "says = \"Plumbing.\"\nholds = \"crates\"\nmay_depend_on = []\n",
        ),
        (
            "[context.engine]",
            "says = \"The engine.\"\nmay_depend_on = []\n",
        ),
        (
            "[context.session]",
            "says = \"The session.\"\nmay_depend_on = []\n",
        ),
        (
            "[layer.application]",
            "says = \"What applies.\"\nmay_depend_on = [\"domain\", \"utils\"]\n",
        ),
        (
            "[layer.domain]",
            "says = \"The pure core.\"\nmay_depend_on = []\n",
        ),
        ("[crate.\"engine.application.run\"]", "says = \"A run.\"\n"),
        (
            "[crate.\"engine.domain.facts\"]",
            "says = \"What one file says.\"\n",
        ),
        (
            "[crate.\"engine.domain.graph\"]",
            "says = \"How code loads.\"\n",
        ),
        (
            "[crate.\"session.domain.archive\"]",
            "says = \"What a session keeps.\"\n",
        ),
        ("[crate.\"utils.text\"]", "says = \"What a text holds.\"\n"),
        (
            "[tool.model]",
            "says = \"The reference model.\"\nmay_depend_on = []\n",
        ),
        (
            "[tool.replay]",
            "says = \"The comparers.\"\nmay_depend_on = []\n",
        ),
    ];

    /// The map with its sections in the order of `headers`.
    fn map(headers: &[&str]) -> String {
        let mut text = HEAD.to_owned();
        for header in headers {
            let body = SECTIONS
                .iter()
                .find(|(named, _)| named == header)
                .map_or("", |(_, body)| body);
            for part in ["\n", header, "\n", body] {
                text.push_str(part);
            }
        }
        text
    }

    /// The headers in their one order, with the one at `index` and the one
    /// after it changed round.
    fn swapped(index: usize) -> Vec<&'static str> {
        let mut headers: Vec<&str> = SECTIONS.iter().map(|(header, _)| *header).collect();
        headers.swap(index, index + 1);
        headers
    }

    /// The faults of a map, each as `line: message`.
    fn faults(text: &str) -> Vec<String> {
        read(text).map_or_else(
            |found| {
                found
                    .iter()
                    .map(|finding| format!("{}: {}", finding.line, finding.message))
                    .collect()
            },
            |_| Vec::new(),
        )
    }

    /// The line of `text` that `header` stands on, counted from 1.
    fn line_of(text: &str, header: &str) -> usize {
        text.lines()
            .position(|line| line == header)
            .map_or(0, |index| index + 1)
    }

    /// A map whose sections keep the one order reads.
    ///
    /// Scenario: a map of two rows, two contexts, two layers, five crates and two tools is read with its sections in the order that the map's first comment states.
    ///
    /// Expected behavior:
    /// - it reads, with no fault.
    #[test]
    fn a_map_whose_sections_keep_the_one_order_reads() {
        let ordered: Vec<&str> = SECTIONS.iter().map(|(header, _)| *header).collect();

        assert_eq!(faults(&map(&ordered)), Vec::<String>::new());
    }

    /// Each step of the order, broken, is one fault at the section that
    /// stands below one that it comes before.
    ///
    /// Scenario: the same map is read twelve times, each with two sections that follow each other changed round: the two rows, a row and a context, the two contexts, a context and a layer, the two layers, a layer and a crate, two crates of a context's layers, two crates of one layer, two crates of the two contexts, a context's crate and a row's, a crate and a tool, and the two tools.
    ///
    /// Expected behavior:
    /// - each map gives exactly one fault, at the line of the section that came first in the order, which says that it stands below the other and that the other comes after it in the order of the map's sections.
    #[test]
    fn each_step_of_the_order_broken_is_one_fault_at_the_section_that_stands_below() {
        for index in 0..SECTIONS.len() - 1 {
            let headers = swapped(index);
            let text = map(&headers);
            let (above, below) = (headers[index], headers[index + 1]);

            assert_eq!(
                faults(&text),
                [format!(
                    "{}: `{below}` stands below `{above}`, which comes after it in the order of the map's sections.",
                    line_of(&text, below)
                )],
                "{below} below {above}"
            );
        }
    }

    /// A section moved below several that it comes before names the first
    /// of them, and says how to mend it.
    ///
    /// Scenario: the map is read with the crate `engine.application.run` moved to its end, below the other four crates and the two tools.
    ///
    /// Expected behavior:
    /// - the one fault is at the run's line and names the crate `engine.domain.facts`, the first section above it that comes after it;
    /// - its fix says to move it above that crate, and that the map's first comment states the order.
    #[test]
    fn a_section_moved_below_several_names_the_first_of_them() {
        let mut headers: Vec<&str> = SECTIONS.iter().map(|(header, _)| *header).collect();
        let run = headers.remove(6);
        headers.push(run);
        let text = map(&headers);

        let found = read(&text).map_or_else(|found| found, |_| Vec::new());

        let fixes: Vec<&str> = found.iter().map(|finding| finding.fix.as_str()).collect();
        assert_eq!(
            faults(&text),
            [format!(
                "{}: `[crate.\"engine.application.run\"]` stands below `[crate.\"engine.domain.facts\"]`, which comes after it in the order of the map's sections.",
                line_of(&text, run)
            )]
        );
        assert_eq!(
            fixes,
            [
                "Move `[crate.\"engine.application.run\"]` above `[crate.\"engine.domain.facts\"]`: the map's first comment states the order."
            ]
        );
    }

    /// A section moved up past several is one fault at its own line, whose fix says where it goes.
    ///
    /// Scenario: the map is read with the tool `replay`, the last section in the order, moved to the top, above the two rows and every section after them.
    ///
    /// Expected behavior:
    /// - the one fault is at the line of `replay`, and says that it stands above the row `contexts`, which comes before it in the order;
    /// - its fix says to move it below the tool `model`, the last of the sections that stay.
    #[test]
    fn a_section_moved_up_past_several_is_one_fault_whose_fix_says_where_it_goes() {
        let mut headers: Vec<&str> = SECTIONS.iter().map(|(header, _)| *header).collect();
        let replay = headers.remove(12);
        headers.insert(0, replay);
        let text = map(&headers);

        let found = read(&text).map_or_else(|found| found, |_| Vec::new());

        let fixes: Vec<&str> = found.iter().map(|finding| finding.fix.as_str()).collect();
        assert_eq!(
            faults(&text),
            [format!(
                "{}: `[tool.replay]` stands above `[row.contexts]`, which comes before it in the order of the map's sections.",
                line_of(&text, replay)
            )]
        );
        assert_eq!(
            fixes,
            [
                "Move `[tool.replay]` below `[tool.model]`: the map's first comment states the order."
            ]
        );
    }

    /// Two sections moved are two faults, each at its own line with where it goes, and none at a section that stayed.
    ///
    /// Scenario: the map is read with the crate `utils.text` moved up above the crate `engine.application.run`, and the layer `domain` moved down to the end.
    ///
    /// Expected behavior:
    /// - the faults are exactly two, in the text's order: at the crate's line, which stands above the run, which comes before it; and at the layer's line, which stands below the crate, which comes after it;
    /// - their fixes say to move the crate above the tool `model`, and the layer above the run.
    #[test]
    fn two_sections_moved_are_two_faults_each_with_where_it_goes() {
        let mut headers: Vec<&str> = SECTIONS.iter().map(|(header, _)| *header).collect();
        let text_crate = headers.remove(10);
        headers.insert(6, text_crate);
        let domain = headers.remove(5);
        headers.push(domain);
        let text = map(&headers);

        let found = read(&text).map_or_else(|found| found, |_| Vec::new());

        let fixes: Vec<&str> = found.iter().map(|finding| finding.fix.as_str()).collect();
        assert_eq!(
            faults(&text),
            [
                format!(
                    "{}: `[crate.\"utils.text\"]` stands above `[crate.\"engine.application.run\"]`, which comes before it in the order of the map's sections.",
                    line_of(&text, text_crate)
                ),
                format!(
                    "{}: `[layer.domain]` stands below `[crate.\"utils.text\"]`, which comes after it in the order of the map's sections.",
                    line_of(&text, domain)
                ),
            ]
        );
        assert_eq!(
            fixes,
            [
                "Move `[crate.\"utils.text\"]` above `[tool.model]`: the map's first comment states the order.",
                "Move `[layer.domain]` above `[crate.\"engine.application.run\"]`: the map's first comment states the order.",
            ]
        );
    }
}
