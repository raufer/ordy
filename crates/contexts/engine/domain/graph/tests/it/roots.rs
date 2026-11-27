// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of a codebase held equal to the reference model's, on codebases, given roots and projects drawn from seeds.

use fastrand::Rng;
use model::written;
use ordy_graph::{
    Dropped, Found, Passed, Project, Root, Rooted, Source, States, Unfound, Why, roots,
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

/// What a drawn project's file says of its roots.
#[derive(Clone, Debug)]
enum Says {
    /// Nothing that is read.
    Nothing,
    /// An invalid file.
    Invalid,
    /// A form that is not read.
    NotRead,
    /// These roots.
    Roots(Vec<&'static str>),
}

/// What is drawn for one reading of roots: the codebase's files, the
/// roots given, and each project with what it states.
struct Drawn {
    /// The files' paths.
    files: Vec<String>,
    /// The roots given.
    given: Vec<&'static str>,
    /// The projects: each folder, with what its file says.
    projects: Vec<(&'static str, Says)>,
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

/// Returns a root that a project states: one time in two a folder of `holding`, where there is one, and else any of the twelve, so that a project often states a root that holds no file beside one that holds a file.
fn stated_root(rng: &mut Rng, holding: &[&'static str]) -> &'static str {
    match rng.choice(holding) {
        Some(folder) if rng.bool() => folder,
        _ => folder(rng),
    }
}

/// Returns what one reading is drawn with: up to 10 files in the first
/// eleven folders; one time in three, 1 to 3 given roots; and up to 4
/// projects, each of a folder of its own, each of which states nothing;
/// four times in twelve states 1 to 3 roots, 3 one time in two, drawn by
/// [`stated_root`]; and one time in twelve each, is invalid or of a form
/// not read.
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
    let mut projects: Vec<(&'static str, Says)> = (0..rng.usize(0..=4))
        .map(|_| {
            let says = match rng.usize(0..12) {
                0 => Says::Invalid,
                1 => Says::NotRead,
                2..=5 => Says::Roots(
                    (0..rng.usize(1..=4).min(3))
                        .map(|_| stated_root(rng, &holding))
                        .collect(),
                ),
                _ => Says::Nothing,
            };
            (folder(rng), says)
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

/// Returns the projects of `drawn`, as the model holds a project.
fn modelled(drawn: &Drawn) -> Vec<written::Project> {
    let project = |(folder, says): &(&str, Says)| written::Project {
        folder: (*folder).to_owned(),
        states: match says {
            Says::Nothing => written::States::Nothing,
            Says::Invalid => written::States::Invalid,
            Says::NotRead => written::States::NotRead,
            Says::Roots(roots) => {
                written::States::Roots(roots.iter().map(|root| (*root).to_owned()).collect())
            }
        },
    };
    drawn.projects.iter().map(project).collect()
}

/// Returns the model's root `root`, as this crate holds a root.
fn root_here(root: written::Root) -> Root {
    Root {
        folder: root.folder,
        source: match root.source {
            written::Source::Given => Source::Given,
            written::Source::Stated(file) => Source::Stated(file),
            written::Source::Inferred => Source::Inferred,
        },
    }
}

/// Returns the model's reason `why`, as this crate holds why a project is passed over.
const fn why_here(why: &written::Why) -> Why {
    match why {
        written::Why::NotRead => Why::NotRead,
        written::Why::Invalid => Why::Invalid,
    }
}

/// Returns what the model finds, the roots as given or each project with how it is rooted, as this crate holds it.
fn as_here(found: Result<written::Found, written::Unfound>) -> Result<Found, Unfound> {
    let here = |(project, rooted): (String, written::Rooted)| {
        let rooted = match rooted {
            written::Rooted::Stated {
                root,
                more,
                dropped,
            } => Rooted::Stated {
                root,
                more,
                dropped,
            },
            written::Rooted::Inferred { root, dropped } => Rooted::Inferred { root, dropped },
            written::Rooted::PassedOver { root, why } => Rooted::PassedOver {
                root,
                why: why_here(&why),
            },
        };
        (project, rooted)
    };
    match found {
        Ok(written::Found::Given(folders)) => Ok(Found::Given(folders)),
        Ok(written::Found::Projects(projects)) => {
            Ok(Found::Projects(projects.into_iter().map(here).collect()))
        }
        Err(written::Unfound::Given(root)) => Err(Unfound::Given { root }),
    }
}

/// Returns how many roots the projects of `found` are rooted at, a folder counted for each project that gives it; none where roots were given.
fn given_by_projects(found: &Found) -> usize {
    let Found::Projects(projects) = found else {
        return 0;
    };
    let count = |(_, rooted): &(String, Rooted)| match rooted {
        Rooted::Stated { more, .. } => 1 + more.len(),
        Rooted::Inferred { .. } | Rooted::PassedOver { .. } => 1,
    };
    projects.iter().map(count).sum()
}

/// Returns the three lists that the model reads from what it finds, as this crate holds them: the codebase's roots in their order, the stated roots dropped, and the projects passed over.
fn lists_here(found: &written::Found) -> (Vec<Root>, Vec<Dropped>, Vec<Passed>) {
    let dropped = found.dropped().into_iter().map(|dropped| Dropped {
        project: dropped.project,
        root: dropped.root,
    });
    let passed = found.passed().into_iter().map(|passed| Passed {
        project: passed.project,
        why: why_here(&passed.why),
    });
    (
        found.roots().into_iter().map(root_here).collect(),
        dropped.collect(),
        passed.collect(),
    )
}

/// The roots of a codebase, the stated roots dropped, the projects passed over, or why it has none, are the reference model's.
///
/// Scenario: 3,000 readings are drawn from the seeds 0 to 2,999 by `drawn`: up to 10 files in eleven folders to three deep, `src` among them at each depth; one time in three, 1 to 3 given roots, four in five of them folders that hold a file; and up to 4 projects, the top among them and each of a folder of its own, each of which states nothing, states 1 to 3 roots, one time in two any of the twelve folders and so often one that holds no file, is invalid, or is of a form not read. Each is given to the model and to `roots`.
///
/// Expected behavior:
/// - what is found is the model's: the roots given, in the same order; or the same projects in the same order, each rooted in the same of the three ways, at the same roots in its order, with the same stated roots dropped or the same why; and a refusal is the model's, with the same root;
/// - the three lists read from what is found are those that the model reads from its own: the codebase's roots, in the same order, each with the same source; the stated roots dropped, each with its project; and the projects passed over, each with the same why;
/// - the draws hold at least 500 readings of given roots, 300 with a stated root, 1,000 inferred roots that are a folder `src`, 100 refusals of a given root, 80 readings with a project none of whose stated roots holds a file, 150 with a project passed over for an invalid file, 240 with a stated root dropped, 80 with a project that drops two, 130 with a project passed over for a form not read, 60 with a root dropped beside a project passed over, 40 with two projects passed over or more, and 150 with a project that gives a root that an earlier project gives.
#[test]
fn the_roots_of_a_codebase_or_why_it_has_none_are_the_model_s() {
    let mut census = [0_usize; 12];
    for seed in 0..3_000 {
        let drawn = drawn(&mut Rng::with_seed(seed));
        let files: Vec<&str> = drawn.files.iter().map(String::as_str).collect();
        let projects: Vec<Project<'_>> = drawn
            .projects
            .iter()
            .map(|(folder, says)| Project {
                folder,
                states: match says {
                    Says::Nothing => States::Nothing,
                    Says::Invalid => States::Invalid,
                    Says::NotRead => States::NotRead,
                    Says::Roots(roots) => States::Roots(roots.clone()),
                },
            })
            .collect();
        let given: Vec<String> = drawn.given.iter().map(|root| (*root).to_owned()).collect();

        let found = roots(&files, &drawn.given, &projects);

        let modelled = written::roots(&drawn.files, &given, &modelled(&drawn));
        let read = found
            .as_ref()
            .map(|found| (found.roots(), found.dropped(), found.passed()));
        assert_eq!(
            read.ok(),
            modelled.as_ref().ok().map(lists_here),
            "seed {seed}"
        );
        assert_eq!(found, as_here(modelled), "seed {seed}");
        let listed: Vec<Root> = found.iter().flat_map(Found::roots).collect();
        let passing: Vec<Passed> = found.iter().flat_map(Found::passed).collect();
        let sources =
            |source: fn(&Source) -> bool| listed.iter().filter(|root| source(&root.source)).count();
        census[0] += usize::from(sources(|source| *source == Source::Given) > 0);
        census[1] += usize::from(sources(|source| matches!(source, Source::Stated(_))) > 0);
        census[2] += listed
            .iter()
            .filter(|root| root.source == Source::Inferred && root.folder.ends_with("src"))
            .count();
        census[3] += usize::from(matches!(found, Err(Unfound::Given { .. })));
        let dropped: Vec<Dropped> = found.iter().flat_map(Found::dropped).collect();
        census[4] += usize::from(drawn.projects.iter().any(|(folder, says)| {
            matches!(says, Says::Roots(roots) if dropped.iter().filter(|one| one.project == *folder).count() == roots.len())
        }));
        census[5] += usize::from(passing.iter().any(|passed| passed.why == Why::Invalid));
        census[6] += usize::from(!dropped.is_empty());
        census[7] += usize::from(dropped.iter().any(|one| {
            dropped
                .iter()
                .filter(|other| other.project == one.project)
                .count()
                >= 2
        }));
        census[8] += usize::from(passing.iter().any(|passed| passed.why == Why::NotRead));
        census[9] += usize::from(!dropped.is_empty() && !passing.is_empty());
        census[10] += usize::from(passing.len() >= 2);
        let by_projects = found.as_ref().map_or(0, given_by_projects);
        census[11] += usize::from(by_projects > listed.len());
    }
    for (count, floor) in census
        .iter()
        .zip([500, 300, 1_000, 100, 80, 150, 240, 80, 130, 60, 40, 150])
    {
        assert!(*count >= floor, "{census:?}");
    }
}
