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
//! goes, by its neighbour in the final order ([`place`]). So one section
//! moved is one fault, however many it passed, and following the fixes
//! restores the order. A section whose name no list holds, and a
//! crate's at no crate's place, have no place in the order: the map read
//! whole refuses each of them instead.

use toml::de::DeTable;

use crate::finding::Finding;
use crate::map::table::{Listed, Table, fault};

use super::moves::kept;
use super::rank::{Rank, Section, sections};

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
    let mut ordered: Vec<&Section> = sections.iter().collect();
    ordered.sort_by(|one, other| one.rank.cmp(&other.rank));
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
        let goes = place(&ordered, &stay, section);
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

/// Returns where `section` goes, as the side and the section that its fix
/// names: its neighbour in the final order `ordered`, the one before it
/// where that one stays, else the one after it where that one stays, else
/// the one before it, else the one after it. So the sections that move into
/// one gap name the sections that stay around it where they are two at
/// most, and their fixes restore the order followed in any order; where
/// more move into one gap, or two into the gap at the map's head, a fix
/// names a section that moves too, and the fixes restore the order followed
/// from the one that names a section that stays.
fn place<'a>(
    ordered: &[&'a Section],
    stay: &[&Section],
    section: &Section,
) -> Option<(&'static str, &'a Section)> {
    let at = ordered
        .iter()
        .position(|other| std::ptr::eq(*other, section))?;
    let before = at
        .checked_sub(1)
        .and_then(|before| ordered.get(before))
        .copied();
    let after = ordered.get(at + 1).copied();
    let stays = |other: &Section| stay.iter().any(|staying| std::ptr::eq(*staying, other));
    match (before, after) {
        (Some(before), _) if stays(before) => Some(("below", before)),
        (_, Some(after)) if stays(after) => Some(("above", after)),
        (Some(before), _) => Some(("below", before)),
        (None, after) => after.map(|after| ("above", after)),
    }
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
    /// - its fix says to move it below the layer `domain`, the section before it in the order, which stays, and that the map's first comment states the order.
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
                "Move `[crate.\"engine.application.run\"]` below `[layer.domain]`: the map's first comment states the order."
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
    /// - their fixes say to move the crate below the crate `session.domain.archive`, and the layer below the layer `application`, each the section before it in the order, which stays.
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
                "Move `[crate.\"utils.text\"]` below `[crate.\"session.domain.archive\"]`: the map's first comment states the order.",
                "Move `[layer.domain]` below `[layer.application]`: the map's first comment states the order.",
            ]
        );
    }

    /// The headers with each fix of `fixes` followed in turn: the section that it names taken out, and put just above or just below the section that it names last.
    fn followed<'a>(headers: &[&'a str], fixes: &[&str]) -> Vec<&'a str> {
        let mut moved = headers.to_vec();
        for fix in fixes {
            let named: Vec<&str> = fix.split('`').skip(1).step_by(2).collect();
            let (Some(which), Some(place)) = (named.first(), named.get(1)) else {
                continue;
            };
            let Some(from) = moved.iter().position(|header| header == which) else {
                continue;
            };
            let header = moved.remove(from);
            let Some(at) = moved.iter().position(|header| header == place) else {
                continue;
            };
            let at = if fix.contains("` below `") {
                at + 1
            } else {
                at
            };
            moved.insert(at, header);
        }
        moved
    }

    /// Two sections moved into one gap name the sections that stay around it, so that their fixes, followed in either order, restore the order.
    ///
    /// Scenario: the map is read with the crates `engine.domain.facts` and `engine.domain.graph`, which stand between the run and the archive, moved to its end; the two fixes are then followed in their order and in the other, and the map read again each time.
    ///
    /// Expected behavior:
    /// - the faults are exactly two, at the lines of the two crates;
    /// - their fixes say to move `facts` below the run and `graph` above the archive, the sections that stay on either side of their gap;
    /// - followed in either order, the fixes leave a map that reads with no fault.
    #[test]
    fn two_sections_moved_into_one_gap_name_what_stays_around_it_and_their_fixes_restore_the_order()
    {
        let mut headers: Vec<&str> = SECTIONS.iter().map(|(header, _)| *header).collect();
        let graph = headers.remove(8);
        let facts = headers.remove(7);
        headers.extend([facts, graph]);
        let text = map(&headers);

        let found = read(&text).map_or_else(|found| found, |_| Vec::new());

        let lines: Vec<usize> = found.iter().map(|finding| finding.line as usize).collect();
        let fixes: Vec<&str> = found.iter().map(|finding| finding.fix.as_str()).collect();
        let reversed: Vec<&str> = fixes.iter().rev().copied().collect();
        assert_eq!(lines, [line_of(&text, facts), line_of(&text, graph)]);
        assert_eq!(
            fixes,
            [
                "Move `[crate.\"engine.domain.facts\"]` below `[crate.\"engine.application.run\"]`: the map's first comment states the order.",
                "Move `[crate.\"engine.domain.graph\"]` above `[crate.\"session.domain.archive\"]`: the map's first comment states the order.",
            ]
        );
        assert_eq!(
            (
                faults(&map(&followed(&headers, &fixes))),
                faults(&map(&followed(&headers, &reversed)))
            ),
            (Vec::<String>::new(), Vec::<String>::new())
        );
    }

    /// Three sections moved into one gap, and two into the gap at the map's head, name each other in a chain, whose fixes restore the order followed from the one that names a section that stays.
    ///
    /// Scenario: the map is read with the crates `engine.application.run`, `engine.domain.facts` and `engine.domain.graph` moved to its end, and their fixes followed in their order; then with the two rows moved below the two contexts, and their fixes followed in the other order.
    ///
    /// Expected behavior:
    /// - the three crates' fixes are, in order, below the layer `domain`, below the run and above the archive, and followed so they leave a map that reads with no fault;
    /// - the two rows' fixes are, in order, above the row `utils` and above the context `engine`, and followed from the second they leave a map that reads with no fault.
    #[test]
    fn sections_moved_into_one_gap_beyond_two_name_each_other_and_their_fixes_restore_the_order() {
        let mut crates: Vec<&str> = SECTIONS.iter().map(|(header, _)| *header).collect();
        let moved: Vec<&str> = crates.drain(6..9).collect();
        crates.extend(moved);
        let mut rows: Vec<&str> = SECTIONS.iter().map(|(header, _)| *header).collect();
        let contexts: Vec<&str> = rows.drain(2..4).collect();
        for (at, context) in contexts.into_iter().enumerate() {
            rows.insert(at, context);
        }
        let fixes_of = |headers: &[&str]| -> Vec<String> {
            read(&map(headers)).map_or_else(
                |found| found.iter().map(|finding| finding.fix.clone()).collect(),
                |_| Vec::new(),
            )
        };

        let of_crates = fixes_of(&crates);
        let of_rows = fixes_of(&rows);

        let order = ": the map's first comment states the order.";
        assert_eq!(
            of_crates,
            [
                format!("Move `[crate.\"engine.application.run\"]` below `[layer.domain]`{order}"),
                format!(
                    "Move `[crate.\"engine.domain.facts\"]` below `[crate.\"engine.application.run\"]`{order}"
                ),
                format!(
                    "Move `[crate.\"engine.domain.graph\"]` above `[crate.\"session.domain.archive\"]`{order}"
                ),
            ]
        );
        let crates_fixes: Vec<&str> = of_crates.iter().map(String::as_str).collect();
        assert_eq!(
            faults(&map(&followed(&crates, &crates_fixes))),
            Vec::<String>::new()
        );
        assert_eq!(
            of_rows,
            [
                format!("Move `[row.contexts]` above `[row.utils]`{order}"),
                format!("Move `[row.utils]` above `[context.engine]`{order}"),
            ]
        );
        let rows_fixes: Vec<&str> = of_rows.iter().rev().map(String::as_str).collect();
        assert_eq!(
            faults(&map(&followed(&rows, &rows_fixes))),
            Vec::<String>::new()
        );
    }
}
