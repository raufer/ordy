// SPDX-License-Identifier: MIT OR Apache-2.0
//! The eighth reason: the title is a conventional one, `type(scope):
//! summary`, since it becomes the squashed commit's subject. The type is a
//! word of lowercase letters; the scope, in parentheses, holds no white
//! space and no parenthesis; a `!` may follow it; then `: ` and a summary
//! that opens with no white space. A title holds no line end.

use crate::finding::Finding;

use super::judge::held_by;

/// Returns whether `title` is a conventional one.
#[must_use]
pub fn conventional(title: &str) -> bool {
    if title.contains(['\n', '\r']) {
        return false;
    }
    let Some((head, summary)) = title.split_once(": ") else {
        return false;
    };
    let head = head.strip_suffix('!').unwrap_or(head);
    let Some((kind, scope)) = head.split_once('(') else {
        return false;
    };
    let Some(scope) = scope.strip_suffix(')') else {
        return false;
    };
    let typed = !kind.is_empty() && kind.bytes().all(|byte| byte.is_ascii_lowercase());
    let scoped =
        !scope.is_empty() && !scope.contains(['(', ')']) && !scope.chars().any(char::is_whitespace);
    let summed = summary
        .chars()
        .next()
        .is_some_and(|first| !first.is_whitespace());
    typed && scoped && summed
}

/// Returns the eighth reason's finding for pull request `number`, whose
/// title is `title`.
#[must_use]
pub fn findings(number: u64, title: &str) -> Vec<Finding> {
    if conventional(title) {
        return Vec::new();
    }
    vec![held_by(
        number,
        &format!("The title `{title}` is not a conventional one, `type(scope): summary`."),
        &format!(
            "Retitle it with `gh pr edit {number} --title '<type>(<scope>): <summary>'`: the title becomes the squashed commit's subject."
        ),
    )]
}
