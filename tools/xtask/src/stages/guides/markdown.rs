// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the lints read of a hub's Markdown: its lines outside fenced code,
//! its headings, its generated map, its links, its code spans and the lint
//! ids it names.
//!
//! The generated map is the marker line [`BEGIN`], the lines it holds, and
//! [`END`], each marker flush left on a line of its own outside fenced code.
//! It never spans a heading.

/// The marker that opens a hub's generated map.
pub const BEGIN: &str = "<!-- begin generated map -->";

/// The marker that closes a hub's generated map.
pub const END: &str = "<!-- end generated map -->";

/// Holds one heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// How many `#` open it.
    pub level: usize,
    /// Its text.
    pub title: String,
    /// Its line, counted from 1.
    pub line: u32,
}

/// Holds the generated map, as the hub holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The line of its opening marker, counted from 1.
    pub opens: u32,
    /// The index of its opening marker among the hub's lines.
    pub first: usize,
    /// The index of its closing marker; `None` when it never closes before
    /// the next heading or the end.
    pub last: Option<usize>,
}

/// Returns each line of `text` with whether it lies inside fenced code; a
/// fence's own lines count as inside.
#[must_use]
pub fn lines(text: &str) -> Vec<(&str, bool)> {
    let mut fenced = false;
    text.lines()
        .map(|line| {
            let opens =
                line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~");
            if opens {
                fenced = !fenced;
                return (line, true);
            }
            (line, fenced)
        })
        .collect()
}

/// Returns every heading outside fenced code, in order.
#[must_use]
pub fn headings(text: &str) -> Vec<Heading> {
    lines(text)
        .into_iter()
        .zip(1_u32..)
        .filter(|((_, fenced), _)| !fenced)
        .filter_map(|((line, _), number)| {
            let level = line.chars().take_while(|c| *c == '#').count();
            let title = line.get(level..)?.strip_prefix(' ')?;
            (level > 0).then(|| Heading {
                level,
                title: title.trim().to_owned(),
                line: number,
            })
        })
        .collect()
}

/// Returns the first generated map in `text`, if it has one.
#[must_use]
pub fn block(text: &str) -> Option<Block> {
    let all = lines(text);
    let first = all
        .iter()
        .position(|(line, fenced)| !fenced && line.trim_end() == BEGIN)?;
    let last = all
        .iter()
        .enumerate()
        .skip(first + 1)
        .take_while(|(_, (line, fenced))| *fenced || !line.starts_with('#'))
        .find(|(_, (line, fenced))| !fenced && line.trim_end() == END)
        .map(|(index, _)| index);
    Some(Block {
        opens: number(first),
        first,
        last,
    })
}

/// Returns the lines that a closed generated map holds.
#[must_use]
pub fn body<'t>(text: &'t str, block: &Block) -> Vec<&'t str> {
    let Some(last) = block.last else {
        return Vec::new();
    };
    text.lines()
        .skip(block.first + 1)
        .take(last.saturating_sub(block.first + 1))
        .collect()
}

/// Returns `text` with the lines of its closed generated map replaced by
/// `wanted`, or `None` when it has no such map or the map already holds them.
#[must_use]
pub fn rewritten(text: &str, wanted: &[String]) -> Option<String> {
    let found = block(text)?;
    let last = found.last?;
    if body(text, &found) == wanted.iter().map(String::as_str).collect::<Vec<_>>() {
        return None;
    }
    let all: Vec<&str> = text.lines().collect();
    let mut out: Vec<&str> = all.iter().take(found.first + 1).copied().collect();
    out.extend(wanted.iter().map(String::as_str));
    out.extend(all.iter().skip(last).copied());
    let mut joined = out.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    Some(joined)
}

/// Returns each link target outside fenced code and code spans, with its
/// line: the text between `](` and the next `)`.
#[must_use]
pub fn links(text: &str) -> Vec<(u32, String)> {
    let mut found = Vec::new();
    for ((line, fenced), number) in lines(text).into_iter().zip(1_u32..) {
        if fenced {
            continue;
        }
        for prose in line.split('`').step_by(2) {
            let mut rest = prose;
            while let Some(at) = rest.find("](") {
                let after = rest.get(at + 2..).unwrap_or_default();
                let target: String = after.chars().take_while(|c| *c != ')').collect();
                found.push((number, target.trim().to_owned()));
                rest = after;
            }
        }
    }
    found
}

/// Returns each code span outside fenced code, with its line.
#[must_use]
pub fn spans(text: &str) -> Vec<(u32, String)> {
    let mut found = Vec::new();
    for ((line, fenced), number) in lines(text).into_iter().zip(1_u32..) {
        if fenced {
            continue;
        }
        let parts: Vec<&str> = line.split('`').collect();
        // An odd count of backticks leaves its last part unclosed: no span.
        let closed = parts.len() - usize::from(parts.len().is_multiple_of(2));
        for span in parts.iter().take(closed).skip(1).step_by(2) {
            found.push((number, (*span).to_owned()));
        }
    }
    found
}

/// Returns each lint id outside fenced code, with its line: a capital, then
/// capitals or digits, a `-` and three digits, standing alone.
#[must_use]
pub fn ids(text: &str) -> Vec<(u32, String)> {
    lines(text)
        .into_iter()
        .zip(1_u32..)
        .filter(|((_, fenced), _)| !fenced)
        .flat_map(|((line, _), number)| ids_in(line).into_iter().map(move |id| (number, id)))
        .collect()
}

/// Returns each lint id in one line of text.
#[must_use]
pub fn ids_in(line: &str) -> Vec<String> {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|token| is_id(token))
        .map(str::to_owned)
        .collect()
}

/// Whether `token` has the form of a lint id.
fn is_id(token: &str) -> bool {
    let Some((name, digits)) = token.split_once('-') else {
        return false;
    };
    name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && digits.len() == 3
        && digits.chars().all(|c| c.is_ascii_digit())
}

/// The line number, counted from 1, of the line at `index`.
fn number(index: usize) -> u32 {
    u32::try_from(index + 1).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::{block, body, headings, ids, ids_in, links, rewritten, spans};

    const HUB: &str = "One line.\n\n## Rules\n\n- **A rule,** held by `MAP-001`. See [the map](map.toml).\n\n```sh\n## not a heading\n[no](link) and `no span` and MAP-002\n```\n\n## Map\n\n<!-- begin generated map -->\n- old\n<!-- end generated map -->\n";

    /// A heading is read outside fenced code, with its level and its line.
    ///
    /// Scenario: a hub with two sections, a line inside fenced code that opens with `##`, a third-level heading, and a line that opens with `#` and no space.
    ///
    /// Expected behavior:
    /// - the two sections are read at lines 3 and 12, at level 2;
    /// - the line inside the fence is no heading;
    /// - a third-level heading is read with level 3, and `#tag` is none.
    #[test]
    fn headings_outside_fences_are_read_with_their_lines() {
        let found: Vec<(usize, String, u32)> = headings(HUB)
            .into_iter()
            .map(|heading| (heading.level, heading.title, heading.line))
            .collect();

        assert_eq!(
            found,
            [(2, "Rules".to_owned(), 3), (2, "Map".to_owned(), 12)]
        );
        let deeper: Vec<(usize, String, u32)> = headings("### cli\n#tag\n~~~\n# no\n~~~\n")
            .into_iter()
            .map(|heading| (heading.level, heading.title, heading.line))
            .collect();
        assert_eq!(deeper, [(3, "cli".to_owned(), 1)]);
    }

    /// The generated map is found, read and rewritten, and nothing else moves.
    ///
    /// Scenario: a hub whose generated map holds one line is read, then rewritten with two lines, with the line it holds, and a hub with no map is rewritten.
    ///
    /// Expected behavior:
    /// - the map opens at line 14 and holds `- old`;
    /// - rewritten with two lines, the hub differs in those lines alone, and keeps its last line break; a hub with no last line break gains none;
    /// - rewritten with what it holds, and where there is no map, there is nothing to write.
    #[test]
    fn the_map_is_found_read_and_rewritten_and_nothing_else_moves() {
        let found = block(HUB);

        assert_eq!(found.as_ref().map(|found| found.opens), Some(14));
        assert_eq!(found.map(|found| body(HUB, &found)), Some(vec!["- old"]));
        let new = rewritten(HUB, &["- a".to_owned(), "- b".to_owned()]);
        assert_eq!(
            new.as_deref(),
            Some(HUB.replace("- old\n", "- a\n- b\n").as_str())
        );
        assert_eq!(rewritten(HUB, &["- old".to_owned()]), None);
        assert_eq!(rewritten("One line.\n", &[]), None);
        let unbroken = "<!-- begin generated map -->\n<!-- end generated map -->";
        assert_eq!(
            rewritten(unbroken, &["- a".to_owned()]).as_deref(),
            Some("<!-- begin generated map -->\n- a\n<!-- end generated map -->")
        );
    }

    /// A map that meets a heading before its end never closes, and a marker inside fenced code is none.
    ///
    /// Scenario: a map whose closing marker comes after a heading; and a hub whose only markers are inside fenced code.
    ///
    /// Expected behavior:
    /// - the first map is found and does not close, holds no line, and is not rewritten;
    /// - the second hub has no map.
    #[test]
    fn a_map_that_meets_a_heading_before_its_end_never_closes() {
        let text = "<!-- begin generated map -->\n- a\n## Next\n<!-- end generated map -->\n";

        assert_eq!(block(text).and_then(|found| found.last), None);
        assert_eq!(block(text).map(|found| body(text, &found)), Some(vec![]));
        assert_eq!(rewritten(text, &[]), None);
        assert_eq!(
            block("```\n<!-- begin generated map -->\n<!-- end generated map -->\n```\n"),
            None
        );
    }

    /// Links, code spans and lint ids are read outside fenced code, and a link inside a code span is none.
    ///
    /// Scenario: the hub above, a line of text with ids and words that only look like ids, a line with an unclosed code span, and a line with a link inside a code span beside a link outside one.
    ///
    /// Expected behavior:
    /// - the hub has one link, one span and one id, each at line 5, and nothing from inside the fence;
    /// - an id is a capital, capitals or digits, `-` and exactly three digits: `LINT-ID`, `LINT-IDS`, `MAP-00x`, `X-1234`, `a-001`, `MAP-0010`, `Map-001` and `-001` are none;
    /// - an unclosed span is no span, while the spans closed before it are read; a link inside a span is no link, and a link's target is read without the spaces around it.
    #[test]
    fn links_spans_and_ids_are_read_outside_fences_and_code() {
        assert_eq!(links(HUB), [(5, "map.toml".to_owned())]);
        assert_eq!(spans(HUB), [(5, "MAP-001".to_owned())]);
        assert_eq!(ids(HUB), [(5, "MAP-001".to_owned())]);
        assert_eq!(
            ids_in(
                "(MAP-001, MAP-002) and `[PIN-001]`, not LINT-ID, LINT-IDS, MAP-00x, X-1234, a-001, MAP-0010, Map-001 or -001"
            ),
            ["MAP-001", "MAP-002", "PIN-001"]
        );
        assert_eq!(spans("an `unclosed span"), []);
        assert_eq!(
            spans("`one` and `two` and `three"),
            [(1, "one".to_owned()), (1, "two".to_owned())]
        );
        assert_eq!(
            links("`[not](a link)` but [this](one.md#part) and [that]( two.md )"),
            [(1, "one.md#part".to_owned()), (1, "two.md".to_owned())]
        );
    }
}
