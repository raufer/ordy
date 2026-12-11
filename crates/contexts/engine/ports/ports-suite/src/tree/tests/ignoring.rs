// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check of a tree's ignore rules: an in-memory tree told each answer passes it, and one told a wrong line fails it.

use std::num::NonZeroU32;

use ports::{MemoryTree, Revision, TreePath};

use crate::tree::{Prepared, assert_ignores, ignored};

/// Returns the suite's tree with ignore rules in memory, told each answer
/// of `answers` that names a rule.
fn told(answers: &[(&str, Option<ports::Ignoring>)]) -> MemoryTree {
    let mut tree = Prepared::ignoring()
        .in_memory(Revision::Working)
        .expect("a prepared tree stands in memory");
    for (asked, answer) in answers {
        if let Some(rule) = answer {
            let path = TreePath::new(asked.as_bytes().to_vec()).expect("the path is a path");
            tree = tree.ignoring(path, &rule.file, rule.line);
        }
    }
    tree
}

/// A tree told the rule that ignores each path passes the check of its ignore rules.
///
/// Scenario: the suite's tree with ignore rules stands in memory, told the suite's answer for each path that a rule ignores, and is held to every answer of the suite.
///
/// Expected behavior:
/// - each path that a rule ignores is answered with its file and line, and each other path with none.
#[test]
fn a_tree_told_each_rule_passes_the_check_of_its_ignore_rules() {
    let tree = told(&ignored());

    assert_ignores(&tree, &ignored());
}

/// A tree that names the wrong line of a rule fails the check of its ignore rules.
///
/// Scenario: the suite's tree with ignore rules stands in memory, told that `pkg/version.py` is ignored by line 2 of `pkg/.gitignore`, the rule that takes `keep.log` back, in place of line 1, and is held to the suite's answers.
///
/// Expected behavior:
/// - the check panics at the rule that ignores `pkg/version.py`.
#[test]
#[should_panic(expected = "the rule that ignores `pkg/version.py`")]
fn a_tree_that_names_the_wrong_line_fails_the_check_of_its_ignore_rules() {
    let mut answers = ignored();
    if let Some((_, Some(rule))) = answers.first_mut() {
        rule.line = NonZeroU32::new(2).expect("a line counts from 1");
    }
    let tree = told(&answers);

    assert_ignores(&tree, &ignored());
}
