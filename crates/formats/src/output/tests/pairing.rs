// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the alternatives of a list are paired across two schemas where several share what tells them apart, or a pair and two leftovers cost alike.

use serde_json::{Value, json};

use crate::breaks;

/// Alternatives that share what tells them apart are paired so that the fewest breaks result, by trying each pairing where few are left and one pair at a time past them.
///
/// Scenario: two alternatives that share the `const` of `ok` and differ in the property they require are given in the other order, then with the first's property widened to admit `null`; an `allOf` member that requires `b` is given a second required name, `c`; and ten alternatives that share the `const` of `kind`, five on each side, each new one the committed one of the same place with an optional property added.
///
/// Expected behavior:
/// - the two in the other order give no break;
/// - the widened one gives the one break of its own pair: `` the type of `#/oneOf/0/properties/a` admits `null`, which the committed schema does not ``;
/// - the member that requires more gives no break;
/// - the ten, more than are tried, give no break.
#[test]
fn alternatives_that_share_what_tells_them_apart_are_paired_for_the_fewest_breaks() {
    let x = json!({ "type": "object", "properties": { "ok": { "const": true }, "a": { "type": "string" } }, "required": ["a"] });
    let y = json!({ "type": "object", "properties": { "ok": { "const": true }, "b": { "type": "string" } }, "required": ["b"] });
    let mut widened = x.clone();
    widened["properties"]["a"]["type"] = json!(["string", "null"]);
    let listed = |key: &str, alternatives: Vec<Value>| json!({ key: alternatives });
    let kinds = |grown: bool| -> Vec<Value> {
        (0..5)
            .map(|place| {
                let mut alternative =
                    json!({ "properties": { "kind": { "const": "a", "description": place } } });
                if grown {
                    alternative["properties"]["note"] = json!({ "type": "string" });
                }
                alternative
            })
            .collect()
    };

    assert_eq!(
        breaks(
            &listed("oneOf", vec![x.clone(), y.clone()]),
            &listed("oneOf", vec![y.clone(), x.clone()])
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        breaks(
            &listed("oneOf", vec![x, y.clone()]),
            &listed("oneOf", vec![y, widened])
        ),
        ["the type of `#/oneOf/0/properties/a` admits `null`, which the committed schema does not"]
    );
    assert_eq!(
        breaks(
            &listed(
                "allOf",
                vec![json!({ "required": ["a"] }), json!({ "required": ["b"] })]
            ),
            &listed(
                "allOf",
                vec![
                    json!({ "required": ["a"] }),
                    json!({ "required": ["b", "c"] })
                ]
            )
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        breaks(
            &listed("oneOf", kinds(false)),
            &listed("oneOf", kinds(true))
        ),
        Vec::<String>::new()
    );
}

/// Where a pair and two leftovers cost alike, the pair is taken, alike on every run.
///
/// Scenario: an `allOf` whose second member requires `b` is given that member requiring `c` instead, which as a pair costs the one break of `b` no longer required, and as two leftovers the one break of a member removed; the judgment is asked twice.
///
/// Expected behavior:
/// - both answers are the pair's one break, `` `#/allOf/1` no longer requires `b` ``.
#[test]
fn where_a_pair_and_two_leftovers_cost_alike_the_pair_is_taken_alike_on_every_run() {
    let was = json!({ "allOf": [{ "required": ["a"] }, { "required": ["b"] }] });
    let now = json!({ "allOf": [{ "required": ["a"] }, { "required": ["c"] }] });

    let answers = [breaks(&was, &now), breaks(&was, &now)];

    assert_eq!(
        answers,
        [
            vec!["`#/allOf/1` no longer requires `b`".to_owned()],
            vec!["`#/allOf/1` no longer requires `b`".to_owned()]
        ]
    );
}

/// An alternative equal to a committed one is its pair first, then one alone that shares what tells it apart, and only then the pairing of the fewest breaks over all that are left.
///
/// Scenario: in turn, a `oneOf` of one alternative is given a copy of it after a narrower one that would pair as cheaply; an alternative whose `const` of `kind` is `a` is given one of `kind` `b` that pairs with it at one break, beside one of `kind` `a` that pairs at two; and two alternatives that share their `const` are given two whose cheapest first pair is not part of the cheapest whole pairing.
///
/// Expected behavior:
/// - the copy is the pair, and the narrower one is the alternative added: `` `#` holds the alternative `{"properties":{"kind":{"const":"a"}},"required":["kind"]}` under `oneOf`, which the committed schema does not ``;
/// - the one of `kind` `a` is the pair, with its two breaks, and the other is the alternative added;
/// - the cheapest whole pairing gives no break.
#[test]
fn equal_content_comes_first_then_identity_then_the_cheapest_whole_pairing() {
    let listed = |alternatives: Vec<Value>| json!({ "oneOf": alternatives });
    let kind = json!({ "properties": { "kind": { "const": "a" } } });
    let narrower = json!({ "properties": { "kind": { "const": "a" } }, "required": ["kind"] });
    let sized = |kind: &str, size: &str, step: &str| json!({ "properties": { "kind": { "const": kind }, "size": { "type": size }, "step": { "type": step } } });
    let plain = json!({ "properties": { "kind": { "const": "a" } } });
    let with_p = json!({ "properties": { "kind": { "const": "a" }, "p": { "type": "string" } } });
    let worded = json!({ "properties": { "kind": { "const": "a", "description": "one" }, "p": { "type": "string" } } });
    let with_q = json!({ "properties": { "kind": { "const": "a" }, "q": { "type": "string" } } });

    assert_eq!(
        breaks(&listed(vec![kind.clone()]), &listed(vec![narrower, kind])),
        [
            "`#` holds the alternative `{\"properties\":{\"kind\":{\"const\":\"a\"}},\"required\":[\"kind\"]}` under `oneOf`, which the committed schema does not"
        ]
    );
    assert_eq!(
        breaks(
            &listed(vec![sized("a", "integer", "integer")]),
            &listed(vec![
                sized("b", "integer", "integer"),
                sized("a", "string", "string")
            ])
        ),
        [
            "the type of `#/oneOf/0/properties/size` admits `string`, which the committed schema does not",
            "the type of `#/oneOf/0/properties/step` admits `string`, which the committed schema does not",
            "`#` holds the alternative `{\"properties\":{\"kind\":{\"const\":\"b\"},\"size\":{\"type\":\"integer\"},\"step\":{\"type\":\"integer\"}}}` under `oneOf`, which the committed schema does not",
        ]
    );
    assert_eq!(
        breaks(&listed(vec![plain, with_p]), &listed(vec![worded, with_q])),
        Vec::<String>::new()
    );
}
