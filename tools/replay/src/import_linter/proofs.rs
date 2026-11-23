// SPDX-License-Identifier: MIT OR Apache-2.0
//! The proofs that import-linter lists for a breaching pair: its direct imports, and its longer chains by how many imports each holds.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use crate::{Proof, Unread, under};

/// Returns the two modules of each import that the list at `key` of `fields` holds, the one that imports and the one imported, or none where the key is absent.
fn imports(
    fields: &Map<String, Value>,
    key: &str,
    line: usize,
) -> Result<Vec<[String; 2]>, Unread> {
    let refused = || {
        Unread::at(
            line,
            format!(
                "`{key}` is not a list of imports, each a list that opens with the module that imports and the module imported."
            ),
        )
    };
    match fields.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| match item.as_array().map(Vec::as_slice) {
                Some([Value::String(from), Value::String(to), ..])
                    if !from.is_empty() && !to.is_empty() =>
                {
                    Ok([from.clone(), to.clone()])
                }
                Some(_) | None => Err(refused()),
            })
            .collect(),
        Some(_) => Err(refused()),
    }
}

/// Returns the proof that the chain `chain` is, with its two ends: a direct import for one import, and a chain by its length for more, each import standing in the module that the one before names.
fn chained(chain: &Value, line: usize) -> Result<(Proof, Vec<String>), Unread> {
    let Some(chain) = chain.as_object() else {
        return Err(Unread::at(
            line,
            "`chains` is not a list of chains, each an object.",
        ));
    };
    let links = imports(chain, "links", line)?;
    let (Some([first, _]), Some([_, last])) = (links.first(), links.last()) else {
        return Err(Unread::at(line, "A chain holds no import in `links`."));
    };
    let apart = links
        .iter()
        .zip(links.iter().skip(1))
        .find(|([_, named], [stands, _])| named != stands);
    if let Some(([_, named], [stands, _])) = apart {
        return Err(Unread::at(
            line,
            format!(
                "A chain does not join: one import names `{named}`, and the next stands in `{stands}`."
            ),
        ));
    }
    let ends = vec![first.clone(), last.clone()];
    let proof = if links.len() == 1 {
        Proof::Direct(ends.clone())
    } else {
        Proof::Chain(links.len())
    };
    Ok((proof, ends))
}

/// Returns the proofs that `breach`, the breach of the pair `pair`, lists at `line`: each import of `direct`, and each chain of `chains` by how many imports its `links` hold.
///
/// A direct import is the module that the import stands in and the module
/// that it names, and a chain of one import is a direct import too. Of a
/// longer chain only its length is kept, as 8.16 and 8.17 of
/// `docs/spec/record.md` state: no module between its ends, no line, and
/// neither `firsts` nor `lasts`, the further first and last imports of
/// chains as long. A breach that lists no proof gives none.
///
/// # Errors
///
/// An [`Unread`] at `line` for a `direct` or a `links` that is not a list
/// of imports, a `chains` that is not a list of objects, a chain with no
/// import or whose imports do not join, and a proof whose two ends do not
/// stand under the pair that it proves.
pub(super) fn proofs(
    breach: &Map<String, Value>,
    pair: &[String],
    line: usize,
) -> Result<BTreeSet<Proof>, Unread> {
    let mut listed: Vec<(Proof, Vec<String>)> = imports(breach, "direct", line)?
        .into_iter()
        .map(|import| (Proof::Direct(Vec::from(import.clone())), Vec::from(import)))
        .collect();
    match breach.get("chains") {
        None => {}
        Some(Value::Array(chains)) => {
            for chain in chains {
                listed.push(chained(chain, line)?);
            }
        }
        Some(_) => {
            return Err(Unread::at(
                line,
                "`chains` is not a list of chains, each an object.",
            ));
        }
    }
    match listed.iter().find(|(_, ends)| !under(ends, pair)) {
        None => Ok(listed.into_iter().map(|(proof, _)| proof).collect()),
        Some((_, outside)) => Err(Unread::at(
            line,
            format!(
                "A proof of the breach {} runs between {}, which do not stand under the pair that it proves.",
                Value::from(pair.to_vec()),
                Value::from(outside.clone())
            ),
        )),
    }
}
