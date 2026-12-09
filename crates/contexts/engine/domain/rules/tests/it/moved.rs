// SPDX-License-Identifier: MIT OR Apache-2.0
//! Three moves of a project's history compared across the moves that git finds in them: a vendored folder moved, a package moved under a new root, and modules moved into a subpackage, each a small tree whose cycles stand before and after the move; and a pair whose members' order turns across a move (7.11 and 7.12 of `docs/spec/rules.md`).

use graph::{
    Alignment, Base, Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Selector,
    Snapshot,
};
use ordy_rules::{
    Form, Grain, Identity, Member, Rule, State, Subject, Universe, compare, judge_all,
};

/// Returns a graph of the source files `paths`, each edge of `edges` from
/// a path to a path, certain, at import by an import statement.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn frozen(paths: &[&str], edges: &[(&str, &str)]) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    for (from, to) in edges {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the acyclic rule of every source file.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn acyclic() -> Rule {
    Rule {
        id: "no-cycle".to_owned(),
        form: Form::Acyclic {
            subject: Subject {
                set: Selector::read("kind:source", "").unwrap(),
                grain: Grain::Files,
            },
        },
        followed: Followed::up_to(Point::Mentioned),
        universe: Universe::Sources,
    }
}

/// What a comparison says: each breach of the head by its two members and
/// its state, and each paid breach by its two members.
type Said = (Vec<(String, String, State)>, Vec<(String, String)>);

/// Returns the two members of an acyclic breach.
fn members(identity: &Identity) -> (String, String) {
    let name = |member: &Member| match member {
        Member::File(path) | Member::Unit(path) => path.clone(),
    };
    match identity {
        Identity::Acyclic { first, second, .. } => (name(first), name(second)),
        Identity::Forbid { member, .. } => (name(member), String::new()),
    }
}

/// Returns what the acyclic rule says of the head `new` compared with the
/// base `old`, their files paired by their paths and across `moves`.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn said(old: &Snapshot, new: &Snapshot, moves: &[(&str, &str)]) -> Said {
    let (base, head): (Graph<'_, Base>, Graph<'_, Head>) = (Graph::of(old), Graph::of(new));
    let rules = [acyclic()];
    let (on_base, on_head) = (judge_all(&base, &rules), judge_all(&head, &rules));
    let aligned = Alignment::of(base, head).moved(moves.iter().copied());
    let one = compare(&aligned, &rules, &on_base, &on_head)
        .into_iter()
        .next()
        .unwrap()
        .unwrap();
    let stated = one
        .head
        .iter()
        .map(|stated| {
            let (first, second) = members(&stated.breach.identity);
            (first, second, stated.state)
        })
        .collect();
    let paid = one
        .paid
        .iter()
        .map(|breach| members(&breach.identity))
        .collect();
    (stated, paid)
}

/// Returns each pair of `pairs` with `state`.
fn with(state: State, pairs: &[(&str, &str)]) -> Vec<(String, String, State)> {
    pairs
        .iter()
        .map(|(first, second)| ((*first).to_owned(), (*second).to_owned(), state))
        .collect()
}

/// Returns each pair of `pairs`, owned.
fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(first, second)| ((*first).to_owned(), (*second).to_owned()))
        .collect()
}

/// A vendored folder moved keeps the cycles of its library owed.
///
/// Scenario: a base where `app/__init__.py` imports `app/vendor/web/__init__.py`, which imports `sessions.py`, which imports `adapters.py`, which imports the package back; a head where the folder is `app/_vendor/`, each file the same. The two are compared across the four moves that git finds, and with no move.
///
/// Expected behavior:
/// - across the moves, the head's three pairs of the cycle are owed and nothing is paid;
/// - with no move, the three are new and the base's three are paid.
#[test]
fn a_vendored_folder_moved_keeps_the_cycles_of_its_library_owed() {
    let tree = |folder: &str| {
        let top = format!("app/{folder}/__init__.py");
        let web = format!("app/{folder}/web/__init__.py");
        let adapters = format!("app/{folder}/web/adapters.py");
        let sessions = format!("app/{folder}/web/sessions.py");
        let (web, adapters, sessions) = (web.as_str(), adapters.as_str(), sessions.as_str());
        frozen(
            &["app/__init__.py", &top, web, adapters, sessions],
            &[
                ("app/__init__.py", web),
                (web, sessions),
                (sessions, adapters),
                (adapters, web),
            ],
        )
    };
    let (old, new) = (tree("vendor"), tree("_vendor"));
    let moves = [
        ("app/vendor/__init__.py", "app/_vendor/__init__.py"),
        ("app/vendor/web/__init__.py", "app/_vendor/web/__init__.py"),
        ("app/vendor/web/adapters.py", "app/_vendor/web/adapters.py"),
        ("app/vendor/web/sessions.py", "app/_vendor/web/sessions.py"),
    ];

    let across = said(&old, &new, &moves);
    let apart = said(&old, &new, &[]);

    let cycle = |folder: &str| {
        let web = format!("app/{folder}/web/__init__.py");
        let adapters = format!("app/{folder}/web/adapters.py");
        let sessions = format!("app/{folder}/web/sessions.py");
        vec![
            (web.clone(), adapters.clone()),
            (web, sessions.clone()),
            (adapters, sessions),
        ]
    };
    let state = |pairs: Vec<(String, String)>, state: State| -> Vec<(String, String, State)> {
        pairs
            .into_iter()
            .map(|(first, second)| (first, second, state))
            .collect()
    };
    assert_eq!(across, (state(cycle("_vendor"), State::Owed), Vec::new()));
    assert_eq!(
        apart,
        (state(cycle("_vendor"), State::New), cycle("vendor"))
    );
}

/// A package moved under a new root keeps its cycle owed.
///
/// Scenario: a base where `app/__init__.py` imports `app/locations.py`, and `app/locations.py` and `app/util.py` import each other; a head where the three stand under `src/app/_internal/` with the same imports, and a new `src/app/__init__.py` imports the package there. The two are compared across the three moves that git finds, and with no move.
///
/// Expected behavior:
/// - across the moves, the one pair of the cycle is owed and nothing is paid;
/// - with no move, it is new and the base's pair is paid.
#[test]
fn a_package_moved_under_a_new_root_keeps_its_cycle_owed() {
    let old = frozen(
        &["app/__init__.py", "app/locations.py", "app/util.py"],
        &[
            ("app/__init__.py", "app/locations.py"),
            ("app/locations.py", "app/util.py"),
            ("app/util.py", "app/locations.py"),
        ],
    );
    let (top, inner) = ("src/app/__init__.py", "src/app/_internal/__init__.py");
    let (locations, util) = (
        "src/app/_internal/locations.py",
        "src/app/_internal/util.py",
    );
    let new = frozen(
        &[top, inner, locations, util],
        &[
            (top, inner),
            (inner, locations),
            (locations, util),
            (util, locations),
        ],
    );
    let moves = [
        ("app/__init__.py", inner),
        ("app/locations.py", locations),
        ("app/util.py", util),
    ];

    let across = said(&old, &new, &moves);
    let apart = said(&old, &new, &[]);

    assert_eq!(
        across,
        (with(State::Owed, &[(locations, util)]), Vec::new())
    );
    assert_eq!(
        apart,
        (
            with(State::New, &[(locations, util)]),
            owned(&[("app/locations.py", "app/util.py")])
        )
    );
}

/// Modules moved into a subpackage keep the cycle of a module moved by likeness owed.
///
/// Scenario: a base where `app/main.py` and `app/basecommand.py` import each other, and `app/basecommand.py` imports `app/cmdoptions.py` and `app/status_codes.py`; a head where the last three stand in `app/cli/`, `basecommand.py` moved to `base_command.py`, with the same imports, `app/main.py` staying. The two are compared across the three moves that git finds, the move by likeness among them, and with no move.
///
/// Expected behavior:
/// - across the moves, the one pair of the cycle, between `app/cli/base_command.py` and `app/main.py`, is owed and nothing is paid;
/// - with no move, it is new and the base's pair is paid.
#[test]
fn modules_moved_into_a_subpackage_keep_the_cycle_of_a_module_moved_by_likeness_owed() {
    let old = frozen(
        &[
            "app/basecommand.py",
            "app/cmdoptions.py",
            "app/main.py",
            "app/status_codes.py",
        ],
        &[
            ("app/basecommand.py", "app/cmdoptions.py"),
            ("app/basecommand.py", "app/main.py"),
            ("app/basecommand.py", "app/status_codes.py"),
            ("app/main.py", "app/basecommand.py"),
        ],
    );
    let (command, options, codes) = (
        "app/cli/base_command.py",
        "app/cli/cmdoptions.py",
        "app/cli/status_codes.py",
    );
    let new = frozen(
        &[
            "app/cli/__init__.py",
            command,
            options,
            codes,
            "app/main.py",
        ],
        &[
            (command, options),
            (command, "app/main.py"),
            (command, codes),
            ("app/main.py", "app/cli/__init__.py"),
            ("app/main.py", command),
        ],
    );
    let moves = [
        ("app/basecommand.py", command),
        ("app/cmdoptions.py", options),
        ("app/status_codes.py", codes),
    ];

    let across = said(&old, &new, &moves);
    let apart = said(&old, &new, &[]);

    assert_eq!(
        across,
        (with(State::Owed, &[(command, "app/main.py")]), Vec::new())
    );
    assert_eq!(
        apart,
        (
            with(State::New, &[(command, "app/main.py")]),
            owned(&[("app/basecommand.py", "app/main.py")])
        )
    );
}

/// A pair whose members' order turns across a move is owed.
///
/// Scenario: a base where `app/main.py` and `app/util.py` import each other; a head where `app/util.py` is `app/_util.py`, with the same imports, so that the pair, `app/main.py` first in the base, is `app/_util.py` first in the head. The two are compared across the move, and with no move.
///
/// Expected behavior:
/// - across the move, the head's pair of `app/_util.py` and `app/main.py` is owed and nothing is paid;
/// - with no move, it is new and the base's pair is paid.
#[test]
fn a_pair_whose_members_order_turns_across_a_move_is_owed() {
    let old = frozen(
        &["app/main.py", "app/util.py"],
        &[
            ("app/main.py", "app/util.py"),
            ("app/util.py", "app/main.py"),
        ],
    );
    let new = frozen(
        &["app/_util.py", "app/main.py"],
        &[
            ("app/_util.py", "app/main.py"),
            ("app/main.py", "app/_util.py"),
        ],
    );

    let across = said(&old, &new, &[("app/util.py", "app/_util.py")]);
    let apart = said(&old, &new, &[]);

    assert_eq!(
        across,
        (
            with(State::Owed, &[("app/_util.py", "app/main.py")]),
            Vec::new()
        )
    );
    assert_eq!(
        apart,
        (
            with(State::New, &[("app/_util.py", "app/main.py")]),
            owned(&[("app/main.py", "app/util.py")])
        )
    );
}
