// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of import-linter's verdicts: a header, then a line for each commit and a line for each of its contracts.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;
use serde_json::{Map, Value};

use super::proofs;
use crate::answers::lines;
use crate::{Answer, Answers, Commit, Judged, Unread};

/// The format that the header of a file of import-linter's verdicts names.
pub const FORMAT: &str = "import-linter.verdicts";

/// The version of that format that this reader reads.
pub const VERSION: u64 = 1;

/// import-linter's type of the contract that the record states as an acyclic rule, whose breach is a pair of two members in no direction.
pub const ACYCLIC: &str = "acyclic_siblings";

/// Returns the text at `key` of `fields`, which is never empty, or a refusal at `line`.
fn text<'a>(fields: &'a Map<String, Value>, key: &str, line: usize) -> Result<&'a str, Unread> {
    match fields.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text),
        Some(_) | None => Err(Unread::at(
            line,
            format!("`{key}` is not a text that is not empty."),
        )),
    }
}

/// How much a file holds after its header: its commits, and its lines that hold something.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Held {
    /// How many commits' lines.
    commits: u64,
    /// How many lines, the commits' and the contracts' together.
    lines: u64,
}

/// Reads the header at `line` of `fields`, which names [`FORMAT`] at [`VERSION`], and returns how much it says the file holds after it: `commits` and `lines`, each a whole number.
fn header(fields: &Map<String, Value>, line: usize) -> Result<Held, Unread> {
    let format = fields.get("format").and_then(Value::as_str);
    let version = fields.get("version").and_then(Value::as_u64);
    if format != Some(FORMAT) || version != Some(VERSION) {
        return Err(Unread::at(
            line,
            format!(
                "The first line is not the header of `{FORMAT}` at version {VERSION}, so the file is not a file of import-linter's verdicts that this reader reads."
            ),
        ));
    }
    let count = |key: &str| fields.get(key).and_then(Value::as_u64);
    let (Some(commits), Some(lines)) = (count("commits"), count("lines")) else {
        return Err(Unread::at(
            line,
            "The header does not say how much the file holds: `commits` and `lines` are each a whole number.",
        ));
    };
    Ok(Held { commits, lines })
}

/// What the reader holds of one commit while it reads its contracts.
struct Read {
    /// The line of the commit.
    line: usize,
    /// How many contracts the commit's line counts.
    counted: u64,
    /// The commit's answer so far.
    commit: Commit,
}

/// Reads the commit's line at `line`, `fields`, into `read`.
fn commit(
    fields: &Map<String, Value>,
    line: usize,
    read: &mut BTreeMap<String, Read>,
) -> Result<(), Unread> {
    let name = text(fields, "commit", line)?.to_owned();
    let failed = match (fields.get("error"), fields.get("process_exit")) {
        (Some(Value::String(said)), _) => Some(said.clone()),
        (None | Some(Value::Null), None) => None,
        (None | Some(Value::Null), Some(exit)) if exit.as_u64() == Some(0) => None,
        (None | Some(Value::Null), Some(exit)) => {
            Some(format!("the oracle's process exited with {exit}"))
        }
        (Some(_), _) => return Err(Unread::at(line, "`error` is neither a text nor null.")),
    };
    let counted = if failed.is_some() {
        0
    } else {
        let Some(Value::Object(verdicts)) = fields.get("verdicts") else {
            return Err(Unread::at(line, "`verdicts` is not an object of counts."));
        };
        verdicts.values().try_fold(0_u64, |sum, count| {
            let count = count
                .as_u64()
                .ok_or(Unread::at(line, "`verdicts` is not an object of counts."))?;
            sum.checked_add(count).ok_or(Unread::at(
                line,
                "The counts of `verdicts` add up past the largest whole number that a count holds.",
            ))
        })?
    };
    let commit = failed.map_or_else(|| Commit::Answered(BTreeMap::new()), Commit::Failed);
    if read
        .insert(
            name.clone(),
            Read {
                line,
                counted,
                commit,
            },
        )
        .is_some()
    {
        return Err(Unread::at(
            line,
            format!("The commit `{name}` has a second line."),
        ));
    }
    Ok(())
}

/// Returns the answer that the contract's line at `line`, `fields`, gives.
fn answer(fields: &Map<String, Value>, line: usize) -> Result<Answer, Unread> {
    let verdict = match text(fields, "verdict", line)? {
        "kept" => Verdict::Kept,
        "broken" => Verdict::Broken,
        "not_judged" | "invalid" => Verdict::NotJudged,
        "error" => {
            let said = fields
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("no message");
            return Ok(Answer::Failed(format!(
                "import-linter failed on the contract: {said}"
            )));
        }
        other => {
            return Err(Unread::at(
                line,
                format!("`verdict` is `{other}`, which no line of the format gives."),
            ));
        }
    };
    let Some(Value::Array(items)) = fields.get("breaches") else {
        return Err(Unread::at(line, "`breaches` is not a list."));
    };
    let acyclic = text(fields, "type", line)? == ACYCLIC;
    let mut breaches = BTreeSet::new();
    let mut proofs: BTreeMap<Vec<String>, BTreeSet<_>> = BTreeMap::new();
    for item in items {
        let breach = item
            .as_object()
            .ok_or(Unread::at(line, "A breach is not an object."))?;
        let mut names = vec![
            text(breach, "importer", line)?.to_owned(),
            text(breach, "imported", line)?.to_owned(),
        ];
        if acyclic {
            names.sort();
        } else {
            let listed = proofs::proofs(breach, &names, line)?;
            if !listed.is_empty() {
                proofs.entry(names.clone()).or_default().extend(listed);
            }
        }
        breaches.insert(names);
    }
    if verdict == Verdict::Kept && !breaches.is_empty() {
        return Err(Unread::at(
            line,
            "The contract is kept, and its line lists a breach.",
        ));
    }
    Ok(Answer::Judged(Judged {
        verdict,
        breaches,
        proofs,
        units: BTreeSet::new(),
        acyclic,
    }))
}

/// Reads the contract's line at `line`, `fields`, into the commit that it names in `read`.
fn contract(
    fields: &Map<String, Value>,
    line: usize,
    read: &mut BTreeMap<String, Read>,
) -> Result<(), Unread> {
    let name = text(fields, "commit", line)?;
    let id = text(fields, "id", line)?.to_owned();
    let answer = answer(fields, line)?;
    let rules = match read.get_mut(name) {
        Some(Read {
            commit: Commit::Answered(rules),
            ..
        }) => rules,
        Some(Read {
            commit: Commit::Failed(_),
            ..
        }) => {
            return Err(Unread::at(
                line,
                format!(
                    "The contract names the commit `{name}`, at which the line above says the oracle failed."
                ),
            ));
        }
        None => {
            return Err(Unread::at(
                line,
                format!("The contract names the commit `{name}`, which no line above answers for."),
            ));
        }
    };
    if rules.insert(id.clone(), answer).is_some() {
        return Err(Unread::at(
            line,
            format!("The contract `{id}` has a second line for the commit `{name}`."),
        ));
    }
    Ok(())
}

/// Reads `text`, a file of import-linter's verdicts, into the answers of each commit.
///
/// The first line that holds something is the header, which names
/// [`FORMAT`] at [`VERSION`] and says how much the file holds after it:
/// `commits`, how many commits' lines, and `lines`, how many lines that
/// hold something, the commits' and the contracts' together. Each line
/// after it is a commit's, which says how many contracts it judged or that
/// the oracle failed there, or a contract's, which follows its commit's
/// line. A contract's verdict is read as the record's: `kept` and `broken`
/// as themselves, `not_judged` and `invalid`, import-linter's own refusal
/// of a contract as declared, as not judged, and `error` as a failure. Each
/// breaching pair is a fingerprint of two module names, the importer and
/// then the imported, as the contract names them (8.9 of
/// `docs/spec/record.md`), for every type but [`ACYCLIC`], whose two
/// members are in the order of their names by code point, as 2.1 of
/// `docs/spec/rules.md` orders them. The proofs that a pair lists are read
/// as 8.13 to 8.17 of the page compare them: each import of `direct` by
/// its two modules, and each chain of `chains` by how many imports it
/// holds; none is read of an acyclic pair. A field that the reader does
/// not use is ignored.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not of the format: no header, a
/// header that does not say how much the file holds, a line that is not a
/// JSON object, a kind that the format has not, a field missing, the type
/// of a contract among them, counts of a commit that add up past the
/// largest whole number, a commit given twice, a contract given twice or
/// before its commit, a kept contract with a breach, a proof that is not
/// in the format's form, whose imports do not join or whose ends do not
/// stand under its pair; then at
/// the header, for a file that does not hold the commits and the lines that
/// the header counts; then at a commit whose count of contracts is not the
/// number of lines that follow it.
pub fn read(text: &str) -> Result<Answers, Unread> {
    let mut found = lines(text);
    let Some((first, line)) = found.next() else {
        return Err(Unread::at(1, "The file holds no line, and so no header."));
    };
    let counted = header(&object(line, first)?, first)?;
    let mut read = BTreeMap::new();
    let mut held = 0_u64;
    for (number, line) in found {
        held += 1;
        let fields = object(line, number)?;
        match fields.get("kind").and_then(Value::as_str) {
            Some("commit") => commit(&fields, number, &mut read)?,
            Some("contract") => contract(&fields, number, &mut read)?,
            Some(_) | None => {
                return Err(Unread::at(
                    number,
                    "`kind` is neither `commit` nor `contract`.",
                ));
            }
        }
    }
    let holds = Held {
        commits: u64::try_from(read.len()).unwrap_or(u64::MAX),
        lines: held,
    };
    if holds != counted {
        return Err(Unread::at(
            first,
            format!(
                "The header counts {} commits and {} lines after it, and the file holds {} commits and {} lines after it, so the file is not whole.",
                counted.commits, counted.lines, holds.commits, holds.lines
            ),
        ));
    }
    let mut answers = Answers::new();
    for (
        name,
        Read {
            line,
            counted,
            commit,
        },
    ) in read
    {
        if let Commit::Answered(rules) = &commit
            && u64::try_from(rules.len()).ok() != Some(counted)
        {
            return Err(Unread::at(
                line,
                format!(
                    "The commit `{name}` counts {counted} contracts, and the file holds {} for it.",
                    rules.len()
                ),
            ));
        }
        answers.insert(name, commit);
    }
    Ok(answers)
}

/// Returns the JSON object that `line`, at `number`, holds.
fn object(line: &str, number: usize) -> Result<Map<String, Value>, Unread> {
    match serde_json::from_str(line) {
        Ok(Value::Object(fields)) => Ok(fields),
        Ok(_) => Err(Unread::at(number, "The line is not a JSON object.")),
        Err(said) => Err(Unread::at(number, format!("The line is not JSON: {said}."))),
    }
}
