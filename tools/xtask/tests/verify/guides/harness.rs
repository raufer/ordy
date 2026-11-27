// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tree gives a harness of the skills: the link that it reads them
//! through, read from the tree when the test runs, and the licence of the
//! file that git writes in the link's place where it can make no link.

use std::fs;

use toml::Spanned;
use toml::de::{DeTable, DeValue};
use xtask::changelog::release::program::value_at;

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

/// The table of licences names the link by its own path, under the repository's licence.
///
/// Scenario: the committed `REUSE.toml`, read as TOML: its annotations that override what a file states.
///
/// Expected behavior:
/// - one annotation, of the repository's own licence, names `.claude/skills` among its paths, so that the plain file that stands there in a checkout with no links states a licence, as a link needs none.
#[test]
fn the_table_of_licences_names_the_link_under_the_repository_s_licence() {
    let document = DeTable::parse(include_str!("../../../../../REUSE.toml"))
        .expect("the table of licences is TOML");
    let text_at = |table: &DeTable, key: &str| {
        if let Some(DeValue::String(text)) = value_at(table, &[key]).map(Spanned::get_ref) {
            Some(text.to_string())
        } else {
            None
        }
    };
    let Some(DeValue::Array(annotations)) =
        value_at(document.get_ref(), &["annotations"]).map(Spanned::get_ref)
    else {
        panic!("the table holds its annotations as a list");
    };

    let naming: Vec<(Option<String>, Option<String>)> = annotations
        .iter()
        .filter_map(|annotation| {
            if let DeValue::Table(table) = annotation.get_ref() {
                Some(table)
            } else {
                None
            }
        })
        .filter(|table| {
            matches!(
                value_at(table, &["path"]).map(Spanned::get_ref),
                Some(DeValue::Array(paths)) if paths.iter().any(|path| {
                    matches!(path.get_ref(), DeValue::String(named) if named.as_ref() == ".claude/skills")
                })
            )
        })
        .map(|table| {
            (
                text_at(table, "precedence"),
                text_at(table, "SPDX-License-Identifier"),
            )
        })
        .collect();

    assert_eq!(
        naming,
        [(
            Some("override".to_owned()),
            Some("MIT OR Apache-2.0".to_owned())
        )]
    );
}
