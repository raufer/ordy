// SPDX-License-Identifier: MIT OR Apache-2.0
//! A first layer's selectors and rules, in the pages' words: each operator of the selector page by its name, and each form of the rules page with its parts.
//!
//! A selector is a list of paths; the text `self` or `siblings(self)`; or
//! a table of one operator: `unit`, a name; `reach` or `dependents`, a
//! selector, given its own point, `when`, and its own `mechanisms`, each
//! where the table gives it;
//! `union` or `intersection`, a list of two selectors or more, taken from
//! the first; `difference`, a list of two. A rule is a table of `id`, `form`
//! (`forbid`, `acyclic` or `bound`), `subject` and `grain` (`files` or
//! `units`), and for a forbid `to`, for a bound `count` with `at_least`,
//! `at_most` or both: one rule for each side given; and `when`, the point
//! up to which it follows the edges (`at-import`, `loaded` or `mentioned`),
//! with `mentioned` where none is given, and `mechanisms`, the labels it
//! names, with every mechanism where none is given. A list of mechanisms
//! holds a label at least: a table names none by leaving the key out.

use model::{Followed, Form, Grain, Own, Point, Rule, Selector, Subject};
use toml::de::DeValue;

use super::fields::{At, Fields, Value, list, number, table, text, texts, word};
use super::graphs::Known;

/// Returns the selector that `value` spells.
pub(crate) fn selector(at: At<'_>, value: &Value<'_>, known: &Known) -> Result<Selector, String> {
    let fault = |what: &str| at.fault(value.span().start, what);
    match value.get_ref() {
        DeValue::Array(_) => {
            let paths = texts(at, value)?;
            match paths.iter().find(|path| !known.files.contains(*path)) {
                Some(path) => Err(fault(&format!(
                    "`{path}` is no file of any graph of the layer, so it names nothing."
                ))),
                None => Ok(Selector::Paths(paths)),
            }
        }
        DeValue::String(name) => match name.as_ref() {
            "self" => Ok(Selector::Member),
            "siblings(self)" => Ok(Selector::Siblings),
            other => Err(fault(&format!(
                "`{other}` names no set: a path is given in a list, `self` and `siblings(self)` alone are text."
            ))),
        },
        DeValue::Table(operator) => {
            let mut fields = Fields::new(at, operator, value.span().start);
            let reach = fields.optional("reach");
            let dependents = fields.optional("dependents");
            let following = match (reach, dependents) {
                (Some(part), None) => Some((part, Selector::Reach as Following)),
                (None, Some(part)) => Some((part, Selector::Dependents as Following)),
                (None, None) | (Some(_), Some(_)) => None,
            };
            if let Some((part, following)) = following {
                let own = own(at, &mut fields)?;
                fields.done()?;
                return Ok(following(Box::new(selector(at, part, known)?), own));
            }
            let mut entries = operator.iter();
            let (Some((name, part)), None) = (entries.next(), entries.next()) else {
                return Err(fault(
                    "A table of a selector holds one operator, and nothing else but the point and the mechanisms of a reach or of dependents.",
                ));
            };
            operation(at, name.get_ref(), part, known)
        }
        DeValue::Integer(_) | DeValue::Float(_) | DeValue::Boolean(_) | DeValue::Datetime(_) => {
            Err(fault("The value names no set."))
        }
    }
}

/// Returns the selector of the operator `name` applied to `part`.
fn operation(at: At<'_>, name: &str, part: &Value<'_>, known: &Known) -> Result<Selector, String> {
    let fault = |what: &str| at.fault(part.span().start, what);
    match name {
        "unit" => {
            let unit = text(at, part)?;
            if known.units.contains(&unit) {
                Ok(Selector::unit(&unit))
            } else {
                Err(fault(&format!(
                    "`{unit}` is no unit of any graph of the layer, so it names nothing."
                )))
            }
        }
        "union" | "intersection" | "difference" => {
            let parts = list(at, part)?
                .iter()
                .map(|item| selector(at, item, known))
                .collect::<Result<Vec<_>, _>>()?;
            let mut parts = parts.into_iter();
            let (Some(first), Some(second)) = (parts.next(), parts.next()) else {
                return Err(fault(&format!("`{name}` is given two sets.")));
            };
            let join: fn(Selector, Selector) -> Selector = match name {
                "union" => Selector::union,
                "intersection" => Selector::intersection,
                _ if !parts.as_slice().is_empty() => {
                    return Err(fault("`difference` is given two sets, and no more."));
                }
                _ => Selector::difference,
            };
            Ok(parts.fold(join(first, second), join))
        }
        other => Err(at.fault(
            part.span().start,
            &format!(
                "`{other}` is no operator: `unit`, `union`, `intersection`, `difference`, `reach` and `dependents` are."
            ),
        )),
    }
}

/// Returns the rules of the table `value`, each with the byte of its `id`:
/// one rule, or one for each side of a bound.
pub(crate) fn rule(
    at: At<'_>,
    value: &Value<'_>,
    known: &Known,
) -> Result<(Vec<Rule>, usize), String> {
    let mut fields = Fields::new(at, table(at, value)?, value.span().start);
    let named = fields.required("id")?;
    let id = text(at, named)?;
    let form = word(
        at,
        fields.required("form")?,
        &["forbid", "acyclic", "bound"],
    )?;
    let subject = subject(at, &mut fields, known)?;
    let lacks = |part: &str| {
        at.fault(
            named.span().start,
            &format!("A rule of the form `{form}` has {part}."),
        )
    };
    let rules = match form.as_str() {
        "forbid" => vec![Rule {
            id,
            form: Form::Forbid {
                subject: subject.ok_or_else(|| lacks("a subject"))?,
                to: selector(at, fields.required("to")?, known)?,
            },
            followed: Followed::default(),
        }],
        "acyclic" => vec![Rule {
            id,
            form: Form::Acyclic {
                subject: subject.ok_or_else(|| lacks("a subject"))?,
            },
            followed: Followed::default(),
        }],
        _ => {
            let count = selector(at, fields.required("count")?, known)?;
            let at_least = fields
                .optional("at_least")
                .map(|limit| number(at, limit))
                .transpose()?;
            let at_most = fields
                .optional("at_most")
                .map(|limit| number(at, limit))
                .transpose()?;
            if at_least.is_none() && at_most.is_none() {
                return Err(lacks("a limit, `at_least` or `at_most`"));
            }
            Rule::bound(
                &id,
                subject.as_ref(),
                &count,
                at_least,
                at_most,
                &Followed::default(),
            )
        }
    };
    let own = own(at, &mut fields)?;
    let following = Followed {
        up_to: own.when.unwrap_or(Point::Mentioned),
        mechanisms: own.mechanisms,
    };
    let rules = rules
        .into_iter()
        .map(|rule| Rule {
            followed: following.clone(),
            ..rule
        })
        .collect();
    fields.done()?;
    Ok((rules, named.span().start))
}

/// The constructor of a reach or of dependents, given what it has of its
/// own.
type Following = fn(Box<Selector>, Own) -> Selector;

/// Returns the point and the mechanisms that the table's `when` and
/// `mechanisms` give, each where the table gives it; or a fault where
/// `mechanisms` is a list of no label.
fn own(at: At<'_>, fields: &mut Fields<'_, '_>) -> Result<Own, String> {
    let when = fields
        .optional("when")
        .map(|given| {
            Ok::<_, String>(
                match word(at, given, &["at-import", "loaded", "mentioned"])?.as_str() {
                    "at-import" => Point::AtImport,
                    "loaded" => Point::Loaded,
                    _ => Point::Mentioned,
                },
            )
        })
        .transpose()?;
    let mechanisms = match fields.optional("mechanisms") {
        Some(given) => {
            let named = texts(at, given)?;
            if named.is_empty() {
                return Err(at.fault(
                    given.span().start,
                    "A list of mechanisms names a label at least: leave `mechanisms` out to follow every mechanism.",
                ));
            }
            Some(named.into_iter().collect())
        }
        None => None,
    };
    Ok(Own { when, mechanisms })
}

/// Returns the subject that `subject` and `grain` give, or none where the
/// table gives neither.
fn subject(
    at: At<'_>,
    fields: &mut Fields<'_, '_>,
    known: &Known,
) -> Result<Option<Subject>, String> {
    let set = fields.optional("subject");
    let grain = fields.optional("grain");
    match (set, grain) {
        (Some(set), Some(grain)) => Ok(Some(Subject {
            set: selector(at, set, known)?,
            grain: match word(at, grain, &["files", "units"])?.as_str() {
                "files" => Grain::Files,
                _ => Grain::Units,
            },
        })),
        (None, None) => Ok(None),
        (Some(given), None) | (None, Some(given)) => Err(at.fault(
            given.span().start,
            "A subject is given with its grain, and a grain with its subject.",
        )),
    }
}
