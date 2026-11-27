// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tree gives a harness of the skills: the link that it reads them
//! through, read from the tree when the test runs.

use std::fs;

/// The link, where a harness looks for a project's skills.
const LINK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.claude/skills");

/// The harness's folder of skills is a link to the skills.
///
/// Scenario: `.claude/skills` of the tree is read as a link, and, in a checkout where git made no link, as the file that git writes in a link's place, whose text is where the link leads.
///
/// Expected behavior:
/// - it leads to `../.agents/skills`, the folder of the skills, from the link's own folder.
#[test]
fn the_harness_s_folder_of_skills_is_a_link_to_the_skills() {
    let leads = fs::read_link(LINK).map_or_else(
        |_| fs::read_to_string(LINK).expect("the tree holds `.claude/skills`"),
        |target| target.to_string_lossy().into_owned(),
    );

    assert_eq!(leads, "../.agents/skills");
}
