// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sections and statements of the pages of `docs/spec/`, as a parser of Markdown reads them, and what a second layer waits for held to them.
//!
//! A section is a heading of the second level whose text opens with its
//! number and a full stop, as `## 2. Edges`, and a heading of another level
//! opens none: one of the first level closes the section, and one below the
//! second leaves it open. A statement is an item of an ordered list directly
//! under a section, numbered from its list's first number, as `2.6`, and an
//! item of a list nested in it is none. A section that gives one number
//! twice gives none that a citation can name. A page is named by its file's
//! name, as `graph.md`.

use std::collections::{BTreeMap, BTreeSet};

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::second::Cited;

/// The pages, by their files' names, each with the numbers of its sections
/// and of its statements.
pub(crate) type Pages = BTreeMap<String, BTreeSet<String>>;

/// Returns the numbers of the sections and statements of the page `text`.
pub(crate) fn numbers(text: &str) -> BTreeSet<String> {
    let mut numbers = BTreeSet::new();
    let mut section: Option<String> = None;
    // The sections that give a number twice, whose numbers none can cite.
    let mut twice: BTreeSet<String> = BTreeSet::new();
    let mut heading: Option<String> = None;
    // The depth of lists, and the number of the next item of the outer one.
    let mut depth = 0_usize;
    let mut next = 0_u64;
    for event in Parser::new_ext(text, Options::empty()) {
        match event {
            Event::Start(Tag::Heading { .. }) => heading = Some(String::new()),
            Event::Text(words) => {
                if let Some(heading) = &mut heading {
                    heading.push_str(&words);
                }
            }
            Event::End(TagEnd::Heading(level)) => {
                let words = heading.take();
                if level == HeadingLevel::H2 {
                    section = words.and_then(|words| {
                        let (number, _) = words.split_once(". ")?;
                        number.parse::<u64>().ok().map(|number| number.to_string())
                    });
                    if let Some(section) = &section
                        && !numbers.insert(section.clone())
                    {
                        twice.insert(section.clone());
                    }
                } else if level == HeadingLevel::H1 {
                    section = None;
                }
            }
            Event::Start(Tag::List(first)) => {
                depth += 1;
                if depth == 1 {
                    next = first.unwrap_or(0);
                }
            }
            Event::End(TagEnd::List(ordered)) => {
                depth = depth.saturating_sub(1);
                if depth == 0 && !ordered {
                    next = 0;
                }
            }
            Event::Start(Tag::Item) if depth == 1 && next > 0 => {
                if let Some(section) = &section
                    && !numbers.insert(format!("{section}.{next}"))
                {
                    twice.insert(section.clone());
                }
                next += 1;
            }
            Event::Start(_)
            | Event::End(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }
    numbers.retain(|number| {
        !twice
            .iter()
            .any(|section| number == section || number.starts_with(&format!("{section}.")))
    });
    numbers
}

/// Returns a failure for each of `cited`, of the case at `case`, that names
/// no section or statement of `pages`.
pub(crate) fn uncited(case: &str, cited: &[Cited], pages: &Pages) -> Vec<String> {
    cited
        .iter()
        .filter(|cited| {
            cited.named.split_once(' ').is_none_or(|(page, number)| {
                pages
                    .get(page)
                    .is_none_or(|numbers| !numbers.contains(number))
            })
        })
        .map(|cited| {
            format!(
                "{case}:{}: `{}` names no section or statement of a page of `docs/spec/`: a page's file, a space, and a number that the page gives, as `graph.md 2.6`.",
                cited.at, cited.named
            )
        })
        .collect()
}
