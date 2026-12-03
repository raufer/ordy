// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaves `why`, `reach` and `dependents` on the program's tree over an engine in memory: how their options are read, what their arguments carry, their refusals, and the next actions made from what the application found (sections 1, 4 and 5 of `docs/spec/questions.md`).

use std::ffi::OsStr;
use std::sync::Arc;

use ::run::{
    Chain, Found, Hop, HopWord, InMemory, Members, Part, Question, Sure, Unasked, Witness,
};
use serde_json::Value;

use crate::{Answered, answer, tree};

/// The version of the program in these tests: a stand-in, since the host gives the real one.
const AT: &str = "1.2.3";

/// The current folder, as the engine in memory keys what it answers.
const HERE: &str = ".";

/// Returns the answer of the program's tree over `engine` to `line`, split at each space.
fn asked(engine: InMemory, line: &str) -> Answered {
    let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
    answer(&tree(Arc::new(engine)), &words, None, AT)
}

/// Returns the reason of the refusal of `answered`, its details and its exit; or `ok` and its exit for a result.
fn told(answered: &Answered) -> (String, String, u8) {
    let line = answered.output().value();
    let reason = line["error"]["reason"].as_str().unwrap_or("ok").to_owned();
    (
        reason,
        line["error"]["details"].to_string(),
        answered.exit(),
    )
}

/// Returns the arguments of the line of `answered`, as text.
fn args(answered: &Answered) -> String {
    answered.output().value()["args"].to_string()
}

/// Returns the commands of the next actions of `answered`.
fn next(answered: &Answered) -> Vec<String> {
    answered
        .output()
        .next_actions()
        .iter()
        .map(|action| action.command.clone())
        .collect()
}

/// Returns the question of `asked`, with the second set `to`.
fn to(asked: &str, to: &str) -> Question {
    Question {
        asked: asked.to_owned(),
        to: Some(to.to_owned()),
        ..Question::default()
    }
}

/// Returns the question of `asked` alone.
fn of(asked: &str) -> Question {
    Question {
        asked: asked.to_owned(),
        ..Question::default()
    }
}

/// Returns the hop from `file` into `imports`, certain, at import, by an import statement.
fn hop(file: &str, imports: &str) -> Hop {
    Hop {
        file: file.to_owned(),
        line: Some(1),
        imports: imports.to_owned(),
        sure: Sure::Certain,
        when: HopWord::AtImport,
        mechanism: "import statement".to_owned(),
    }
}

/// Returns the chain from `a.py` to `end` along `nodes`, the route's nodes after `a.py`, or none where `nodes` is none, with `found` as what its sets name.
fn chain(end: &str, nodes: Option<&[&str]>, found: Found) -> Chain {
    let witness = nodes.map(|nodes| {
        let mut from = "a.py";
        let hops = nodes
            .iter()
            .map(|node| {
                let made = hop(from, node);
                from = node;
                made
            })
            .collect();
        Witness {
            sure: Sure::Certain,
            weakest: Some(HopWord::AtImport),
            start: "a.py".to_owned(),
            end: end.to_owned(),
            hops,
        }
    });
    Chain {
        from: "//a.py".to_owned(),
        to: format!("//{end}"),
        when: "mentioned".to_owned(),
        avoiding: None,
        witness,
        found,
    }
}

/// Returns what was found of the sets `asked` and `to`.
fn found(asked: Option<&str>, to: Option<&str>) -> Found {
    Found {
        asked: asked.map(str::to_owned),
        to: to.map(str::to_owned),
    }
}

/// A value option takes the word after it or the text after its `=`, a value that begins with `-` only after `=`, and the line's arguments carry each part by the option's name less its `--`.
///
/// Scenario: on an engine that answers `why a.py --to b.py` and `why a.py --to -b.py`, the lines `why a.py --to b.py`, `why a.py --to=b.py`, `why a.py --to=-b.py` and `reach a.py --when=at-import --only kind:source --exclude=x.py --avoiding y.py` are answered.
///
/// Expected behavior:
/// - the first two ask the same question, and are answered with a result whose `args` are `from` `a.py` and `to` `b.py`;
/// - the third asks of `-b.py`, and its `args` carry `to` `-b.py`;
/// - the last carries `from`, `when`, `only`, `exclude` and `avoiding`, in the order of the line.
#[test]
fn a_value_option_takes_the_next_word_or_the_text_after_its_equals_sign() {
    let engine = || {
        InMemory::new()
            .with_why(
                HERE,
                to("a.py", "b.py"),
                Ok(chain("b.py", None, found(None, None))),
            )
            .with_why(
                HERE,
                to("a.py", "-b.py"),
                Ok(chain("b.py", None, found(None, None))),
            )
    };

    let spaced = asked(engine(), "why a.py --to b.py");
    let joined = asked(engine(), "why a.py --to=b.py");
    let dashed = asked(engine(), "why a.py --to=-b.py");
    let reach = asked(
        InMemory::new(),
        "reach a.py --when=at-import --only kind:source --exclude=x.py --avoiding y.py",
    );

    assert_eq!(told(&spaced).0, "ok");
    assert_eq!(args(&spaced), r#"{"from":"a.py","to":"b.py"}"#);
    assert_eq!(spaced.text(), joined.text());
    assert_eq!(told(&dashed).0, "ok");
    assert_eq!(args(&dashed), r#"{"from":"a.py","to":"-b.py"}"#);
    assert_eq!(
        args(&reach),
        r#"{"from":"a.py","when":"at-import","only":"kind:source","exclude":"x.py","avoiding":"y.py"}"#
    );
}

/// An option given twice or with no value, an option of another leaf, and a line that lacks what its leaf asks for are refused before the engine is asked.
///
/// Scenario: on an engine that answers nothing, the lines `why a.py --to b.py --to c.py`, `why a.py --to`, `why a.py --to -b.py`, `reach a.py --to b.py`, `why a.py`, `why --to b.py`, `dependents` and `reach --when at-import` are answered; then `why a.py --to` under the setting `loud`.
///
/// Expected behavior:
/// - the first is refused `invalid_option_use`, `--to` given `twice`, and the second with `no_value`, each exiting `2`;
/// - in the third, `-b.py` is an option and no value, and is refused `unknown_option` first, exiting `2`;
/// - `reach` with `--to` is refused `unknown_option`, which `why` alone takes, exiting `2`;
/// - `why a.py` lacks `--to`, `why --to b.py` lacks `<from>`, `dependents` lacks `<to>` and `reach --when at-import` lacks `<from>`, each `missing_option`, exiting `2`;
/// - under the setting `loud`, `why a.py --to` is refused `invalid_setting` first, exiting `2`.
#[test]
fn a_misused_option_and_a_missing_part_are_refused_before_the_engine_is_asked() {
    let refused = |line: &str| told(&asked(InMemory::new(), line));
    let usage = |option: &str, why: &str| {
        (
            "invalid_option_use".to_owned(),
            format!(r#"{{"option":"{option}","why":"{why}"}}"#),
            2,
        )
    };
    let missing = |option: &str| {
        (
            "missing_option".to_owned(),
            format!(r#"{{"option":"{option}"}}"#),
            2,
        )
    };

    assert_eq!(
        refused("why a.py --to b.py --to c.py"),
        usage("--to", "twice")
    );
    assert_eq!(refused("why a.py --to"), usage("--to", "no_value"));
    let dashed = refused("why a.py --to -b.py");
    assert_eq!(
        (dashed.0.as_str(), dashed.1.as_str(), dashed.2),
        ("unknown_option", r#"{"option":"-b.py"}"#, 2)
    );
    let unknown = refused("reach a.py --to b.py");
    assert_eq!((unknown.0.as_str(), unknown.2), ("unknown_option", 2));
    assert_eq!(refused("why a.py"), missing("--to"));
    assert_eq!(refused("why --to b.py"), missing("<from>"));
    assert_eq!(refused("dependents"), missing("<to>"));
    assert_eq!(refused("reach --when at-import"), missing("<from>"));
    let words: Vec<String> = ["why", "a.py", "--to"].map(str::to_owned).to_vec();
    let program = tree(Arc::new(InMemory::new()));
    let loud = answer(&program, &words, Some(OsStr::new("loud")), AT);
    assert_eq!(
        (told(&loud).0.as_str(), loud.exit()),
        ("invalid_setting", 2)
    );
}

/// After a witness the next actions seek another route and what loads its end; with no witness, what the first set loads and what loads the second.
///
/// Scenario: an engine answers `why a.py --to d.py` with a witness through `b.py` and `c.py`, `why a.py --to b.py` with one of one hop, `why a.py --to e.py` with none, each set found as one file, and `why a.py --to c` with none, its second set found as `c d.py`, a path that a command line does not carry as written.
///
/// Expected behavior:
/// - each is a result that exits `0`, whether a route is found or not;
/// - after three hops: `why //a.py --to //d.py --avoiding //b.py`, `dependents //d.py`, then the description of `why`;
/// - after one hop: `dependents //b.py`, then the description;
/// - with no witness: `reach //a.py`, `dependents //e.py`, then the description;
/// - with no witness to a path that holds a space: `reach //a.py`, then the description.
#[test]
fn the_next_actions_of_why_are_made_from_the_chain_and_from_what_was_found() {
    let one = |end: &str| found(Some("//a.py"), Some(&format!("//{end}")));
    let engine = InMemory::new()
        .with_why(
            HERE,
            to("a.py", "d.py"),
            Ok(chain("d.py", Some(&["b.py", "c.py", "d.py"]), one("d.py"))),
        )
        .with_why(
            HERE,
            to("a.py", "b.py"),
            Ok(chain("b.py", Some(&["b.py"]), one("b.py"))),
        )
        .with_why(
            HERE,
            to("a.py", "e.py"),
            Ok(chain("e.py", None, one("e.py"))),
        )
        .with_why(
            HERE,
            to("a.py", "c"),
            Ok(chain("c d.py", None, one("c d.py"))),
        );
    let program = tree(Arc::new(engine));
    let ask = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        answer(&program, &words, None, AT)
    };
    let described = "ordy describe why".to_owned();

    let three = ask(&["why", "a.py", "--to", "d.py"]);
    let single = ask(&["why", "a.py", "--to", "b.py"]);
    let none = ask(&["why", "a.py", "--to", "e.py"]);
    let spaced = ask(&["why", "a.py", "--to", "c"]);

    for answered in [&three, &single, &none, &spaced] {
        assert_eq!((told(answered).0.as_str(), answered.exit()), ("ok", 0));
    }
    assert_eq!(
        next(&three),
        [
            "ordy why //a.py --to //d.py --avoiding //b.py".to_owned(),
            "ordy dependents //d.py".to_owned(),
            described.clone(),
        ]
    );
    assert_eq!(
        next(&single),
        ["ordy dependents //b.py".to_owned(), described.clone()]
    );
    assert_eq!(
        next(&none),
        [
            "ordy reach //a.py".to_owned(),
            "ordy dependents //e.py".to_owned(),
            described.clone(),
        ]
    );
    assert_eq!(next(&spaced), ["ordy reach //a.py".to_owned(), described]);
}

/// After a list cut at 100 that was asked of one file, the next actions keep its source files and its test files, up to the same point.
///
/// Scenario: an engine answers `reach a.py --when at-import` with 101 files, and `dependents a.py` with 101 files, each found as one file, and `dependents ext:httpx` with 101 files, found as no file.
///
/// Expected behavior:
/// - after `reach`: `reach //a.py --when at-import --only kind:source`, the same with `kind:test`, then the description of `reach`;
/// - after `dependents a.py`: `dependents //a.py --only kind:source`, the same with `kind:test`, then the description of `dependents`;
/// - after `dependents ext:httpx`: the description alone.
#[test]
fn after_a_list_cut_at_100_the_next_actions_keep_its_source_and_its_test_files() {
    let many = |when: &str, asked: Option<&str>| Members {
        selector: "reach(//a.py)".to_owned(),
        when: when.to_owned(),
        files: (0..101)
            .map(|at| (format!("f{at:03}.py"), Sure::Certain))
            .collect(),
        packages: Vec::new(),
        found: found(asked, None),
    };
    let at_import = Question {
        when: Some("at-import".to_owned()),
        ..of("a.py")
    };
    let engine = || {
        InMemory::new()
            .with_reach(
                HERE,
                at_import.clone(),
                Ok(many("at-import", Some("//a.py"))),
            )
            .with_dependents(HERE, of("a.py"), Ok(many("mentioned", Some("//a.py"))))
            .with_dependents(HERE, of("ext:httpx"), Ok(many("mentioned", None)))
    };

    let reach = asked(engine(), "reach a.py --when at-import");
    let dependents = asked(engine(), "dependents a.py");
    let package = asked(engine(), "dependents ext:httpx");

    assert_eq!(
        next(&reach),
        [
            "ordy reach //a.py --when at-import --only kind:source",
            "ordy reach //a.py --when at-import --only kind:test",
            "ordy describe reach",
        ]
    );
    assert_eq!(
        next(&dependents),
        [
            "ordy dependents //a.py --only kind:source",
            "ordy dependents //a.py --only kind:test",
            "ordy describe dependents",
        ]
    );
    assert_eq!(next(&package), ["ordy describe dependents"]);
}

/// A set that names nothing is refused with the engine's refusal, and its next actions ask of the nearest files that a command line carries as written.
///
/// Scenario: an engine refuses `why a.py --to b.py` as its second set naming nothing, `why b.py --to a.py` as its first, each with the nearest files `a.py` and `a b.py`, and `reach b.py` likewise; and `dependents b.py` with `soon`, no point.
///
/// Expected behavior:
/// - each set that names nothing is refused `names_nothing`, exiting `6`, with its option and its canonical form;
/// - for a second set of `why`: `dependents //a.py`, the description of `why`, the list of every leaf; for a first set: `reach //a.py` and the same two;
/// - for `reach`: `reach //a.py`, the description of `reach`, the list; `a b.py`, which holds a space, is named by none;
/// - the point refused is `invalid_point`, exiting `6`, with the description of `dependents` and the list as its next actions.
#[test]
fn a_set_that_names_nothing_is_refused_and_the_nearest_files_are_offered() {
    /// Returns the refusal of a set, given as `part`, that names nothing, as the answer of any question.
    fn nothing<T>(part: Part) -> Result<T, Unasked> {
        Err(Unasked::NamesNothing {
            part,
            selector: "//b.py".to_owned(),
            nearest: vec!["a.py".to_owned(), "a b.py".to_owned()],
        })
    }
    let engine = || {
        InMemory::new()
            .with_why(HERE, to("a.py", "b.py"), nothing(Part::To))
            .with_why(HERE, to("b.py", "a.py"), nothing(Part::Asked))
            .with_reach(HERE, of("b.py"), nothing(Part::Asked))
            .with_dependents(
                HERE,
                Question {
                    when: Some("soon".to_owned()),
                    ..of("b.py")
                },
                Err(Unasked::NoPoint {
                    value: "soon".to_owned(),
                }),
            )
    };
    let listing = "ordy describe".to_owned();

    let second = asked(engine(), "why a.py --to b.py");
    let first = asked(engine(), "why b.py --to a.py");
    let reach = asked(engine(), "reach b.py");
    let point = asked(engine(), "dependents b.py --when soon");

    let names = |option: &str| {
        (
            "names_nothing".to_owned(),
            format!(r#"{{"option":"{option}","selector":"//b.py"}}"#),
            6,
        )
    };
    assert_eq!(told(&second), names("--to"));
    assert_eq!(told(&first), names("<from>"));
    assert_eq!(told(&reach), names("<from>"));
    assert_eq!(
        next(&second),
        [
            "ordy dependents //a.py".to_owned(),
            "ordy describe why".to_owned(),
            listing.clone()
        ]
    );
    assert_eq!(
        next(&first),
        [
            "ordy reach //a.py".to_owned(),
            "ordy describe why".to_owned(),
            listing.clone()
        ]
    );
    assert_eq!(
        next(&reach),
        [
            "ordy reach //a.py".to_owned(),
            "ordy describe reach".to_owned(),
            listing.clone()
        ]
    );
    let refused = told(&point);
    assert_eq!((refused.0.as_str(), refused.2), ("invalid_point", 6));
    assert_eq!(
        next(&point),
        ["ordy describe dependents".to_owned(), listing]
    );
    assert_eq!(
        serde_json::from_str::<Value>(&refused.1).ok(),
        Some(serde_json::json!({"option": "--when", "value": "soon"}))
    );
}
