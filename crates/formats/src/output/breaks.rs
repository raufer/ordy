// SPDX-License-Identifier: MIT OR Apache-2.0
//! Judges a schema that the code states against the committed one, and names each change that a reader of the committed one could not read.
//!
//! [`breaks`] walks both schemas together from the root, and at each place,
//! named as a JSON Pointer from `#`, it finds the kinds that 3.3 of
//! `docs/spec/output.md` lists, as a schema spells them:
//!
//! - a name of `properties` or of `$defs` removed, which removes or renames
//!   a field, or a definition that a reader's types are made from;
//! - a name that `required` lists, no longer listed: a field that was
//!   always present made optional;
//! - a `type` that admits a type the committed one does not, or no `type`
//!   where one stood;
//! - an `enum` that drops a value, or no `enum` where one stood; and an
//!   `enum` that adds a value at a place of [`CLOSED`], a set that 3.4 of
//!   the page declares closed, while any other `enum` may grow;
//! - a `const` changed or removed;
//! - a `minLength` lowered or removed, so that a text may be shorter;
//! - an alternative of `oneOf` or `anyOf` added, which widens what a reader
//!   may meet, and one of `allOf` removed, which loosens what a value must
//!   meet; the alternatives are paired across the two schemas by what tells
//!   each from the others, the target of its `$ref`, else the `const`s of its
//!   properties, else the names it requires, else its whole content, and
//!   each pair is judged as any schema is, so that an order changed is no
//!   break, nor is an alternative removed from a `oneOf` or `anyOf`, nor one
//!   added to an `allOf`;
//! - every other keyword, a `pattern` or a `$ref` among them, changed or
//!   removed, since what it admits cannot be compared in general.
//!
//! A name, a keyword or a value that is added is no break, and neither are
//! the words of `title`, `description`, `$comment` and `examples`, which
//! section 9 of the page leaves uncovered.
//!
//! [`published`] judges the formats that a folder of schemas publishes: each
//! schema is the format that its `$id` names, such as `output.v1`, or else
//! the name of its file without `.json`, wherever it stands, and a format
//! that the committed schemas publish and the new
//! ones do not is a break, since a reader of it loses it; a format that
//! only the new ones publish, as a next version beside the one before, is
//! held to nothing.

use serde_json::{Map, Value};

/// Each set of values that 3.4 of `docs/spec/output.md` declares closed, by
/// its words there, with each place of the committed schemas whose `enum`
/// lists it: a value added at one of these places is a break, and an
/// `enum` anywhere else may grow.
pub(crate) const CLOSED: &[(&str, &[&str])] = &[
    (
        "codes",
        &[
            "#/$defs/Error/properties/code",
            "#/$defs/Leaf/properties/errors/items/properties/code",
            "#/properties/codes/items/properties/name",
            "#/properties/reasons/items/properties/code",
        ],
    ),
    (
        "exit classes",
        &[
            "#/$defs/Leaf/properties/errors/items/properties/exit_class",
            "#/properties/codes/items/properties/exit_class",
            "#/properties/exit_classes/items/properties/number",
        ],
    ),
];

/// Returns each change from `committed` to `now` that a reader of `committed` could not read, as a clause that names its place; none when `now` only adds.
#[must_use]
pub fn breaks(committed: &Value, now: &Value) -> Vec<String> {
    let mut found = Vec::new();
    judge("#", committed, now, &mut found);
    found
}

/// Puts in `found` each break from the schema `was` to `now` at the place `at`.
fn judge(at: &str, was: &Value, now: &Value, found: &mut Vec<String>) {
    let (Value::Object(was), Value::Object(now)) = (was, now) else {
        if was != now {
            found.push(format!(
                "`{at}` is not the schema that the committed file states"
            ));
        }
        return;
    };
    for (keyword, stated) in was {
        let kept = now.get(keyword);
        match keyword.as_str() {
            "title" | "description" | "$comment" | "examples" => {}
            "properties" | "$defs" => named(at, keyword, stated, kept, found),
            "required" => required(at, stated, kept, found),
            "type" => typed(at, stated, kept, found),
            "enum" => listed(at, stated, kept, found),
            "const" if kept != Some(stated) => {
                found.push(format!("`{at}` is no longer the constant `{stated}`"));
            }
            "minLength" => least(at, stated, kept, found),
            "items" => match kept {
                Some(kept) => judge(&format!("{at}/items"), stated, kept, found),
                None => found.push(format!("the `items` of `{at}` is removed")),
            },
            "oneOf" | "anyOf" | "allOf" => alternatives(at, keyword, stated, kept, found),
            _ => other(at, keyword, stated, kept, found),
        }
    }
}

/// Puts in `found` a keyword that `now` no longer states, or states otherwise.
fn other(at: &str, keyword: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    match kept {
        None => found.push(format!("the `{keyword}` of `{at}` is removed")),
        Some(kept) if kept != stated => {
            found.push(format!("the `{keyword}` of `{at}` is changed"));
        }
        Some(_) => {}
    }
}

/// Returns `name` as one step of a JSON Pointer, with `~` and `/` escaped.
fn step(name: &str) -> String {
    name.replace('~', "~0").replace('/', "~1")
}

/// Puts in `found` each name of `properties` or `$defs` that is removed, and the breaks of each name that is kept.
fn named(at: &str, keyword: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Value::Object(stated) = stated else {
        return other(at, keyword, stated, kept, found);
    };
    let empty = Map::new();
    let kept = kept.and_then(Value::as_object).unwrap_or(&empty);
    let what = if keyword == "$defs" {
        "definition"
    } else {
        "property"
    };
    for (name, schema) in stated {
        match kept.get(name) {
            Some(now) => judge(
                &format!("{at}/{keyword}/{}", step(name)),
                schema,
                now,
                found,
            ),
            None => found.push(format!("the {what} `{name}` of `{at}` is removed")),
        }
    }
}

/// Puts in `found` each name that `required` listed and lists no longer.
fn required(at: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Value::Array(stated) = stated else {
        return other(at, "required", stated, kept, found);
    };
    let kept: &[Value] = kept.and_then(Value::as_array).map_or(&[], Vec::as_slice);
    for name in stated {
        if !kept.contains(name) {
            let name = name
                .as_str()
                .map_or_else(|| name.to_string(), str::to_owned);
            found.push(format!("`{at}` no longer requires `{name}`"));
        }
    }
}

/// Returns the types that a `type` names, or none when it is neither a name nor a list of names.
fn types(value: &Value) -> Option<Vec<&str>> {
    match value {
        Value::String(name) => Some(vec![name.as_str()]),
        Value::Array(names) => names.iter().map(Value::as_str).collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Object(_) => None,
    }
}

/// Puts in `found` each type that `now` admits and the committed `type` does not.
fn typed(at: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Some(was) = types(stated) else {
        return other(at, "type", stated, kept, found);
    };
    let Some(kept) = kept else {
        return found.push(format!("`{at}` no longer states its type"));
    };
    let Some(now) = types(kept) else {
        return other(at, "type", stated, Some(kept), found);
    };
    for name in now {
        let admitted = was.contains(&name) || (name == "integer" && was.contains(&"number"));
        if !admitted {
            found.push(format!(
                "the type of `{at}` admits `{name}`, which the committed schema does not"
            ));
        }
    }
}

/// Puts in `found` each value that an `enum` drops, and each that it adds at a place of [`CLOSED`].
fn listed(at: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Value::Array(was) = stated else {
        return other(at, "enum", stated, kept, found);
    };
    let Some(kept) = kept else {
        return found.push(format!("`{at}` no longer lists the values that it admits"));
    };
    let Value::Array(now) = kept else {
        return other(at, "enum", stated, Some(kept), found);
    };
    for value in was.iter().filter(|value| !now.contains(value)) {
        found.push(format!("`{at}` no longer admits `{value}`"));
    }
    let closed = CLOSED.iter().any(|(_, places)| places.contains(&at));
    for value in now.iter().filter(|value| closed && !was.contains(value)) {
        found.push(format!(
            "`{at}` admits `{value}`, outside the closed set that the committed schema lists"
        ));
    }
}

/// Puts in `found` a `minLength` that `now` lowers or no longer states.
fn least(at: &str, stated: &Value, kept: Option<&Value>, found: &mut Vec<String>) {
    let Some(was) = stated.as_u64() else {
        return other(at, "minLength", stated, kept, found);
    };
    match kept.map(Value::as_u64) {
        None => found.push(format!("`{at}` no longer states its least length, {was}")),
        Some(Some(now)) if now < was => found.push(format!(
            "the least length of `{at}` is {now}, below the committed {was}"
        )),
        Some(Some(_)) => {}
        Some(None) => other(at, "minLength", stated, kept, found),
    }
}

/// Returns what tells an alternative from the others of its list: the
/// target of its `$ref`, else the `const` of each of its properties that
/// states one, else the names it requires, else the alternative whole.
fn identity(alternative: &Value) -> Value {
    if let Some(target) = alternative.get("$ref") {
        return serde_json::json!({ "$ref": target });
    }
    let constants: Map<String, Value> = alternative
        .get("properties")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(name, schema)| Some((name.clone(), schema.get("const")?.clone())))
        .collect();
    if !constants.is_empty() {
        return serde_json::json!({ "const": constants });
    }
    alternative.get("required").map_or_else(
        || alternative.clone(),
        |names| serde_json::json!({ "required": names }),
    )
}

/// Puts in `found` the breaks of each pair of alternatives, and each that a
/// reader could not read unpaired: one added to a `oneOf` or an `anyOf`, one
/// removed from an `allOf`.
fn alternatives(
    at: &str,
    keyword: &str,
    stated: &Value,
    kept: Option<&Value>,
    found: &mut Vec<String>,
) {
    let (Value::Array(was), Some(Value::Array(now))) = (stated, kept) else {
        return other(at, keyword, stated, kept, found);
    };
    let mut unpaired: Vec<&Value> = now.iter().collect();
    for (index, alternative) in was.iter().enumerate() {
        let key = identity(alternative);
        match unpaired
            .iter()
            .position(|candidate| identity(candidate) == key)
        {
            Some(place) => {
                let paired = unpaired.remove(place);
                judge(
                    &format!("{at}/{keyword}/{index}"),
                    alternative,
                    paired,
                    found,
                );
            }
            None if keyword == "allOf" => found.push(format!(
                "`{at}` no longer holds the alternative `{alternative}` under `allOf`"
            )),
            None => {}
        }
    }
    if keyword != "allOf" {
        for alternative in unpaired {
            found.push(format!(
                "`{at}` holds the alternative `{alternative}` under `{keyword}`, which the committed schema does not"
            ));
        }
    }
}

/// Returns the format that a schema states: its `$id`, else the name of
/// its file, `name`, without its ending `.json`, as a schema written before
/// it stated an `$id` is named.
fn format_of<'a>(name: &'a str, schema: &'a Value) -> &'a str {
    schema
        .get("$id")
        .and_then(Value::as_str)
        .unwrap_or_else(|| name.strip_suffix(".json").unwrap_or(name))
}

/// Returns each break of a reader of the formats that `committed` publishes,
/// each schema given with the name of its file, against those that `now`
/// publishes, as the name of the file to tell it at and the clause: each
/// committed format is judged against the schema of `now` that states the
/// same format, wherever it stands, and one that `now` does not publish is
/// a break at its committed file's name.
#[must_use]
pub fn published(committed: &[(String, Value)], now: &[(String, Value)]) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (name, was) in committed {
        let format = format_of(name, was);
        match now.iter().find(|(other, schema)| format_of(other, schema) == format) {
            Some((other, schema)) => {
                found.extend(breaks(was, schema).into_iter().map(|how| (other.clone(), how)));
            }
            None => found.push((
                name.clone(),
                format!("the format `{format}`, which the committed schemas publish, is no longer published, and a reader of it loses it"),
            )),
        }
    }
    found
}
