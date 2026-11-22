// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `land` reads of a description: a section's text, and the first
//! lines of its items.

use crate::land::description::{items, section};

/// A section is its text up to the next heading of the first or second
/// level, less its comments, and the first such heading wins.
///
/// Scenario: a description holds `# Task` of the first level, then `## Task`
/// with a comment, a paragraph and a part of the third level, then `##
/// Scope`, then a second `## Task`, then `# Notes`; a fence in `## Scope`
/// holds a line `## Review`.
///
/// Expected behavior:
/// - the section `Task` is the text of the first `## Task`, its part of the
///   third level among it, with no comment and no blank line at either end;
/// - the section `Scope` ends at the second `## Task`, its fence whole;
/// - the description holds no section `Review`, since the fence's line is
///   no heading.
#[test]
fn a_section_is_its_text_up_to_the_next_heading_of_its_level_less_its_comments() {
    let text = "# Task\n\nNot it.\n\n## Task\n\n<!-- What this change does. -->\n\nWhat it does.\n\n### A part\n\nMore.\n\n## Scope\n\n```text\n## Review\n```\n\n## Task\n\nTwo.\n\n# Notes\n\nLast.\n";

    assert_eq!(
        section(text, "Task").as_deref(),
        Some("What it does.\n\n### A part\n\nMore.")
    );
    assert_eq!(
        section(text, "Scope").as_deref(),
        Some("```text\n## Review\n```")
    );
    assert_eq!(section(text, "Review"), None);
}

/// The items of a section are the first lines of its outer lists, as they
/// render.
///
/// Scenario: a section `## Review` holds an item with a list inside it, an
/// item whose text goes on a second line, a paragraph, a numbered item with
/// a code span, and a loose item; the next section holds an item of its
/// own.
///
/// Expected behavior:
/// - the items are exactly the four first lines of the outer lists, in
///   their order: the code span's text without its marks, and nothing of
///   the inner list, the second line, the paragraph or the next section;
/// - a section that the description lacks gives no items.
#[test]
fn the_items_of_a_section_are_the_first_lines_of_its_outer_lists() {
    let text = "## Review\n\n- first · a\n  - declined: why\n- second\n  goes on\n\nProse between.\n\n1. third `code`\n\n- fourth\n\n  its paragraph\n\n## Next\n\n- not this\n";

    assert_eq!(
        items(text, "Review"),
        Some(vec![
            "first · a".to_owned(),
            "second".to_owned(),
            "third code".to_owned(),
            "fourth".to_owned(),
        ])
    );
    assert_eq!(items(text, "Scope"), None);
}
