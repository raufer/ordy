// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of a codebase held equal to the reference model's, on codebases, given roots and projects drawn from seeds.

use fastrand::Rng;
use model::written;
use ordy_graph::{Project, Root, Source, States, Unfound, roots};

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
    /// The projects: each folder, and the roots that it states, where it
    /// states any; none where it states what cannot be read.
    projects: Vec<(&'static str, Option<Vec<&'static str>>)>,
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
/// states 1 or 2 roots, or, one time in twelve, states what cannot be
/// read.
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
    let mut projects: Vec<(&'static str, Option<Vec<&'static str>>)> = (0..rng.usize(0..=4))
        .map(|_| {
            let states = match rng.usize(0..12) {
                0 => None,
                1..=3 => Some((0..rng.usize(1..=2)).map(|_| root(rng, &holding)).collect()),
                _ => Some(Vec::new()),
            };
            (folder(rng), states)
        })
        .collect();
    let mut seen = Vec::new();
    projects.retain(|(folder, _)| {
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

/// Returns the model's roots as this crate holds them: the roots where the model passes no project over; and where it passes one over, the refusal that this crate still gives for the first such project, a stated root that holds no file or a file that cannot be read, until the change that makes the program read the pages' passing over (1.19 of `docs/spec/graph.md`) brings this crate to the model.
fn as_here(found: Result<written::Found, written::Unfound>) -> Result<Vec<Root>, Unfound> {
    let root = |root: written::Root| Root {
        folder: root.folder,
        source: match root.source {
            written::Source::Given => Source::Given,
            written::Source::Stated(file) => Source::Stated(file),
            written::Source::Inferred => Source::Inferred,
        },
    };
    let found = match found {
        Ok(found) => found,
        Err(written::Unfound::Given(root)) => return Err(Unfound::Given { root }),
    };
    match found.passed.into_iter().next() {
        None => Ok(found.roots.into_iter().map(root).collect()),
        Some(written::Passed {
            project,
            why: written::Why::Empty(root),
        }) => Err(Unfound::Stated { project, root }),
        Some(written::Passed {
            project,
            why: written::Why::Invalid | written::Why::NotRead,
        }) => Err(Unfound::Unread { project }),
    }
}

/// The roots of a codebase, or why it has none, are the reference model's, and where the model passes a project over, this crate refuses for that project until it reads the pages' passing over.
///
/// Scenario: 3,000 readings are drawn from the seeds 0 to 2,999 by `drawn`: up to 10 files in eleven folders to three deep, `src` among them at each depth; one time in three, 1 to 3 given roots, four in five of them folders that hold a file; and up to 4 projects, the top among them and each of a folder of its own, each of which states nothing, states 1 or 2 roots, or states what cannot be read. Each is given to the model and to `roots`.
///
/// Expected behavior:
/// - the roots are the model's, in the same order, each with the same source, where the model passes no project over; a refusal of a given root is the model's, with the same root; and where the model passes a project over, this crate refuses for the first such project, a stated root that holds no file with the same root, and an invalid file;
/// - the draws hold at least 500 readings of given roots, 300 with a stated root, 1,000 inferred roots that are a folder `src`, and 100 refusals of each of the three kinds.
#[test]
fn the_roots_of_a_codebase_or_why_it_has_none_are_the_model_s() {
    let mut census = [0_usize; 6];
    for seed in 0..3_000 {
        let drawn = drawn(&mut Rng::with_seed(seed));
        let files: Vec<&str> = drawn.files.iter().map(String::as_str).collect();
        let projects: Vec<Project<'_>> = drawn
            .projects
            .iter()
            .map(|(folder, states)| Project {
                folder,
                states: match states {
                    None => States::Unread,
                    Some(roots) if roots.is_empty() => States::Nothing,
                    Some(roots) => States::Roots(roots.clone()),
                },
            })
            .collect();
        let modelled: Vec<written::Project> = drawn
            .projects
            .iter()
            .map(|(folder, states)| written::Project {
                folder: (*folder).to_owned(),
                states: match states {
                    None => written::States::Unread,
                    Some(roots) if roots.is_empty() => written::States::Nothing,
                    Some(roots) => written::States::Roots(
                        roots.iter().map(|root| (*root).to_owned()).collect(),
                    ),
                },
            })
            .collect();
        let given: Vec<String> = drawn.given.iter().map(|root| (*root).to_owned()).collect();

        let found = roots(&files, &drawn.given, &projects);

        let expected = as_here(written::roots(&drawn.files, &given, &modelled));
        assert_eq!(found, expected, "seed {seed}");
        let sources = |source: fn(&Source) -> bool| {
            let found = found.iter().flatten();
            found.filter(|root| source(&root.source)).count()
        };
        census[0] += usize::from(sources(|source| *source == Source::Given) > 0);
        census[1] += usize::from(sources(|source| matches!(source, Source::Stated(_))) > 0);
        census[2] += found
            .iter()
            .flatten()
            .filter(|root| root.source == Source::Inferred && root.folder.ends_with("src"))
            .count();
        census[3] += usize::from(matches!(found, Err(Unfound::Given { .. })));
        census[4] += usize::from(matches!(found, Err(Unfound::Stated { .. })));
        census[5] += usize::from(matches!(found, Err(Unfound::Unread { .. })));
    }
    for (count, floor) in census.iter().zip([500, 300, 1_000, 100, 100, 100]) {
        assert!(*count >= floor, "{census:?}");
    }
}
