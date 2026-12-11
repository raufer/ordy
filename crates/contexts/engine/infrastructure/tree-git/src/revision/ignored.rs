// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which of the rules that a fixed revision holds ignores a path: those of its `.gitignore` files alone, as git reads them from the revision's tree, matched by exact bytes.

use std::path::Path;

use gix::bstr::ByteSlice as _;
use gix::glob::pattern::Case;
use gix::ignore::Search;
use ports::{Ignoring, Tree as _, TreeError, TreePath};

use super::fixed::FixedTree;
use crate::tree::{AS_GIT, MOST, named};

/// The name of a folder's file of rules.
const RULES: &[u8] = b".gitignore";

/// Returns which rule of the `.gitignore` files that `tree` holds ignores
/// `path`: the rule that ignores the first folder on its way that a rule
/// ignores, or else the rule that ignores the path itself, read as a
/// file; none where no rule does. Each folder's rules are those of the
/// file `.gitignore` that the revision holds in it, read before what
/// stands in it is asked; a link of that name, or none, states none. No
/// file outside the revision's tree takes part, and no name is folded.
///
/// # Errors
///
/// [`TreeError::Unreadable`], when a file of rules on the way cannot be
/// read, or holds more than [`MOST`] bytes.
pub(super) fn asked(tree: &FixedTree, path: &TreePath) -> Result<Option<Ignoring>, TreeError> {
    let mut lists = Search::default();
    let parts: Vec<&[u8]> = path.as_bytes().split(|byte| *byte == b'/').collect();
    let mut folder: Vec<u8> = Vec::new();
    for (depth, part) in parts.iter().enumerate() {
        let mut rules = folder.clone();
        if !rules.is_empty() {
            rules.push(b'/');
        }
        rules.extend_from_slice(RULES);
        if let Some(bytes) = held(tree, &rules)? {
            let refused = |why: &dyn std::fmt::Display| TreeError::Unreadable {
                what: format!("The rules of `{}`", rules.as_bstr()),
                why: why.to_string(),
            };
            let source = gix::path::from_byte_slice(&rules).map_err(|error| refused(&error))?;
            lists
                .add_patterns_buffer(&bytes, source.to_path_buf(), Some(Path::new("")), AS_GIT)
                .map_err(|error| refused(&error))?;
        }
        if !folder.is_empty() {
            folder.push(b'/');
        }
        folder.extend_from_slice(part);
        let is_folder = depth + 1 < parts.len();
        let rule = lists.pattern_matching_relative_path(
            folder.as_bstr(),
            Some(is_folder),
            Case::Sensitive,
        );
        if let Some(rule) = rule.filter(|rule| !rule.pattern.is_negative()) {
            return Ok(named(rule.source, rule.sequence_number));
        }
    }
    Ok(None)
}

/// Returns the bytes of the file of rules at `rules` that `tree` holds:
/// none where it holds no file there, a link or nothing.
fn held(tree: &FixedTree, rules: &[u8]) -> Result<Option<Vec<u8>>, TreeError> {
    let Ok(rules) = TreePath::new(rules.to_vec()) else {
        return Ok(None);
    };
    if tree.stamp(&rules).is_none() {
        return Ok(None);
    }
    let bytes = tree.bytes(&rules)?;
    if bytes.len() > MOST {
        return Err(TreeError::Unreadable {
            what: format!("The rules of `{}`", rules.as_bytes().as_bstr()),
            why: format!("they hold more than {MOST} bytes, the most that is read of one file"),
        });
    }
    Ok(Some(bytes))
}
