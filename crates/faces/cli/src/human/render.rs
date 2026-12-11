// SPDX-License-Identifier: MIT OR Apache-2.0
//! The renderer: an output as indented lines of `key: value`.

use formats::{Output, plain};
use serde_json::Value;

use crate::human::{check, compatible, impact, profile, question};

/// How many spaces one level of nesting adds.
const STEP: usize = 2;

/// Returns `value`, which holds nothing nested, as the text a line of the rendering shows, or `None` when it holds something.
fn inline(value: &Value) -> Option<String> {
    match value {
        Value::Null => Some("null".to_owned()),
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::String(text) => Some(plain(text)),
        Value::Array(items) if items.is_empty() => Some("none".to_owned()),
        Value::Object(fields) if fields.is_empty() => Some("none".to_owned()),
        Value::Array(_) | Value::Object(_) => None,
    }
}

/// Writes `value` to `text` under `label`, at `depth` spaces: on the label's own line when it holds nothing nested, and else on the lines below it, one level in.
fn put(text: &mut String, label: &str, value: &Value, depth: usize) {
    let margin = " ".repeat(depth);
    text.push_str(&margin);
    text.push_str(label);
    if let Some(shown) = inline(value) {
        text.push(' ');
        text.push_str(&shown);
        text.push('\n');
        return;
    }
    text.push('\n');
    match value {
        Value::Object(fields) => {
            for (key, field) in fields {
                put(text, &format!("{}:", plain(key)), field, depth + STEP);
            }
        }
        Value::Array(items) => {
            for item in items {
                put(text, "-", item, depth + STEP);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// Returns the rendering of `output` for a person: each field of the line under its own name, in the line's order, nested fields indented, and every character that the line escapes written as its escape; or, for a result that reads as a profile, the few lines that say what it counts, for the answer of a question, its chain or its members, and for a check, import-linter's report.
///
/// It is made from the output alone, and its layout is no promise.
///
/// # Examples
///
/// ```
/// let tree = ordy_cli::tree(std::sync::Arc::new(run::InMemory::new()));
/// let answered = ordy_cli::answer(&tree, &["nope".to_owned()], None, "1.2.3");
/// let rendering = ordy_cli::render(answered.output());
/// assert!(rendering.starts_with("format_version: 1\nok: false\ncommand: ordy nope\nerror:\n  code: usage\n"));
/// ```
#[must_use]
pub fn render(output: &Output) -> String {
    let rendering = profile::rendering(output)
        .or_else(|| question::rendering(output))
        .or_else(|| check::rendering(output))
        .or_else(|| impact::rendering(output))
        .or_else(|| compatible::rendering(output));
    if let Some(rendering) = rendering {
        return rendering;
    }
    let mut text = String::new();
    if let Value::Object(fields) = output.value() {
        for (key, field) in &fields {
            put(&mut text, &format!("{}:", plain(key)), field, 0);
        }
    }
    text
}
