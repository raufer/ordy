// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-003`: every part that owes a hub has one, and every hub has a
//! class and is a file of its own, no symbolic link; a hub opens with its
//! header, a line of text, and the header holds no heading; its sections are
//! the fixed ones, each once, in the fixed order, and it holds no first-level
//! heading; it holds no raw HTML but the two markers of its one generated
//! map; `## Language` is where its class requires it and nowhere else; and
//! its first line and its map are what `cargo xtask gen` writes
//! ([`generated`]). A part whose file has no `//!` paragraph gives its hub no
//! line, and the hub's first line is then written by hand: a crate's root
//! with no documentation is the compiler's `missing_docs`.
//!
//! A heading is one that Markdown reads ([`markdown`]): of either form, and
//! indented as far as Markdown admits. A third-level heading divides a
//! section, and is not judged.

use crate::finding::Finding;
use crate::stages::guides::Scope;
use crate::stages::guides::class::{Class, MEMBERS};
use crate::stages::guides::generated;
use crate::stages::guides::markdown::{self, BEGIN, Block, END, Heading, Page};
use crate::stages::guides::tree::{Tree, hub_path};

/// The lint's id.
pub const LINT: &str = "GUIDE-003";

/// The sections of a hub, in their fixed order.
pub const SECTIONS: [&str; 5] = ["Rules", "Map", "Language", "Commands", "Pointers"];

/// What mends a stale generated line.
const GEN: &str = "Run `cargo xtask gen`, and commit what it writes";

/// Returns `GUIDE-003`'s findings over the hubs and the places that
/// `scope` judges.
#[must_use]
pub fn findings(tree: &Tree, scope: &Scope) -> Vec<Finding> {
    let mut found = Vec::new();
    for folder in tree.owed.iter().filter(|folder| scope.covers(folder)) {
        if !tree.hubs.contains_key(folder) {
            found.push(missing(tree, folder));
        }
    }
    for (folder, text) in tree.hubs.iter().filter(|(folder, _)| scope.covers(folder)) {
        if tree.links.contains(folder) {
            found.push(Finding::new(
                LINT,
                &hub_path(folder),
                1,
                "The hub is a symbolic link, and a hub is a file of its own: what a link leads to may lie outside the repository, and `cargo xtask gen` writes through no link",
                "Replace the link by a file that holds the hub's text",
            ));
        }
        match tree.class(folder) {
            Some(class) => found.extend(hub(tree, folder, text, class)),
            None => found.push(Finding::new(
                LINT,
                &hub_path(folder),
                1,
                "No hub is owed here, and none may stand here: the folder is no crate and lies in none, is no folder between a crate and the repository's top, and is no member",
                "Move each of its rules to the hub of the folder above, and remove this hub",
            )),
        }
    }
    found
}

/// The finding of an owed hub that is missing.
fn missing(tree: &Tree, folder: &str) -> Finding {
    let path = hub_path(folder);
    let what = if folder.is_empty() {
        "The repository has no root hub".to_owned()
    } else if tree.crates.iter().any(|home| home == folder) {
        format!("The crate `{folder}` has no hub, and every crate has one")
    } else if MEMBERS.contains(&folder) {
        format!("The member `{folder}` has no hub, and every member has one")
    } else {
        format!(
            "The folder `{folder}` lies between a crate and the repository's top and has no hub, and every such folder has one"
        )
    };
    let mut parts = vec![
        "a first line that says what the part is".to_owned(),
        "`## Rules` with what holds there".to_owned(),
    ];
    if !generated::map(tree, folder).is_empty() {
        parts.push(format!("`## Map` holding `{BEGIN}` and `{END}`"));
    }
    if tree.class(folder).is_some_and(Class::speaks) {
        parts.push("`## Language`".to_owned());
    }
    Finding::new(
        LINT,
        &path,
        1,
        &what,
        &format!(
            "Write `{path}`, short, from what is in fact under the folder: {}; then run `cargo xtask gen`, which writes the generated lines",
            parts.join(", ")
        ),
    )
}

/// The findings of one hub that has a class.
fn hub(tree: &Tree, folder: &str, text: &str, class: Class) -> Vec<Finding> {
    let path = hub_path(folder);
    let page = markdown::read(text);
    let mut found = header(tree, folder, &path, text, &page);
    found.extend(outside_markdown(&path, &page));
    let sections: Vec<&Heading> = page
        .headings
        .iter()
        .filter(|heading| heading.level == 2)
        .collect();
    found.extend(order(&path, &sections));
    let language = sections.iter().find(|heading| heading.title == "Language");
    match (class.speaks(), language) {
        (true, None) => found.push(Finding::new(
            LINT,
            &path,
            1,
            &format!("The hub is {} and has no `## Language`", class.name()),
            "Add `## Language` after `## Map`, with what the part owns, reads from below, translates at and never says",
        )),
        (false, Some(heading)) => found.push(Finding::new(
            LINT,
            &path,
            heading.line,
            &format!("The hub is {} and carries `## Language`, which only the workspace hub and a language hub carry", class.name()),
            "Move its words to the nearest language hub above, and remove the section",
        )),
        (true, Some(_)) | (false, None) => {}
    }
    found.extend(map(tree, folder, &path, text, &page, &sections));
    found
}

/// The findings of a hub's header, the lines before its first section: a
/// hub that does not open with a line of text, a first line that is not its
/// part's own, and a heading there; and of a first-level heading after it.
fn header(tree: &Tree, folder: &str, path: &str, text: &str, page: &Page) -> Vec<Finding> {
    let mut found = Vec::new();
    if page.opens_with_text {
        found.extend(first_line(tree, folder, path, text));
    } else {
        let fix = if generated::first_line(tree, folder).is_some() {
            "Run `cargo xtask gen`, which writes the part's own line above what the hub holds, and commit what it writes"
        } else {
            "Write on the first line the one sentence that says what the part is"
        };
        found.push(Finding::new(
            LINT,
            path,
            1,
            "The hub does not open with its header, the one sentence that says what the part is: its first line is blank, a heading, or no line of text",
            fix,
        ));
    }
    let end = page
        .headings
        .iter()
        .find(|heading| heading.level == 2)
        .map_or(u32::MAX, |heading| heading.line);
    for heading in page.headings.iter().filter(|heading| heading.line > 1) {
        if heading.line < end {
            found.push(Finding::new(
                LINT,
                path,
                heading.line,
                &format!("The header holds the heading `{}`, and a hub's header holds none", heading.title),
                "Remove the heading: the header opens with the one sentence that says what the part is",
            ));
        } else if heading.level == 1 {
            found.push(Finding::new(
                LINT,
                path,
                heading.line,
                &format!("`# {}` is a first-level heading, and a hub holds none: its sections are {} alone", heading.title, fixed()),
                "Make its lines part of the section that owns them, or move them to the page that is their one home, and remove the heading",
            ));
        }
    }
    found
}

/// The findings of what a hub holds that is no Markdown, or no part of its
/// one generated map: raw HTML, and a marker beyond the map's two.
fn outside_markdown(path: &str, page: &Page) -> Vec<Finding> {
    let mut found: Vec<Finding> = page
        .html
        .iter()
        .map(|line| {
            Finding::new(
                LINT,
                path,
                *line,
                &format!("The hub holds raw HTML, and a hub is Markdown: the only HTML it holds is `{BEGIN}` and `{END}`, each flush left on a line of its own"),
                "Write the line as Markdown, or remove it",
            )
        })
        .collect();
    // A map that never closes is one finding of its own, and its markers are
    // not counted twice.
    if !matches!(markdown::block(page), Some(Block { closes: None, .. })) {
        found.extend(markdown::stray_markers(page).into_iter().map(|line| {
            Finding::new(
                LINT,
                path,
                line,
                "The hub holds a marker of the generated map beyond the two of its one map",
                &format!("Remove the marker: a hub holds one `{BEGIN}`, and the one `{END}` that closes it"),
            )
        }));
    }
    found
}

/// The findings of a hub's sections: one beyond the fixed ones, one given
/// twice, and one out of the fixed order.
fn order(path: &str, sections: &[&Heading]) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut placed: Vec<(&Heading, usize)> = Vec::new();
    for heading in sections {
        let Some(rank) = SECTIONS.iter().position(|title| *title == heading.title) else {
            found.push(Finding::new(
                LINT,
                path,
                heading.line,
                &format!("`## {}` is no section of a hub, which holds {} alone", heading.title, fixed()),
                "Move its lines to the section that owns them, or to the page that is their one home, and remove the heading",
            ));
            continue;
        };
        if let Some((first, _)) = placed.iter().find(|(_, earlier)| *earlier == rank) {
            found.push(Finding::new(
                LINT,
                path,
                heading.line,
                &format!(
                    "`## {}` is given again, first at line {}",
                    heading.title, first.line
                ),
                "Merge the two into one section",
            ));
            continue;
        }
        placed.push((heading, rank));
    }
    let kept = rising(&placed.iter().map(|(_, rank)| *rank).collect::<Vec<_>>());
    for (at, (heading, _)) in placed.iter().enumerate() {
        if !kept.contains(&at) {
            found.push(Finding::new(
                LINT,
                path,
                heading.line,
                &format!(
                    "`## {}` is out of order: a hub's sections run {}",
                    heading.title,
                    fixed()
                ),
                "Move the section to its place in that order",
            ));
        }
    }
    found
}

/// The positions of the longest run of `ranks` that never falls, the
/// earliest such run where several are as long: what stays in place.
fn rising(ranks: &[usize]) -> Vec<usize> {
    let mut best: Vec<(usize, Option<usize>)> = Vec::new();
    for (at, rank) in ranks.iter().enumerate() {
        let before = ranks
            .iter()
            .take(at)
            .enumerate()
            .filter(|(_, earlier)| *earlier <= rank)
            .filter_map(|(index, _)| best.get(index).map(|(length, _)| (index, *length)))
            .max_by_key(|(index, length)| (*length, usize::MAX - index));
        best.push(before.map_or((1, None), |(index, length)| (length + 1, Some(index))));
    }
    let mut at = best
        .iter()
        .enumerate()
        .max_by_key(|(index, (length, _))| (*length, usize::MAX - index))
        .map(|(index, _)| index);
    let mut kept = Vec::new();
    while let Some(index) = at {
        kept.push(index);
        at = best.get(index).and_then(|(_, previous)| *previous);
    }
    kept
}

/// The fixed sections, in order, as a finding names them.
fn fixed() -> String {
    SECTIONS
        .iter()
        .map(|title| format!("`## {title}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The finding of a hub whose first line is not its part's own line.
fn first_line(tree: &Tree, folder: &str, path: &str, text: &str) -> Option<Finding> {
    let wanted = generated::first_line(tree, folder)?;
    let source = tree.sources.get(folder)?;
    (text.lines().next() != Some(wanted)).then(|| {
        Finding::new(
            LINT,
            path,
            1,
            &format!(
                "The hub's first line is not its part's own line, {}, which reads: {wanted}",
                source.named()
            ),
            GEN,
        )
    })
}

/// The finding of a hub's generated map: missing, standing where the hub
/// has no child, outside `## Map`, never closed, or not what the folder
/// holds, at its first line that differs.
fn map(
    tree: &Tree,
    folder: &str,
    path: &str,
    text: &str,
    page: &Page,
    sections: &[&Heading],
) -> Option<Finding> {
    let lines = generated::map(tree, folder);
    let heading = sections.iter().position(|heading| heading.title == "Map");
    let Some(block) = markdown::block(page) else {
        if lines.is_empty() {
            return None;
        }
        let at = heading
            .and_then(|index| sections.get(index))
            .map_or(1, |heading| heading.line);
        return Some(Finding::new(
            LINT,
            path,
            at,
            &format!(
                "The hub has no generated map, and its folder holds {} part(s) that the map lists",
                lines.len()
            ),
            &format!(
                "Put `{BEGIN}` and `{END}` on lines of their own under `## Map`, and run `cargo xtask gen`"
            ),
        ));
    };
    if lines.is_empty() {
        return Some(Finding::new(
            LINT,
            path,
            block.opens,
            "The hub has a generated map, and its folder holds no crate and no place that a map lists",
            "Remove the markers and keep their lines as text written by hand, or remove `## Map` when nothing is left in it",
        ));
    }
    let inside = heading.is_some_and(|index| {
        let starts = sections.get(index).map_or(u32::MAX, |heading| heading.line);
        let stops = sections
            .get(index + 1)
            .map_or(u32::MAX, |heading| heading.line);
        starts < block.opens && block.opens < stops
    });
    if !inside {
        return Some(Finding::new(
            LINT,
            path,
            block.opens,
            "The generated map sits outside `## Map`",
            "Move its markers under `## Map`, and run `cargo xtask gen`",
        ));
    }
    if block.closes.is_none() {
        return Some(Finding::new(
            LINT,
            path,
            block.opens,
            "The generated map never closes before the next heading",
            &format!("Put `{END}` on a line of its own after its lines"),
        ));
    }
    let held = markdown::body(text, &block);
    let wanted: Vec<&str> = lines.iter().map(String::as_str).collect();
    let same = held
        .iter()
        .zip(&wanted)
        .take_while(|(held, wanted)| held == wanted)
        .count();
    (held != wanted).then(|| {
        Finding::new(
            LINT,
            path,
            block
                .opens
                .saturating_add(1)
                .saturating_add(u32::try_from(same).unwrap_or(u32::MAX)),
            &format!(
                "The generated map differs from this line on from what the parts under the folder give: `cargo xtask gen` writes {} line(s) between the markers, and the hub holds {}",
                wanted.len(),
                held.len()
            ),
            GEN,
        )
    })
}

#[cfg(test)]
mod tests;
