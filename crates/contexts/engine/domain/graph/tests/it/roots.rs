// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of a codebase held equal to the reference model's, on codebases, given roots and projects drawn from seeds.

use fastrand::Rng;
use model::written;
use ordy_graph::{
    Dropped, Empty, Found, Passed, Project, Root, Source, States, Unfound, Why, roots,
};

/// The folders that a drawn file stands in, a drawn project is, and a
/// drawn root names: the top, and folders to three deep, `src` among
/// them at each depth.
const FOLDERS: [&str; 12] = [
    ".",
    "src",
    "src/kit",
    "lib",
    "lib/src",
    "lib/src/kit",
    "lib/tests",
    "svc",
    "svc/svc",
    "svc/in",
    "svc/in/src",
    "gone",
];

/// Returns a folder drawn from the twelve.
fn folder(rng: &mut Rng) -> &'static str {
    rng.choice(FOLDERS).unwrap_or(".")
}

/// What is drawn for one reading of roots: the codebase's files, the
/// roots given, and each project with what it states.
struct Drawn {
    /// The files' paths.
    files: Vec<String>,
    /// The roots given.
    given: Vec<&'static str>,
    /// The projects: each folder, the roots that it states, where it
    /// states any, none where it is invalid, and whether its build skips
    /// a stated root under which no file stands.
    projects: Vec<(&'static str, Option<Vec<&'static str>>, bool)>,
}

/// Returns a root: four times in five a folder of `holding`, those under
/// which a drawn file stands, where there is one, and else any of the
/// twelve.
fn root(rng: &mut Rng, holding: &[&'static str]) -> &'static str {
    match rng.choice(holding) {
        Some(folder) if rng.usize(0..5) > 0 => folder,
        _ => folder(rng),
    }
}

/// Returns what one reading is drawn with: up to 10 files in the first
/// eleven folders; one time in three, 1 to 3 given roots; and up to 4
/// projects, each of a folder of its own, each of which states nothing,
/// states 1 or 2 roots, or, one time in twelve, is invalid, and whose
/// build, one time in two, drops a stated root that holds no file.
fn drawn(rng: &mut Rng) -> Drawn {
    let stands: Vec<&'static str> = (0..rng.usize(0..=10))
        .map(|_| FOLDERS.get(rng.usize(0..11)).copied().unwrap_or("."))
        .collect();
    let files = stands
        .iter()
        .enumerate()
        .map(|(at, folder)| {
            if *folder == "." {
                format!("f{at}.py")
            } else {
                format!("{folder}/f{at}.py")
            }
        })
        .collect();
    let holding: Vec<&'static str> = FOLDERS
        .into_iter()
        .filter(|folder| {
            let inside = format!("{folder}/");
            stands
                .iter()
                .any(|stand| stand == folder || stand.starts_with(&inside))
        })
        .collect();
    let given = if rng.usize(0..3) == 0 {
        (0..rng.usize(1..=3)).map(|_| root(rng, &holding)).collect()
    } else {
        Vec::new()
    };
    let mut projects: Vec<(&'static str, Option<Vec<&'static str>>, bool)> = (0..rng.usize(0..=4))
        .map(|_| {
            let states = match rng.usize(0..12) {
                0 => None,
                1..=3 => Some((0..rng.usize(1..=2)).map(|_| root(rng, &holding)).collect()),
                _ => Some(Vec::new()),
            };
            (folder(rng), states, rng.bool())
        })
        .collect();
    let mut seen = Vec::new();
    projects.retain(|(folder, _, _)| {
        let first = !seen.contains(folder);
        seen.push(*folder);
        first
    });
    Drawn {
        files,
        given,
        projects,
    }
}

/// Returns the model's roots, the stated roots that it drops and the projects that it passes over, as this crate holds them.
fn as_here(found: Result<written::Found, written::Unfound>) -> Result<Found, Unfound> {
    let root = |root: written::Root| Root {
        folder: root.folder,
        source: match root.source {
            written::Source::Given => Source::Given,
            written::Source::Stated(file) => Source::Stated(file),
            written::Source::Inferred => Source::Inferred,
        },
    };
    let passed = |passed: written::Passed| Passed {
        project: passed.project,
        why: match passed.why {
            written::Why::NotRead => Why::NotRead,
            written::Why::Invalid => Why::Invalid,
            written::Why::Empty(root) => Why::Empty(root),
        },
    };
    match found {
        Ok(found) => Ok(Found {
            roots: found.roots.into_iter().map(root).collect(),
            dropped: found
                .dropped
                .into_iter()
                .map(|dropped| Dropped {
                    project: dropped.project,
                    root: dropped.root,
                })
                .collect(),
            passed: found.passed.into_iter().map(passed).collect(),
        }),
        Err(written::Unfound::Given(root)) => Err(Unfound::Given { root }),
    }
}

/// The roots of a codebase, the stated roots dropped, the projects passed over, or why it has none, are the reference model's.
///
/// Scenario: 3,000 readings are drawn from the seeds 0 to 2,999 by `drawn`: up to 10 files in eleven folders to three deep, `src` among them at each depth; one time in three, 1 to 3 given roots, four in five of them folders that hold a file; and up to 4 projects, the top among them and each of a folder of its own, each of which states nothing, states 1 or 2 roots, or is invalid, and whose build, one time in two, drops a stated root that holds no file. Each is given to the model and to `roots`.
///
/// Expected behavior:
/// - the roots are the model's, in the same order, each with the same source, the stated roots dropped are the model's, each with its project, the projects passed over are the model's, each with the same why, and a refusal is the model's, with the same root;
/// - the draws hold at least 500 readings of given roots, 300 with a stated root, 1,000 inferred roots that are a folder `src`, 100 refusals of a given root, 100 projects passed over for a stated root that holds no file, 100 for an invalid file, and 30 readings with a stated root dropped.
#[test]
fn the_roots_of_a_codebase_or_why_it_has_none_are_the_model_s() {
    let mut census = [0_usize; 7];
    for seed in 0..3_000 {
        let drawn = drawn(&mut Rng::with_seed(seed));
        let files: Vec<&str> = drawn.files.iter().map(String::as_str).collect();
        let projects: Vec<Project<'_>> = drawn
            .projects
            .iter()
            .map(|(folder, states, drops)| Project {
                folder,
                states: match states {
                    None => States::Invalid,
                    Some(roots) if roots.is_empty() => States::Nothing,
                    Some(roots) if *drops => States::Roots(roots.clone(), Empty::Dropped),
                    Some(roots) => States::Roots(roots.clone(), Empty::PassesOver),
                },
            })
            .collect();
        let modelled: Vec<written::Project> = drawn
            .projects
            .iter()
            .map(|(folder, states, drops)| written::Project {
                folder: (*folder).to_owned(),
                states: match states {
                    None => written::States::Invalid,
                    Some(roots) if roots.is_empty() => written::States::Nothing,
                    Some(roots) => written::States::Roots(
                        roots.iter().map(|root| (*root).to_owned()).collect(),
                        if *drops {
                            written::Empty::Dropped
                        } else {
                            written::Empty::PassesOver
                        },
                    ),
                },
            })
            .collect();
        let given: Vec<String> = drawn.given.iter().map(|root| (*root).to_owned()).collect();

        let found = roots(&files, &drawn.given, &projects);

        let expected = as_here(written::roots(&drawn.files, &given, &modelled));
        assert_eq!(found, expected, "seed {seed}");
        let rooted: Vec<&Root> = found.iter().flat_map(|found| &found.roots).collect();
        let passing: Vec<&Passed> = found.iter().flat_map(|found| &found.passed).collect();
        let sources =
            |source: fn(&Source) -> bool| rooted.iter().filter(|root| source(&root.source)).count();
        census[0] += usize::from(sources(|source| *source == Source::Given) > 0);
        census[1] += usize::from(sources(|source| matches!(source, Source::Stated(_))) > 0);
        census[2] += rooted
            .iter()
            .filter(|root| root.source == Source::Inferred && root.folder.ends_with("src"))
            .count();
        census[3] += usize::from(matches!(found, Err(Unfound::Given { .. })));
        census[4] += usize::from(
            passing
                .iter()
                .any(|passed| matches!(passed.why, Why::Empty(_))),
        );
        census[5] += usize::from(passing.iter().any(|passed| passed.why == Why::Invalid));
        census[6] += usize::from(found.as_ref().is_ok_and(|found| !found.dropped.is_empty()));
    }
    for (count, floor) in census.iter().zip([500, 300, 1_000, 100, 100, 100, 30]) {
        assert!(*count >= floor, "{census:?}");
    }
}
