// SPDX-License-Identifier: MIT OR Apache-2.0
//! The links that are left out, each with its path and why, and whether the reading of the tree's links is cut at the bound: as they are written, read back and refused (5.7, 5.10 to 5.12 and 2.14 of `docs/spec/profile.md`).

use serde_json::{Value, json};

use super::example::{example, expected_at, meets, planted, refused_at};
use crate::{Bounded, LeftLink, NotThrough, Profile};

mod through;

/// The list of the links left out, by its path in a profile.
const LINKS: &str = "unread.left_out.links";
/// The mark of a reading cut at the bound, by its path in a profile.
const CUT: &str = "unread.cut_at_bound";

/// Returns `links`, each a path and a why, as a list of a profile that names every one of them.
fn listing(links: &[(&str, &str)]) -> Value {
    let items: Vec<Value> = links
        .iter()
        .map(|(path, why)| json!({ "path": path, "why": why }))
        .collect();
    json!({ "count": items.len(), "total": items.len(), "truncated": false, "links": items })
}

/// Each link left out is written with its path and its why, one of the four words, in the order of the paths, and the profile reads back as it was written.
///
/// Scenario: the example's profile is given four links left out, one for each why: `gone` as leading to nothing, `late` as past the bound, `self` as a loop and `venv` as leading outside; and is said to be cut at the bound. It is written as its value, held to the committed schema, and read.
///
/// Expected behavior:
/// - `unread.left_out.links` is exactly the value below: `count`, `total`, `truncated`, and under `links` each link's `path` and `why`, the four words being `nothing`, `bound`, `loop` and `outside`;
/// - `unread.cut_at_bound` is `true`, written after `left_out`;
/// - the value meets the committed schema, and reads back as the profile that was written.
#[test]
fn each_link_left_out_is_written_with_its_path_and_why_and_reads_back() {
    let link = |path: &str, why| LeftLink {
        path: path.to_owned(),
        why,
    };
    let mut profile = example();
    profile.unread.left_out.links = Bounded::of(vec![
        link("gone", NotThrough::Nothing),
        link("late", NotThrough::Bound),
        link("self", NotThrough::Loop),
        link("venv", NotThrough::Outside),
    ]);
    profile.unread.cut_at_bound = true;

    let value = profile.value();

    assert_eq!(
        value["unread"]["left_out"]["links"].to_string(),
        r#"{"count":4,"total":4,"truncated":false,"links":[{"path":"gone","why":"nothing"},{"path":"late","why":"bound"},{"path":"self","why":"loop"},{"path":"venv","why":"outside"}]}"#
    );
    let keys: Vec<&String> = value["unread"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["not_admitted", "capped", "left_out", "cut_at_bound"]);
    assert_eq!(value["unread"]["cut_at_bound"], json!(true));
    assert!(meets(&value));
    assert_eq!(Profile::read(&value), Ok(profile));
}

/// A reader refuses links left out that are not written as the page writes them: out of the order of their paths, a path twice, a why of another word, a link with no path or no why, and a list of paths alone.
///
/// Scenario: the example's profile is read with its list of links changed one way at a time: `venv` before `gone`; `venv` twice; a why `broken`; a link with an empty path; a link with no `why`; and a list that names its paths under `files`, with no `links`. The three that a schema can state are held to the committed schema too.
///
/// Expected behavior:
/// - the first two are refused at `unread.left_out.links`, for links in the order of their written paths, each path once;
/// - the other four are refused there as no list of links;
/// - the committed schema refuses the why of another word, the empty path and the link with no `why`.
#[test]
fn a_reader_refuses_links_left_out_that_are_not_written_as_the_page_writes_them() {
    let ordered = "links in the order of their written paths, each path once";
    let with =
        |links: Value| move |profile: &mut Value| profile["unread"]["left_out"]["links"] = links;
    let outside = [("venv", "outside")];

    assert_eq!(
        expected_at(
            LINKS,
            with(listing(&[("venv", "outside"), ("gone", "nothing")]))
        ),
        Some(ordered)
    );
    assert_eq!(
        expected_at(
            LINKS,
            with(listing(&[("venv", "outside"), ("venv", "loop")]))
        ),
        Some(ordered)
    );
    let unwritten = [
        listing(&[("venv", "broken")]),
        listing(&[("", "outside")]),
        json!({ "count": 1, "total": 1, "truncated": false, "links": [{ "path": "venv" }] }),
        json!({ "count": 1, "total": 1, "truncated": false, "files": ["venv"] }),
    ];
    for links in &unwritten {
        let refused = expected_at(LINKS, with(links.clone()));
        assert!(
            refused.is_some_and(|expected| expected != ordered),
            "{links}: {refused:?}"
        );
    }
    for links in unwritten.iter().take(3) {
        assert!(!meets(&planted(with(links.clone()))), "{links}");
    }
    assert!(meets(&planted(with(listing(&outside)))));
}

/// A reader holds the mark of a reading cut at the bound to the links that the list names: it is refused where it is absent or no boolean, where it is `true` and a whole list names no link past the bound, and where it is `false` and a link named is past the bound.
///
/// Scenario: the example's profile, whose one link leads outside, is read with the mark absent, and as the text `true`; with the mark `true` as its list stands; with its link said to be past the bound, the mark `false` and then `true`; and with the mark `true` and then `false` beside a list that counts 150 links and names the first 100, none past the bound.
///
/// Expected behavior:
/// - the mark absent and the mark as a text are refused at `unread.cut_at_bound`, and the committed schema refuses both;
/// - `true` beside a whole list with no link past the bound is refused there, and so is `false` beside a link past the bound;
/// - `true` beside a link past the bound is read as cut;
/// - beside a truncated list that names no link past the bound, `true` and `false` are each read.
#[test]
fn a_reader_holds_the_mark_of_a_reading_cut_at_the_bound_to_the_links_named() {
    let cut = |mark: Value| move |profile: &mut Value| profile["unread"]["cut_at_bound"] = mark;
    let past = |mark: bool| {
        move |profile: &mut Value| {
            profile["unread"]["left_out"]["links"] = listing(&[("venv", "bound")]);
            profile["unread"]["cut_at_bound"] = json!(mark);
        }
    };
    let truncated = |mark: bool| {
        planted(|profile| {
            let links: Vec<Value> = (0..100)
                .map(|at| json!({ "path": format!("l{at:03}"), "why": "nothing" }))
                .collect();
            profile["unread"]["left_out"]["links"] =
                json!({ "count": 100, "total": 150, "truncated": true, "links": links });
            profile["unread"]["cut_at_bound"] = json!(mark);
        })
    };
    let absent = |profile: &mut Value| {
        profile["unread"]
            .as_object_mut()
            .unwrap()
            .remove("cut_at_bound");
    };

    assert_eq!(refused_at(absent), Some(CUT));
    assert_eq!(refused_at(cut(json!("true"))), Some(CUT));
    assert!(!meets(&planted(absent)));
    assert!(!meets(&planted(cut(json!("true")))));
    assert_eq!(refused_at(cut(json!(true))), Some(CUT));
    assert_eq!(refused_at(past(false)), Some(CUT));
    let read = Profile::read(&planted(past(true))).map(|profile| profile.unread.cut_at_bound);
    assert_eq!(read, Ok(true));
    let read = |mark| Profile::read(&truncated(mark)).map(|profile| profile.unread.cut_at_bound);
    assert_eq!(read(true), Ok(true));
    assert_eq!(read(false), Ok(false));
}

/// A reader refuses a link whose `why` is one of the four words in another case of its letters.
///
/// Scenario: the example's profile is read with its one link, `venv`, given the why `Outside`, and then `BOUND` beside the mark `true`.
///
/// Expected behavior:
/// - each of the two is refused at `unread.left_out.links`.
#[test]
fn a_reader_refuses_a_why_of_a_link_in_another_case_of_its_letters() {
    let capital = |profile: &mut Value| {
        profile["unread"]["left_out"]["links"] = listing(&[("venv", "Outside")]);
    };
    let shouted = |profile: &mut Value| {
        profile["unread"]["left_out"]["links"] = listing(&[("venv", "BOUND")]);
        profile["unread"]["cut_at_bound"] = json!(true);
    };

    assert_eq!(refused_at(capital), Some(LINKS));
    assert_eq!(refused_at(shouted), Some(LINKS));
}

/// A truncated list of links is still held to the order of its paths, and the mark of a reading cut at the bound to a link past the bound that it names.
///
/// Scenario: the example's profile is read with a list that counts 150 links and names the first 100, `l000` to `l099`, each leading to nothing: with `l050` said to be past the bound, beside the mark `false` and then `true`; and, beside the mark `false`, with `l050` and `l051` in each other's places.
///
/// Expected behavior:
/// - `false` beside the link past the bound is refused at `unread.cut_at_bound`, and `true` beside it is read as cut;
/// - the two links out of their order are refused at `unread.left_out.links`, for the order of the links.
#[test]
fn a_truncated_list_of_links_is_held_to_its_order_and_to_a_link_past_the_bound() {
    let truncated = |change: fn(&mut Vec<Value>), mark: bool| {
        move |profile: &mut Value| {
            let mut links: Vec<Value> = (0..100)
                .map(|at| json!({ "path": format!("l{at:03}"), "why": "nothing" }))
                .collect();
            change(&mut links);
            profile["unread"]["left_out"]["links"] =
                json!({ "count": 100, "total": 150, "truncated": true, "links": links });
            profile["unread"]["cut_at_bound"] = json!(mark);
        }
    };
    let past: fn(&mut Vec<Value>) = |links| links[50]["why"] = json!("bound");
    let swapped: fn(&mut Vec<Value>) = |links| links.swap(50, 51);

    let read =
        Profile::read(&planted(truncated(past, true))).map(|profile| profile.unread.cut_at_bound);

    assert_eq!(refused_at(truncated(past, false)), Some(CUT));
    assert_eq!(read, Ok(true));
    assert_eq!(
        expected_at(LINKS, truncated(swapped, false)),
        Some("links in the order of their written paths, each path once")
    );
}
