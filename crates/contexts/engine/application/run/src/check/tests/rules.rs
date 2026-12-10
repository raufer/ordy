// SPDX-License-Identifier: MIT OR Apache-2.0
//! The default rules judged on the head and its base: their breaches as findings, the missing imports left undecided by why, the head's profile in a few lines, and a rule that holds missing names where they are refused, judged on no graph, a route that pytest's loading alone closes, which they do not follow, and what a bare name names through a basedir, which they follow (3.1, 3.7, 4.1, 4.2 and 4.4 of `docs/spec/check.md`, section 11 of `docs/spec/rules.md`).

use graph::{Base, Builder, Followed, Graph, Head, Kind, Point, Selector, Snapshot};
use ports::MemoryProjects;
use rules::{DefaultRule, Forbids, Form, Grain, Rule, Subject, Universe, defaults};

use super::{engine, history, judged};
use crate::check::{Undecided, Verdict, ruled};

/// A head whose base holds no codebase: a cycle at import of `a` and `b`; an import in a function's body and one for types only, which close none; a missing import `shop.nope`; one caught, one looked up in a module, one installed by `plug/__init__.py`, one by a file with no module name, and one by a test file; and an environment, `venv`, whose file writes a missing import too.
const HEAD: [(&str, &str); 14] = [
    ("shop/__init__.py", ""),
    ("shop/a.py", "import shop.b\nimport shop.later\n"),
    ("shop/b.py", "import shop.a\nimport shop.typed\n"),
    ("shop/later.py", "def f():\n    import shop.a\n"),
    (
        "shop/typed.py",
        "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import shop.b\n",
    ),
    ("shop/c.py", "import shop.nope\n"),
    (
        "shop/d.py",
        "try:\n    import shop.gone\nexcept ImportError:\n    pass\n",
    ),
    ("shop/e.py", "import shop.b.x\n"),
    (
        "plug/__init__.py",
        "import sys\nsys.modules['plug.made'] = sys\n",
    ),
    ("shop/f.py", "import plug.made\n"),
    ("my-tools/run.py", "import shop.lost\n"),
    ("tests/test_a.py", "import shop.held\n"),
    ("venv/pyvenv.cfg", "home = /usr\n"),
    ("venv/lib/x.py", "import shop.inside\n"),
];

/// The default rules each find their breaches of the head, as findings with their state, chain, cause, span, why and fix; the missing rule counts what it leaves undecided by why; the profile's lines leave the environment out.
///
/// Scenario: the base, `c1`, holds `README.md` alone; the head, the working tree and `c2`, holds `HEAD`. The check is asked.
///
/// Expected behavior:
/// - the cycle rule is broken by the cycle of `a` and `b` alone, new, its chain from `a` to `b` and back to `a`, its two hops its cause and its span at the first, saying that the two now load each other;
/// - the missing rule is broken by `shop/c.py`'s `shop.nope` alone, new, at its line;
/// - it leaves four imports undecided: one installed, one caught, one looked up in a module and one with no module name, `plug/__init__.py` the one file that installs names; the test file's and the environment's count nowhere;
/// - nothing is owed or paid;
/// - the profile's lines count the one cycle and leave out the environment `venv`.
#[test]
fn the_default_rules_find_their_breaches_and_count_what_is_left_undecided() {
    let engine = engine(
        &HEAD,
        history(&[("README.md", "# shop\n")], &HEAD),
        MemoryProjects::new(),
    );

    let judged = judged(&engine).unwrap();

    let [cycle, missing] = &judged.new[..] else {
        panic!("two new breaches: {:?}", judged.new);
    };
    assert_eq!(cycle.fingerprint, ["shop/a.py", "shop/b.py"]);
    let route: Vec<(&str, &str)> = cycle
        .chain
        .iter()
        .map(|hop| (hop.file.as_str(), hop.imports.as_str()))
        .collect();
    assert_eq!(
        route,
        [("shop/a.py", "shop/b.py"), ("shop/b.py", "shop/a.py")]
    );
    assert_eq!(
        cycle.message,
        "shop/a.py and shop/b.py now load each other at import."
    );
    assert_eq!(
        (cycle.cause.clone(), cycle.span.clone()),
        (Some(vec![0, 1]), ("shop/a.py".to_owned(), Some(1)))
    );
    assert_eq!(cycle.why, defaults()[0].why);
    assert_eq!(missing.fingerprint, ["shop/c.py", "shop.nope"]);
    assert_eq!(
        missing.message,
        "shop/c.py imports shop.nope, which names nothing in the codebase."
    );
    assert_eq!(
        (missing.chain[0].imports.as_str(), missing.span.clone()),
        ("missing:shop.nope", ("shop/c.py".to_owned(), Some(1)))
    );
    let verdicts: Vec<(&str, Option<Verdict>, usize)> = judged
        .rules
        .iter()
        .map(|rule| (rule.id.as_str(), rule.verdict, rule.new.certain))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("ordy/no-cycle-at-import", Some(Verdict::Broken), 1),
            ("ordy/no-missing-import", Some(Verdict::Broken), 1),
        ]
    );
    assert_eq!(judged.rules[0].undecided, None);
    assert_eq!(
        judged.rules[1].undecided,
        Some(Undecided {
            total: 4,
            installed: 1,
            caught: 1,
            in_a_module: 1,
            no_module_name: 1,
            installers: vec!["plug/__init__.py".to_owned()],
        })
    );
    assert!(judged.owed.is_empty() && judged.paid.is_empty());
    assert_eq!(judged.profile.cycles().len(), 1);
    assert_eq!(judged.profile.unread().left_out().environments(), ["venv"]);
}

/// An import in a main guard's body closes no cycle at import, written either way round; one in that `if`'s `else` does.
///
/// Scenario: the base, `c1`, holds `README.md` alone; the head holds a package `shop` whose `a.py` and `c.py` import `shop.b` at their top level, and whose `b.py` imports `shop.a` in the body of `if __name__ == "__main__":`, `shop.c` in that `if`'s `else`, and `shop.a` again under `if '__main__' == __name__:`. The check is asked.
///
/// Expected behavior:
/// - the cycle rule is broken by the cycle of `b` and `c` alone, new;
/// - `a` and `b`, which load each other only through the main guards, are no breach.
#[test]
fn an_import_in_a_main_guard_closes_no_cycle_at_import() {
    let head = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "import shop.b\n"),
        (
            "shop/b.py",
            "if __name__ == \"__main__\":\n    import shop.a\nelse:\n    import shop.c\nif '__main__' == __name__:\n    import shop.a\n",
        ),
        ("shop/c.py", "import shop.b\n"),
    ];
    let engine = engine(
        &head,
        history(&[("README.md", "# shop\n")], &head),
        MemoryProjects::new(),
    );

    let judged = judged(&engine).unwrap();

    let fingerprints: Vec<[String; 2]> = judged
        .new
        .iter()
        .map(|breach| breach.fingerprint.clone())
        .collect();
    assert_eq!(fingerprints, [["shop/b.py", "shop/c.py"]]);
}

/// Returns the graph of one source file, frozen.
fn one_file() -> Snapshot {
    let mut builder = Builder::default();
    builder.file("a.py", Kind::Source);
    builder.module("a.py", "a");
    builder.freeze().unwrap()
}

/// A rule that holds missing names where they are refused is judged on no graph, and says where; the rules beside it are judged.
///
/// Scenario: the cycle rule and a forbid whose subject is `missing:` are judged on a head and a base of one file.
///
/// Expected behavior:
/// - the cycle rule is kept;
/// - the forbid is not judged, refused for the missing names in its subject, and finds nothing.
#[test]
fn a_rule_that_holds_missing_names_where_they_are_refused_is_judged_on_no_graph() {
    let [cycle, _] = defaults();
    let misplaced = DefaultRule {
        rule: Rule {
            id: "shop/no-missing-subject".to_owned(),
            form: Form::Forbid {
                subject: Subject {
                    set: Selector::every_missing(),
                    grain: Grain::Files,
                },
                to: Selector::of_kind(Kind::Source),
                forbids: Forbids::Naming,
                avoiding: None,
            },
            followed: Followed::up_to(Point::Mentioned),
            universe: Universe::Sources,
        },
        why: "",
        fix: "",
    };
    let (head, base) = (one_file(), one_file());
    let (head, base): (Graph<'_, Head>, Graph<'_, Base>) = (Graph::of(&head), Graph::of(&base));

    let ruled = ruled(&head, &[(base, &Vec::new())], &[cycle, misplaced], &[]);

    let said: Vec<(Option<Verdict>, Option<&str>)> = ruled
        .rules
        .iter()
        .map(|rule| (rule.verdict, rule.refused.as_deref()))
        .collect();
    assert_eq!(
        said,
        [
            (Some(Verdict::Kept), None),
            (
                None,
                Some(
                    "The rule holds `missing:` in the rule's subject. A missing name is reached by no route, so this version reads `missing:` only in the second set of a forbid with `direct = true`, outside every walk: move it there or remove it."
                )
            ),
        ]
    );
    assert!(ruled.new.is_empty() && ruled.owed.is_empty());
}

/// A route that the edges of pytest's loading alone close is no breach of the default rules: they follow the edges by an import statement alone, and each edge of pytest's loading has a test file at one end, which the universe of the sources leaves out.
///
/// Scenario: the base holds `README.md` alone; the head holds a package `shop` whose conftest imports `shop/a.py`, a source file in the conftest's scope, beside a test module that imports nothing; so `shop/a.py` and the conftest load each other only through the edge of pytest's loading from the first to the second, and the test module reaches the package's file only through one. The check is asked.
///
/// Expected behavior:
/// - both default rules are kept, with no breach new, owed or paid;
/// - the profile's lines count no cycle.
#[test]
fn a_route_that_pytest_s_loading_alone_closes_is_no_breach_of_the_default_rules() {
    let head = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "x = 1\n"),
        ("shop/conftest.py", "import shop.a\n"),
        ("shop/test_a.py", ""),
    ];
    let engine = engine(
        &head,
        history(&[("README.md", "# shop\n")], &head),
        MemoryProjects::new(),
    );

    let judged = judged(&engine).unwrap();

    let verdicts: Vec<(&str, Option<Verdict>)> = judged
        .rules
        .iter()
        .map(|rule| (rule.id.as_str(), rule.verdict))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("ordy/no-cycle-at-import", Some(Verdict::Kept)),
            ("ordy/no-missing-import", Some(Verdict::Kept)),
        ]
    );
    assert!(judged.new.is_empty() && judged.owed.is_empty() && judged.paid.is_empty());
    assert_eq!(judged.profile.cycles().len(), 0);
}

/// The default rules follow what a statement names through a basedir: two source files beside a conftest that name each other by their bare names close a cycle at import, and a bare name of a module there that names a module below it writes no missing import.
///
/// Scenario: the base, `c1`, holds `README.md` alone; the head holds the folder `testing`, with no `__init__.py`, whose conftest makes it a basedir (2.68 of `docs/spec/graph.md`), and the source files `testing/a.py`, which imports `b`, `testing/b.py`, which imports `a`, and `testing/c.py`, which imports `a.nothing`. Before bare names were read, each of the three names read as an external package, and both rules were kept. The check is asked.
///
/// Expected behavior:
/// - the cycle rule is broken by the cycle of `testing/a.py` and `testing/b.py` alone, new, at the first's line;
/// - the missing rule is kept: `a.nothing`, read through the basedir, writes no missing import (2.70).
#[test]
fn the_default_rules_follow_what_a_bare_name_names_through_a_basedir() {
    let head = [
        ("testing/conftest.py", ""),
        ("testing/a.py", "import b\n"),
        ("testing/b.py", "import a\n"),
        ("testing/c.py", "import a.nothing\n"),
    ];
    let engine = engine(
        &head,
        history(&[("README.md", "# shop\n")], &head),
        MemoryProjects::new(),
    );

    let judged = judged(&engine).unwrap();

    let verdicts: Vec<(&str, Option<Verdict>)> = judged
        .rules
        .iter()
        .map(|rule| (rule.id.as_str(), rule.verdict))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("ordy/no-cycle-at-import", Some(Verdict::Broken)),
            ("ordy/no-missing-import", Some(Verdict::Kept)),
        ]
    );
    let new: Vec<([String; 2], Option<u32>)> = judged
        .new
        .iter()
        .map(|breach| (breach.fingerprint.clone(), breach.span.1))
        .collect();
    assert_eq!(
        new,
        [(
            ["testing/a.py".to_owned(), "testing/b.py".to_owned()],
            Some(1)
        )]
    );
}
