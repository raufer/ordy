// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph given as a codebase is written: its roots and each file's import statements, read into edges by the reference model, with the external packages and the missing imports that the case states.
//!
//! `roots` is the ordered list of the roots, `.` for the top. `written` is a
//! list of statements, each a table of `in`, the file that holds it; either
//! `import`, a dotted name, or `from`, a dotted name or dots and then a
//! dotted name or none, with `names`, the names that it imports, or `star =
//! true`; and `stands`, the hop word of where it stands (`at import`,
//! `later` or `for types only`), at import where it is not given. `external`
//! and `missing` are what the reading keeps, each a list of a file, an
//! import root or a name, and a hop word: the reading must keep exactly
//! those, and none where the key is not given.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use model::written::{External, Missing, read};
use model::{Codebase, Edge, Import, Imported, Loads, Origin};

use super::fields::{At, Fields, Value, list, table, text, texts, truth, word};

/// The hop words, as a case spells them.
const HOP_WORDS: [&str; 3] = ["at import", "later", "for types only"];

/// Returns the hop word that `spelled` is, one of `HOP_WORDS`.
fn hop_word(spelled: &str) -> Loads {
    match spelled {
        "later" => Loads::Later,
        "for types only" => Loads::ForTypes,
        _ => Loads::AtImport,
    }
}

/// Returns whether `name` is a dotted name: parts joined by dots, none empty.
fn dotted(name: &str) -> bool {
    !name.is_empty() && name.split('.').all(|part| !part.is_empty())
}

/// Returns the module that `from` spells: a dotted name from the top, or
/// dots and then a dotted name or none; or a fault at `given`.
fn origin(at: At<'_>, given: &Value<'_>) -> Result<Origin, String> {
    let spelled = text(at, given)?;
    let module = spelled.trim_start_matches('.');
    let dots = u32::try_from(spelled.len() - module.len()).unwrap_or(u32::MAX);
    let fault = || {
        at.fault(
            given.span().start,
            &format!(
                "`{spelled}` is no dotted name, and no dots with a dotted name or none after them."
            ),
        )
    };
    match NonZeroU32::new(dots) {
        None if dotted(module) => Ok(Origin::Absolute {
            module: module.to_owned(),
        }),
        Some(level) if module.is_empty() || dotted(module) => Ok(Origin::Relative {
            level,
            module: (!module.is_empty()).then(|| module.to_owned()),
        }),
        None | Some(_) => Err(fault()),
    }
}

/// Returns the imports of the statement `value`, each with the file that
/// holds it, one of `files`: one for `import`, and one for each name of a
/// `from`, or one for its star.
fn statement(
    at: At<'_>,
    value: &Value<'_>,
    files: &[String],
) -> Result<Vec<(String, Import)>, String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let held = fields.required("in")?;
    let file = text(at, held)?;
    if !files.contains(&file) {
        return Err(at.fault(
            held.span().start,
            &format!("`{file}` is no file of the graph, so it holds no statement."),
        ));
    }
    let import = fields.optional("import");
    let from = fields.optional("from");
    let names = fields.optional("names");
    let star = fields.optional("star");
    let loads = fields
        .optional("stands")
        .map(|given| word(at, given, &HOP_WORDS))
        .transpose()?
        .map_or(Loads::AtImport, |spelled| hop_word(&spelled));
    fields.done()?;
    let imported = match (import, from, names, star) {
        (Some(module), None, None, None) => {
            let module = text(at, module)?;
            if !dotted(&module) {
                return Err(at.fault(
                    value.span().start,
                    &format!("`{module}` is no dotted name."),
                ));
            }
            vec![Imported::Module { module }]
        }
        (None, Some(from), Some(names), None) => {
            let origin = origin(at, from)?;
            texts(at, names)?
                .into_iter()
                .map(|name| Imported::Name {
                    origin: origin.clone(),
                    name,
                })
                .collect()
        }
        (None, Some(from), None, Some(star)) if truth(at, star)? => vec![Imported::Star {
            origin: origin(at, from)?,
        }],
        _ => {
            return Err(at.fault(
                value.span().start,
                "A statement is `import`, a dotted name; or `from` with `names`; or `from` with `star = true`.",
            ));
        }
    };
    Ok(imported
        .into_iter()
        .map(|imported| (file.clone(), Import { imported, loads }))
        .collect())
}

/// Returns the triples of the list at `key`, each a file, a name and a hop
/// word; none where the key is not given.
fn kept(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    key: &'static str,
) -> Result<BTreeSet<(String, String, Loads)>, String> {
    let Some(given) = fields.optional(key) else {
        return Ok(BTreeSet::new());
    };
    let mut triples = BTreeSet::new();
    for item in list(at, given)? {
        let [file, name, stands] = <[String; 3]>::try_from(texts(at, item)?).map_err(|_| {
            at.fault(
                item.span().start,
                &format!("An item of `{key}` is a list of a file, a name and a hop word."),
            )
        })?;
        if !HOP_WORDS.contains(&stands.as_str()) {
            return Err(at.fault(
                item.span().start,
                &format!("`{stands}` is none of `at import`, `later`, `for types only`."),
            ));
        }
        triples.insert((file, name, hop_word(&stands)));
    }
    Ok(triples)
}

/// Returns the edges that the graph's `roots` and `written` are read into,
/// where the table gives them, or none where it gives neither; or a fault
/// where it gives one without the other, where a statement cannot be read,
/// or where the reading keeps other external packages or missing imports
/// than `external` and `missing` state.
pub(crate) fn written(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    files: &[String],
) -> Result<Vec<Edge>, String> {
    let roots = fields.optional("roots");
    let statements = fields.optional("written");
    let external = kept(at, fields, "external")?;
    let missing = kept(at, fields, "missing")?;
    let (roots, statements) = match (roots, statements) {
        (Some(roots), Some(statements)) => (roots, statements),
        (None, None) if external.is_empty() && missing.is_empty() => return Ok(Vec::new()),
        (given, other) => {
            let start = given.or(other).map_or(0, |value| value.span().start);
            return Err(at.fault(
                start,
                "A graph that is read from its statements gives `roots` and `written`, each with the other, and `external` and `missing` with them alone.",
            ));
        }
    };
    let mut imports = Vec::new();
    for value in list(at, statements)? {
        imports.extend(statement(at, value, files)?);
    }
    let reading = read(&Codebase {
        files: files.to_vec(),
        roots: texts(at, roots)?,
        imports,
    });
    let read_external: BTreeSet<_> = reading
        .external
        .into_iter()
        .map(
            |External {
                 file,
                 package,
                 loads,
             }| (file, package, loads),
        )
        .collect();
    let read_missing: BTreeSet<_> = reading
        .missing
        .into_iter()
        .map(|Missing { file, name, loads }| (file, name, loads))
        .collect();
    for (what, read, stated) in [
        ("external packages", read_external, external),
        ("missing imports", read_missing, missing),
    ] {
        if read != stated {
            return Err(at.fault(
                statements.span().start,
                &format!(
                    "The statements keep the {what} {read:?}, and the graph states {stated:?}."
                ),
            ));
        }
    }
    Ok(reading.edges)
}
