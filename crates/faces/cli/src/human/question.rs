// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a question's answer: a witness as a line of its strength and a line for each hop, or no route; a list of members as its counts and a line for each member (6.1 of `docs/spec/questions.md`), made from the output alone.

use std::fmt::Write as _;

use formats::{Outcome, Output, PROGRAM, plain};
use serde_json::Value;

/// Returns the text at `key` of `value`, written plain, or nothing.
fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(plain)
}

/// Returns the rendering of a witness, `chain`, from `from` to `to` up to `when`: no route, avoiding the set to avoid where one was given, or its strength and its hops.
fn witness(result: &Value) -> Option<String> {
    let (from, to, when) = (
        text(result, "from")?,
        text(result, "to")?,
        text(result, "when")?,
    );
    let Some(chain) = result.get("chain") else {
        let avoiding = text(result, "avoiding")
            .map_or_else(String::new, |avoiding| format!(", avoiding {avoiding}"));
        return Some(format!(
            "no route from {from} to {to}, up to {when}{avoiding}\n"
        ));
    };
    let certainty = text(chain, "certainty")?;
    let mut rendering = match text(chain, "weakest") {
        Some(weakest) => format!("a {certainty} chain, its weakest hop {weakest}\n"),
        None => format!(
            "a {certainty} chain of no hop: {} is in both sets\n",
            text(chain, "start")?
        ),
    };
    for hop in chain
        .get("hops")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let file = text(hop, "file")?;
        let at = hop
            .get("line")
            .and_then(Value::as_u64)
            .map_or_else(String::new, |line| format!(":{line}"));
        // A `String` takes every write, so this cannot fail.
        let _ = writeln!(
            rendering,
            "  {file}{at} -> {} ({}, {}, {})",
            text(hop, "imports")?,
            text(hop, "edge")?,
            text(hop, "when")?,
            text(hop, "mechanism")?,
        );
    }
    Some(rendering)
}

/// Writes the list of members `listed`, each under `key`, to `rendering`: its counts, of what `what` names, one and many, then a line for each member that it names, the possible ones marked, then how many more it counts.
fn members(rendering: &mut String, what: (&str, &str), listed: &Value, key: &str) -> Option<()> {
    let count = |field: &str| listed.get(field).and_then(Value::as_u64);
    let (total, certain, named) = (count("total")?, count("certain")?, count("count")?);
    let what = if total == 1 { what.0 } else { what.1 };
    // A `String` takes every write, so neither this nor the writes below can fail.
    let _ = writeln!(rendering, "{total} {what}, {certain} of them certain");
    for member in listed
        .get("members")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let mark = if text(member, "certainty")? == "possible" {
            " (possible)"
        } else {
            ""
        };
        let _ = writeln!(rendering, "  {}{mark}", text(member, key)?);
    }
    if total > named {
        let _ = writeln!(rendering, "  … and {} more", total - named);
    }
    Some(())
}

/// Returns the rendering of the output of a question that is answered, or nothing for any other output.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { result, .. } = output.outcome() else {
        return None;
    };
    match output.command().strip_prefix(PROGRAM)?.trim_start() {
        "why" => witness(result),
        "reach" | "dependents" => {
            let mut rendering = format!("{}\n", text(result, "selector")?);
            members(
                &mut rendering,
                ("file", "files"),
                result.get("files")?,
                "path",
            )?;
            let packages = result.get("packages")?;
            members(&mut rendering, ("package", "packages"), packages, "name")?;
            Some(rendering)
        }
        _ => None,
    }
}
