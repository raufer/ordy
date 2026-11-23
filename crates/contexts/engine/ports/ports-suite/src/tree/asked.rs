// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the checks ask a tree with: a prepared path as a path, a tree's
//! listing, and the tokens of its files.

use std::collections::BTreeMap;

use ports::{Entry, Stands, Token, Tree, TreePath};

/// Returns the path that `bytes` spell, which a prepared tree's are.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn path(bytes: &[u8]) -> TreePath {
    match TreePath::new(bytes) {
        Ok(path) => path,
        Err(error) => panic!("a prepared path names a place inside a tree: {error}"),
    }
}

/// Returns the entries of `tree`.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn listed<T: Tree>(tree: &T) -> Vec<Entry> {
    match tree.entries() {
        Ok(entries) => entries,
        Err(error) => panic!("the tree lists its entries: {error}"),
    }
}

/// Returns the tokens that `tree` gives for `paths`, asked together.
#[expect(
    clippy::panic,
    reason = "a check of the suite fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn tokens_of<T: Tree>(tree: &T, paths: &[TreePath]) -> Vec<Token> {
    match tree.tokens(paths) {
        Ok(tokens) => tokens,
        Err(error) => panic!("the tree gives the token of each file that it lists: {error}"),
    }
}

/// Returns the files that `tree` lists, with the token of each, asked
/// together.
pub(super) fn tokens<T: Tree>(tree: &T) -> BTreeMap<TreePath, Token> {
    let files: Vec<TreePath> = listed(tree)
        .into_iter()
        .filter(|entry| entry.stands == Stands::File)
        .map(|entry| entry.path)
        .collect();
    let tokens = tokens_of(tree, &files);
    assert_eq!(tokens.len(), files.len(), "one token for each path asked");
    files.into_iter().zip(tokens).collect()
}
