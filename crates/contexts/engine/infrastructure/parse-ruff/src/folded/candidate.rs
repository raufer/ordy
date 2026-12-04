// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a computed string is: an f-string with a field; a `+` or a `%` with
//! a string literal or an f-string among the operands that `+` and `%`
//! join; and `"…".format(…)` and `"…".join(…)`; with the text that it
//! writes before its first computed part, and where it starts.

use ruff_python_ast::{Expr, FStringPartRef, InterpolatedStringElement, Operator};

/// Returns whether `expression` is a computed string, read where it is no
/// side of a `+` or a `%`.
pub(super) fn computed(expression: &Expr) -> bool {
    if let Expr::FString(text) = expression {
        return text.value.iter().any(|part| match part {
            FStringPartRef::FString(text) => text
                .elements
                .iter()
                .any(|element| matches!(element, InterpolatedStringElement::Interpolation(_))),
            FStringPartRef::Literal(_) => false,
        });
    }
    if let Expr::BinOp(operation) = expression {
        return matches!(operation.op, Operator::Add | Operator::Mod) && written(expression);
    }
    if let Expr::Call(call) = expression
        && let Expr::Attribute(method) = &*call.func
    {
        return matches!(method.attr.id.as_str(), "format" | "join")
            && matches!(&*method.value, Expr::StringLiteral(_));
    }
    false
}

/// Returns whether a string literal or an f-string stands among the
/// operands that the `+` and the `%` of `expression` join.
fn written(expression: &Expr) -> bool {
    let mut operands = vec![expression];
    while let Some(operand) = operands.pop() {
        if let Expr::BinOp(operation) = operand {
            if matches!(operation.op, Operator::Add | Operator::Mod) {
                operands.extend([&*operation.left, &*operation.right]);
            }
        } else if matches!(operand, Expr::StringLiteral(_) | Expr::FString(_)) {
            return true;
        }
    }
    false
}

/// Returns the text that a computed string writes before its first
/// computed part, or as much of it as tells whether it starts a dotted
/// name: the leftmost operand's, a template's up to its first hole.
pub(super) fn head(expression: &Expr) -> String {
    let mut leftmost = expression;
    while let Expr::BinOp(operation) = leftmost {
        leftmost = &operation.left;
    }
    if let Expr::StringLiteral(literal) = leftmost {
        let text = literal.value.to_str();
        return text
            .split_once('%')
            .map_or(text, |(before, _)| before)
            .to_owned();
    }
    if let Expr::Call(call) = leftmost
        && let Expr::Attribute(method) = &*call.func
        && method.attr.id.as_str() == "format"
        && let Expr::StringLiteral(literal) = &*method.value
    {
        let text = literal.value.to_str();
        return text
            .split_once('{')
            .map_or(text, |(before, _)| before)
            .to_owned();
    }
    let mut written = String::new();
    if let Expr::FString(text) = leftmost {
        for part in &text.value {
            match part {
                FStringPartRef::Literal(literal) => written.push_str(&literal.value),
                FStringPartRef::FString(text) => {
                    for element in &text.elements {
                        match element {
                            InterpolatedStringElement::Literal(literal) => {
                                written.push_str(&literal.value);
                            }
                            InterpolatedStringElement::Interpolation(_) => return written,
                        }
                    }
                }
            }
        }
    }
    written
}

/// Returns where a computed string starts, in bytes.
pub(super) fn start(expression: &Expr) -> u32 {
    if let Expr::FString(text) = expression {
        text.range.start().to_u32()
    } else if let Expr::BinOp(operation) = expression {
        operation.range.start().to_u32()
    } else if let Expr::Call(call) = expression {
        call.range_start.to_u32()
    } else {
        0
    }
}
