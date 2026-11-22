// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the command's tests start from: the oracle's file and the records that they are compared with, and the command run on made-up files.

use std::collections::BTreeMap;

use super::super::{Ran, run};

/// A made-up file of import-linter's verdicts: `c1` keeps `no-client`, and `c2` breaks it by one pair.
pub(super) const ORACLE: &str = concat!(
    r#"{"format": "import-linter.verdicts", "version": 1, "seed": "0"}"#,
    "\n",
    r#"{"kind": "commit", "commit": "c1", "error": null, "process_exit": 0, "verdicts": {"kept": 1}}"#,
    "\n",
    r#"{"kind": "contract", "commit": "c1", "id": "no-client", "type": "forbidden", "verdict": "kept", "breaches": []}"#,
    "\n",
    r#"{"kind": "commit", "commit": "c2", "error": null, "process_exit": 0, "verdicts": {"broken": 1}}"#,
    "\n",
    r#"{"kind": "contract", "commit": "c2", "id": "no-client", "type": "forbidden", "verdict": "broken", "breaches": [{"importer": "app.a", "imported": "app.client", "direct": [], "chains": []}]}"#,
    "\n",
);

/// The record of `c1` that answers as the oracle does.
pub(super) const KEPT: &str = r#"{"format_version":0,"producer":"importa 0.1.0","commit":"c1","rules":[{"id":"no-client","mode":"hold","verdict":"kept"}],"findings":[]}"#;

/// Returns the record of `c2`, its rule `verdict`, with a finding of each pair of `pairs`.
pub(super) fn broken(verdict: &str, pairs: &[[&str; 2]]) -> String {
    let findings: Vec<String> = pairs
        .iter()
        .map(|[importer, imported]| format!(r#"{{"code":"no-client","mode":"hold","verdict":"broken","state":"new","message":"A file can now load the client.","span":{{"file":"app/a.py","line":3}},"chain":[],"fingerprint":["{importer}","{imported}"]}}"#))
        .collect();
    format!(
        r#"{{"format_version":0,"producer":"importa 0.1.0","commit":"c2","rules":[{{"id":"no-client","mode":"hold","verdict":"{verdict}"}}],"findings":[{}]}}"#,
        findings.join(",")
    )
}

/// Returns what the command gives for the words `words`, each file read from `files` by its path, and any other path not read.
pub(super) fn ran(words: &str, files: &[(&str, String)]) -> Ran {
    let files: BTreeMap<&str, &str> = files
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let words: Vec<String> = words.split_whitespace().map(str::to_owned).collect();
    run(&words, &|path| {
        files
            .get(path)
            .map(|text| (*text).to_owned())
            .ok_or_else(|| "No such file or directory (os error 2)".to_owned())
    })
}

/// Returns the oracle's file, and the records of `c1` as kept and of `c2` as `c2` gives, by their paths.
pub(super) fn sides(c2: &str) -> Vec<(&'static str, String)> {
    vec![
        ("oracle.jsonl", ORACLE.to_owned()),
        ("records.jsonl", format!("{KEPT}\n{c2}\n")),
    ]
}
