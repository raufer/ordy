// SPDX-License-Identifier: MIT OR Apache-2.0
//! A record as a test writes it, its rules and its findings as plain lists, given the shape of the published format: each list a bounded part that names every item.

use serde_json::{Value, json};

/// Returns `text`, records one on a line with their `rules` and their `findings` written as lists, with each list as the part that counts its items and names them all, and with a run that refuses nothing; a line that holds nothing stands as it is.
pub(crate) fn whole(text: &str) -> String {
    let line = |line: &str| {
        if line.is_empty() {
            return String::new();
        }
        let mut record: Value = serde_json::from_str(line).unwrap();
        for part in ["rules", "findings"] {
            let items = record[part].take();
            let count = items.as_array().unwrap().len();
            let mut bounded = json!({ "count": count, "total": count, "truncated": false });
            bounded[part] = items;
            record[part] = bounded;
        }
        record["refuses"] = json!(false);
        record.to_string()
    };
    let lines: Vec<String> = text.split('\n').map(line).collect();
    lines.join("\n")
}
