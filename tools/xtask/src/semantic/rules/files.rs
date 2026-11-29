// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files of the tree hold rules: each `.yaml` file directly under
//! `.perch/rules/`.
//!
//! perch reads rules from three more places, and a rule that perch would
//! put and this reader does not would be dropped in silence. So each is a
//! finding of [`OWN`], at the file:
//!
//! - a `.yml` file directly under `.perch/rules/`;
//! - a folder under `.perch/rules/` that holds a `.yaml` or a `.yml` file,
//!   at any depth;
//! - rules stated in the root `perch.yaml`, as a list or under `rules`.
//!
//! A second rule of one id is a finding too, and is put to nothing: perch
//! would keep the one it read last, in silence.

use std::path::Path;

use serde_json::Value;

use crate::finding::Finding;
use crate::semantic::OWN;
use crate::semantic::rules::{FOLDER, Read, names, parse};
use crate::system::System;

/// perch's own settings, at the repository's root.
pub const SETTINGS: &str = "perch.yaml";

/// What to do about rules that only perch would read.
const MOVE: &str =
    "Move each rule to a `.yaml` file directly under `.perch/rules/`, where the tool reads it.";

/// A finding at `path`, which is `what`: something that perch reads rules
/// from, and this reader does not.
fn unread(path: &str, what: &str) -> Finding {
    let message = format!(
        "{what}, which perch reads and the tool does not: a rule stated there would be put to nothing."
    );
    Finding::new(OWN, path, 1, &message, MOVE)
}

/// Reads every rule file of the repository at `root`, and says where rules
/// stand that this reader does not read.
#[must_use]
pub fn read(system: &dyn System, root: &Path) -> Read {
    let mut read = Read::default();
    if let Ok(text) = system.read(&root.join(SETTINGS))
        && states_rules(&text)
    {
        let what = "The file states rules";
        read.faults.push(unread(SETTINGS, what));
    }
    for file in system.list(&root.join(FOLDER)) {
        let Some(name) = file.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let path = format!("{FOLDER}/{name}");
        if holds_rules(system, &file) {
            let what = "The folder holds rule files";
            read.faults.push(unread(&path, what));
            continue;
        }
        match extension(&file) {
            Some("yaml") => {}
            Some("yml") => {
                read.faults
                    .push(unread(&path, "The file is a rule file by its `.yml` name"));
                continue;
            }
            Some(_) | None => continue,
        }
        let Ok(text) = system.read(&file) else {
            // A folder named as a rule file, or a file that is not text.
            if system.list(&file).is_empty() {
                read.unread = true;
                read.faults.push(Finding::new(
                    OWN,
                    &path,
                    1,
                    "The rule file cannot be read as UTF-8 text, so it holds no rule.",
                    "Write it as UTF-8 text, a list of rules.",
                ));
            }
            continue;
        };
        let (rules, faults) = parse(&path, &text);
        // A file that gives a fault and no name is one that is no list.
        let named = names(&text);
        read.unread |= named.is_empty() && !faults.is_empty();
        let stand = |name: &String| rules.iter().any(|rule| rule.id == *name);
        (read.unsound).extend(named.into_iter().filter(|name| !stand(name)));
        read.faults.extend(faults);
        for rule in rules {
            if let Some(first) = read.rules.iter().find(|other| other.id == rule.id) {
                let message = format!(
                    "The rule `{}` is stated a second time: `{}` states it at line {}.",
                    rule.id, first.file, first.line
                );
                let fix = "Give the rule an id of its own, or remove one of the two.";
                let fault = Finding::new(OWN, &rule.file, rule.line, &message, fix);
                read.faults.push(fault);
            } else {
                read.rules.push(rule);
            }
        }
    }
    read
}

/// The extension of the file at `path`.
fn extension(path: &Path) -> Option<&str> {
    path.extension().and_then(|extension| extension.to_str())
}

/// Whether the folder at `path` holds a file that perch reads as a rule
/// file, at any depth; a file holds none.
fn holds_rules(system: &dyn System, path: &Path) -> bool {
    system.list(path).iter().any(|entry| {
        matches!(extension(entry), Some("yaml" | "yml")) && system.list(entry).is_empty()
            || holds_rules(system, entry)
    })
}

/// Whether the text of perch's settings states a rule: it is a list that
/// holds an item, or a map whose `rules` holds one. Settings that do not
/// read as YAML state none that perch could read either.
fn states_rules(text: &str) -> bool {
    let stated = |list: &Value| list.as_array().is_some_and(|rules| !rules.is_empty());
    let read = serde_saphyr::from_str_with_options::<Value>(
        text,
        serde_saphyr::options! { strict_indentation: true },
    );
    match read {
        Ok(Value::Object(settings)) => settings.get("rules").is_some_and(stated),
        Ok(list @ Value::Array(_)) => stated(&list),
        Ok(Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_)) | Err(_) => false,
    }
}
