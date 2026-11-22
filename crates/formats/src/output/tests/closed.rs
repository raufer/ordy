// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sets of values that the page declares closed, held to the page and to the places of the committed schemas.

use serde_json::{Value, json};

use crate::output::breaks::CLOSED;
use crate::{Code, DESCRIPTION_SCHEMA, ExitClass, OUTPUT_SCHEMA, REGISTRY_SCHEMA};

/// The page that states what a reader may rely on, as the tree holds it.
const PAGE: &str = include_str!("../../../../../docs/spec/output.md");

/// Puts in `found` the place of each `enum` under `value`, which stands at `at`, with its values.
fn enums(value: &Value, at: &str, found: &mut Vec<(String, Vec<Value>)>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Array(values)) = map.get("enum") {
                found.push((at.to_owned(), values.clone()));
            }
            for (key, inner) in map {
                let step = key.replace('~', "~0").replace('/', "~1");
                enums(inner, &format!("{at}/{step}"), found);
            }
        }
        Value::Array(items) => {
            for (index, inner) in items.iter().enumerate() {
                enums(inner, &format!("{at}/{index}"), found);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// The closed sets are those that 3.4 of the page declares, and each lists every place of the committed schemas whose `enum` holds its values.
///
/// Scenario: statement 3.4 of `docs/spec/output.md` is read for its sentence on what is closed; every `enum` of the three committed schemas is found, with its place, and sorted into those whose values are codes, those whose values are exit classes, and the rest.
///
/// Expected behavior:
/// - 3.4 says `The six codes and the seven exit classes are closed.`, and the crate has six codes and seven exit classes;
/// - the closed sets are named `codes` and `exit classes`, in that order;
/// - the places of `codes` are each `enum` of code names, and those of `exit classes` each `enum` of exit classes' numbers;
/// - the one other `enum`, a leaf's effects, is at no place of a closed set.
#[test]
fn the_closed_sets_are_those_of_3_4_and_each_lists_every_place_of_its_values() {
    let statement = PAGE
        .lines()
        .find(|line| line.starts_with("4. The set of reasons may grow."))
        .unwrap_or_default();
    let mut found = Vec::new();
    for committed in [OUTPUT_SCHEMA, DESCRIPTION_SCHEMA, REGISTRY_SCHEMA] {
        enums(&serde_json::from_str(committed).unwrap(), "#", &mut found);
    }
    let codes: Vec<Value> = Code::ALL.iter().map(|code| json!(code.name())).collect();
    let classes: Vec<Value> = ExitClass::ALL
        .iter()
        .map(|class| json!(class.number()))
        .collect();
    let places = |of: &[Value]| -> Vec<String> {
        let mut places: Vec<String> = found
            .iter()
            .filter(|(_, values)| values.iter().all(|value| of.contains(value)))
            .map(|(place, _)| place.clone())
            .collect();
        places.sort();
        places
    };
    let closed = |name: &str| -> Vec<String> {
        let mut places: Vec<String> = CLOSED
            .iter()
            .filter(|(set, _)| *set == name)
            .flat_map(|(_, places)| places.iter().map(|place| (*place).to_owned()))
            .collect();
        places.sort();
        places
    };
    let others: Vec<&str> = found
        .iter()
        .filter(|(place, _)| !places(&codes).contains(place) && !places(&classes).contains(place))
        .map(|(place, _)| place.as_str())
        .collect();

    assert!(statement.ends_with("The six codes and the seven exit classes are closed."));
    assert_eq!((Code::ALL.len(), ExitClass::ALL.len()), (6, 7));
    assert_eq!(
        CLOSED.iter().map(|(set, _)| *set).collect::<Vec<_>>(),
        ["codes", "exit classes"]
    );
    assert_eq!(
        (closed("codes"), closed("exit classes")),
        (places(&codes), places(&classes))
    );
    assert_eq!(others, ["#/$defs/Leaf/properties/effect"]);
    assert!(
        !closed("codes")
            .iter()
            .chain(&closed("exit classes"))
            .any(|place| place == others[0])
    );
}
