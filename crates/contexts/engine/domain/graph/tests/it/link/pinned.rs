// SPDX-License-Identifier: MIT OR Apache-2.0
//! The pin of what linking gives: a digest of what `link`, `roots`, `kind`
//! and a freeze give over fixed inputs, held beside [`LINKER`], so that a
//! change to what they give that does not raise [`LINKER`] fails, before a
//! cache keyed by linking's number keeps a wrong graph.
//!
//! The inputs are codebases drawn from a fixed seed by `written.rs`, under
//! given roots, under the roots of several projects and as the small ones
//! of two to four projects, each once as drawn and once varied, so that
//! its statements stand in every guard, its packages define every kind of
//! name and its lists of lazy modules change in every way; and the trees of
//! the reference model's recorded families, each under its roots given and
//! under its projects. Each is read as a run reads it: its roots found by
//! `roots` from its projects' states, each project stating its roots, a
//! root judged by a path under it, nothing, a form not read or an invalid
//! file, each file of the kind that `kind` reads, then linked and frozen.
//! The digest is the seal, the first 8 bytes of the SHA-256, of what each
//! input gives, each part after its length: the roots found or why there
//! are none, then why the codebase is not linked, or the statements counted,
//! the names that several files bear and the snapshot's bytes or why it
//! does not freeze. A census holds that the inputs reach every line of
//! `pinned/census.rs`, what linking reads and what it gives, so that a
//! change to any of them can move the digest.
//!
//! The digest moves in two ways, and the pin is written again in each, as
//! the line that the test's message gives in place of `PINNED` below.
//! Where what linking gives for some codebase has changed, [`LINKER`] is
//! raised first, so that the pin's number moves with it. Where nothing that
//! it gives has changed, and the digest moved because the toolchain, the
//! random generator, the seal, the layout of a snapshot or the inputs
//! themselves did, the pin is written again at the same number, in that
//! change, which says why for its reviewer to read.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::num::NonZeroU32;

use facts::{
    Change, Clause, Defined, Extent, Facts, Guard, Import, Imported, ParseStatus, Place, Within,
    seal,
};
use fastrand::Rng;
use model::recorded::families;
use ordy_graph::{
    Codebase, Graph, Head, LINKER, LazyMode, Project, StatedRoot, States, Written as File, kind,
    link, roots,
};

use crate::recorded::facts_of;
use crate::written::{Layout, Written, in_projects, small, written};

mod census;

use census::{CENSUS, census};

/// What linking gives over the inputs below, as a digest, with the number
/// of linking that gave it. A change to what it gives moves the digest, and
/// the test fails until [`LINKER`] is raised and this pin is written again
/// at the raised number, as the test's message gives it; a digest moved
/// with nothing that it gives changed, by the toolchain, the random
/// generator, the seal, the layout of a snapshot or the inputs, is written
/// again at the same number, with the reason in that change.
const PINNED: (u32, &str) = (1, "7f61546f7d450b07");

/// The seed of the drawn codebases.
const SEED: u64 = 218;
/// How many codebases of each kind the seed draws.
const DRAWN: usize = 120;

/// One input: its files' paths and facts, the roots given, each project's
/// folder with what its file states, and its lazy mode.
struct Input {
    /// Each file's path, in the order given.
    paths: Vec<String>,
    /// Each file's facts, in the order of `paths`.
    facts: Vec<Facts>,
    /// The roots given; none where the projects give them.
    given: Vec<String>,
    /// Each project's folder, with what its file states.
    projects: Vec<(String, States)>,
    /// The lazy mode of the run.
    lazy: LazyMode,
}

/// Returns what the file of a project that gives `roots` states, drawn
/// from `rng`: those roots, each judged by itself or by a path under it,
/// the first stated twice one time in two, three times in six; and else
/// nothing, a form not read or an invalid file.
fn states(rng: &mut Rng, roots: &[String]) -> States {
    match rng.usize(0..6) {
        0 => States::Nothing,
        1 => States::NotRead,
        2 => States::Invalid,
        _ => {
            let mut stated: Vec<StatedRoot> = roots
                .iter()
                .filter_map(|root| match rng.usize(0..3) {
                    0 => StatedRoot::judged_by(root, &format!("{root}/a")),
                    _ => Some(StatedRoot::itself(root)),
                })
                .collect();
            if rng.bool() {
                stated.extend(stated.first().cloned());
            }
            States::Roots(stated)
        }
    }
}

/// Returns the member of `items` at `turn`, counted round from the first.
fn turned<T: Copy>(items: &[T], turn: usize) -> Option<T> {
    items.get(turn.checked_rem(items.len())?).copied()
}

/// Returns `facts`, of the files at `paths`, varied by their place `at`:
/// each `if` that a statement stands in made one of the other guards, each
/// definition but of `__path__` made a class or a function, each list of
/// lazy modules made to change in another way and in part, one import in
/// three used while its module loads, the first `from a import b` of one
/// package's file in two made to bind `__getattr__`, and one file in seven
/// not read.
fn varied(mut facts: Vec<Facts>, paths: &[String], at: usize) -> Vec<Facts> {
    let guards = [
        Guard::Try(Clause::Try { finally: true }),
        Guard::Try(Clause::Except { finally: false }),
        Guard::Try(Clause::Except { finally: true }),
        Guard::Try(Clause::Else { finally: false }),
        Guard::Try(Clause::Else { finally: true }),
        Guard::Try(Clause::Finally),
        Guard::For,
        Guard::While,
        Guard::Match,
        Guard::If,
    ];
    let changes = [
        Change::Extends,
        Change::Removes,
        Change::Deletes,
        Change::Sets,
    ];
    for (file, facts) in facts.iter_mut().enumerate() {
        let turn = at + file;
        for (place, enclosure) in facts.enclosures.iter_mut().enumerate() {
            if enclosure.within == Within::Guard(Guard::If)
                && let Some(guard) = turned(&guards, turn + place)
            {
                enclosure.within = Within::Guard(guard);
            }
        }
        for (place, definition) in facts.definitions.iter_mut().enumerate() {
            let kinds = [Defined::Class, Defined::Function, Defined::Assignment];
            if let Some(defined) =
                turned(&kinds, turn + place).filter(|_| definition.name != "__path__")
            {
                definition.defined = defined;
            }
        }
        for list in &mut facts.lazy_modules {
            if let Some(change) = turned(&changes, turn) {
                list.change = change;
            }
            list.extent = if turn.is_multiple_of(2) {
                Extent::Partial
            } else {
                Extent::Whole
            };
        }
        for import in &mut facts.imports {
            if turn.is_multiple_of(3) {
                import.used_while_loading = Some(import.place);
            }
        }
        let package = paths
            .get(file)
            .is_some_and(|path| path.ends_with("__init__.py"));
        let named = facts
            .imports
            .iter_mut()
            .find_map(|import| match &mut import.imported {
                Imported::Name { alias, .. } => Some(alias),
                Imported::Module { .. } | Imported::Star { .. } => None,
            });
        if let Some(alias) = named.filter(|_| package && turn.is_multiple_of(2)) {
            *alias = Some("__getattr__".to_owned());
        }
        if turn.is_multiple_of(7) {
            facts.header.parse = ParseStatus::NotUtf8 { offset: 0 };
        }
    }
    facts
}

/// Returns the input of `drawn`, its projects' files drawn from `rng`, with
/// its facts as drawn, and varied by its place `at` beside a test file that
/// imports the standard library's `os`, named in turn by each of the ways
/// that `kind` reads a test file by.
fn of_drawn(drawn: &Written, rng: &mut Rng, at: usize) -> [Input; 2] {
    let (given, projects) = match &drawn.layout {
        Layout::Given(given) => (given.clone(), Vec::new()),
        Layout::Projects(projects) => (
            Vec::new(),
            projects
                .iter()
                .map(|(folder, roots)| (folder.clone(), states(rng, roots)))
                .collect(),
        ),
    };
    let input = |facts| Input {
        paths: drawn.paths.clone(),
        facts,
        given: given.clone(),
        projects: projects.clone(),
        lazy: drawn.lazy,
    };
    let mut varied = input(varied(drawn.facts(), &drawn.paths, at));
    let mut test = drawn.facts().swap_remove(0);
    test.imports.push(Import {
        imported: Imported::Module {
            module: "os".to_owned(),
            alias: None,
        },
        place: Place {
            line: NonZeroU32::MIN,
            column: NonZeroU32::MIN,
        },
        within: None,
        lazy: false,
        used_while_loading: None,
    });
    let tests = [
        "tests/drawn.py",
        "test_drawn.py",
        "drawn_test.py",
        "conftest.py",
    ];
    if let Some(path) = turned(&tests, at) {
        varied.paths.push(path.to_owned());
        varied.facts.push(test);
    }
    [input(drawn.facts()), varied]
}

/// Returns every input, in a fixed order: the drawn codebases, then the
/// recorded trees.
fn inputs() -> Vec<Input> {
    let mut random = Rng::with_seed(SEED);
    let mut inputs = Vec::new();
    for at in 0..DRAWN {
        for draw in [written, in_projects, small] {
            let drawn = draw(&mut random);
            inputs.extend(of_drawn(&drawn, &mut random, at));
        }
    }
    for (_, trees) in families() {
        for tree in trees {
            let paths: Vec<String> = tree.files.iter().map(|(path, _)| path.clone()).collect();
            let facts: Vec<Facts> = tree.files.iter().map(|(_, text)| facts_of(text)).collect();
            let stating = |(folder, roots): (String, Vec<String>)| {
                let stated = roots.iter().map(|root| StatedRoot::itself(root));
                (folder, States::Roots(stated.collect()))
            };
            let input = |given, projects| Input {
                paths: paths.clone(),
                facts: facts.clone(),
                given,
                projects,
                lazy: LazyMode::Normal,
            };
            inputs.push(input(
                tree.orders().into_iter().next().unwrap_or_default(),
                Vec::new(),
            ));
            inputs.push(input(
                Vec::new(),
                tree.by_project().into_iter().map(stating).collect(),
            ));
        }
    }
    inputs
}

/// Returns what `input` gives, each part as bytes, with the lines of the
/// census that it reaches: the roots found or why there are none, then why
/// it is not linked, or the statements counted, the names that several
/// files bear and the snapshot's bytes or why it does not freeze.
fn given(input: &Input) -> (Vec<Vec<u8>>, Vec<&'static str>) {
    let paths: Vec<&str> = input.paths.iter().map(String::as_str).collect();
    let given: Vec<&str> = input.given.iter().map(String::as_str).collect();
    let projects: Vec<Project<'_>> = input
        .projects
        .iter()
        .map(|(folder, states)| Project {
            folder,
            states: states.clone(),
        })
        .collect();
    let found = match roots(&paths, &given, &projects) {
        Ok(found) => found,
        Err(unfound) => return (vec![format!("{unfound:?}").into_bytes()], Vec::new()),
    };
    let codebase = Codebase {
        files: input
            .paths
            .iter()
            .zip(&input.facts)
            .map(|(path, facts)| File {
                path,
                kind: kind(path),
                facts,
            })
            .collect(),
        found: &found,
        lazy: input.lazy,
    };
    let mut parts = vec![format!("{found:?}").into_bytes()];
    let builder = match link(&codebase) {
        Ok(builder) => builder,
        Err(twice) => {
            parts.push(format!("{twice:?}").into_bytes());
            return (parts, Vec::new());
        }
    };
    parts.push(format!("{:?}", builder.statements()).into_bytes());
    parts.push(format!("{:?}", builder.borne()).into_bytes());
    let reached = match builder.clone().freeze() {
        Ok(snapshot) => {
            let reached = census(&codebase, &builder, &Graph::<'_, Head>::of(&snapshot));
            parts.push(snapshot.into_bytes());
            reached.into_iter().collect()
        }
        Err(refused) => {
            parts.push(format!("{refused:?}").into_bytes());
            Vec::new()
        }
    };
    (parts, reached)
}

/// Returns the digest of `parts`, in hexadecimal: their seal, each after
/// its length.
fn digest(parts: &[Vec<u8>]) -> String {
    let lengths: Vec<[u8; 8]> = parts
        .iter()
        .map(|part| (part.len() as u64).to_le_bytes())
        .collect();
    let mut sealed: Vec<&[u8]> = Vec::new();
    for (length, part) in lengths.iter().zip(parts) {
        sealed.push(length);
        sealed.push(part);
    }
    seal(&sealed).iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

/// What linking gives over the fixed inputs moves only with linking's number, as the pin beside `LINKER` holds them.
///
/// Scenario: the inputs are 120 codebases of each of the three kinds that `written.rs` draws, from the seed 218, each as drawn and varied so that its statements stand in every guard, beside a test file that imports `os`, named by each way that `kind` reads a test file by in turn, its packages define classes and functions and bind `__getattr__` by an import, its lists of lazy modules change in every way and one file in seven is not read, each project's file drawn to state its roots, a root judged by a path under it, a root stated twice, nothing, a form not read or an invalid file; and each tree of the reference model's recorded families, under its roots given in their first order and under its projects; each is read by `roots`, `kind` and `link` and frozen, and what it gives is sealed, each part after its length.
///
/// Expected behavior:
/// - where the digest differs from the pin's and `LINKER` is the pin's number, the test fails, naming both digests and the number, and gives the two ways on: a raise where what linking gives changed, or the line to write at the same number where nothing did, with the reason in the change;
/// - otherwise the pin is `LINKER`'s number and the digest, and the message gives the line to write where they differ;
/// - the inputs reach every line of the census, what linking reads and what it gives.
#[test]
fn what_linking_gives_moves_only_with_its_number() {
    let mut parts = Vec::new();
    let mut reached = BTreeSet::new();
    for input in inputs() {
        let (given, lines) = given(&input);
        parts.extend(given);
        reached.extend(lines);
    }
    let lacking: Vec<&str> = CENSUS
        .iter()
        .copied()
        .filter(|line| !reached.contains(line))
        .collect();
    let digest = digest(&parts);
    let number = LINKER;
    let (pinned_number, pinned) = PINNED;
    let line = format!("const PINNED: (u32, &str) = ({number}, \"{digest}\");");

    assert!(
        digest == pinned || number != pinned_number,
        "What linking gives over the pinned inputs has changed: its digest is {digest}, the pin's {pinned}, and `LINKER` is still {number}. Where what `link`, `roots`, `kind` or a freeze gives for some codebase changed, raise `LINKER` in `src/link/read.rs`, then write the line that this test gives in place of `PINNED` in `tests/it/link/pinned.rs`. Where it gives the same and the digest moved with the toolchain, the random generator, the seal, the layout of a snapshot or the inputs, write `{line}` in place of `PINNED`, and say why in the change, for its reviewer to read."
    );
    assert_eq!(
        (number, digest.as_str()),
        PINNED,
        "`LINKER` is {number} and the pin was written at {pinned_number}: write `{line}` in place of `PINNED` in `tests/it/link/pinned.rs`."
    );
    assert!(
        lacking.is_empty(),
        "No input reaches {lacking:?}: add one that does."
    );
}
