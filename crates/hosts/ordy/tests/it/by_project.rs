// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's list by project: each project of a repository with the roots that it gave, each with that project's own source, and the roots that it dropped.

use formats::{Bounded, DroppedRoot, Project, RootSource, UsedRoot};

use crate::profile::{fresh, profiled};
use crate::projects::{asked, repository};

/// Returns the project of the list by project whose file is `file`, none for the top that holds none, which gave `used` and dropped `dropped`, and was not passed over.
fn listed(
    file: Option<&str>,
    used: (&str, RootSource),
    dropped: &[(&str, Option<&str>)],
) -> Project {
    let by = file.unwrap_or_default();
    let dropped = dropped.iter().map(|(folder, judged)| DroppedRoot {
        folder: (*folder).to_owned(),
        file: by.to_owned(),
        judged: judged.map(str::to_owned),
    });
    Project {
        file: file.map(str::to_owned),
        used: Bounded::of(vec![UsedRoot {
            folder: used.0.to_owned(),
            source: used.1,
        }]),
        dropped: Bounded::of(dropped.collect()),
        why: None,
    }
}

/// The program lists each project with what it gave: the top that holds no file, with its inferred root, and a project each of whose stated roots is dropped, with its inferred root and the roots that it drops.
///
/// Scenario: a repository that `git init` made holds `app.py` at its top, which holds no `pyproject.toml`, and the project `svc`, of setuptools, whose `where` names `lib` and `gen`, neither of which is there, beside `svc/src/svc/__init__.py`. The program is asked `profile` of it by its path.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0`;
/// - the list by project holds the top's project first, with no file, which gave the top, inferred; and then `svc`'s, which gave `svc/src`, inferred, and dropped `svc/lib` and `svc/gen`.
#[test]
fn the_program_lists_a_project_whose_stated_roots_are_all_dropped() {
    let (room, home) = fresh("listed").unwrap();
    let folder = room.join("shop");
    let files = [
        ("app.py", "import svc\n"),
        (
            "svc/pyproject.toml",
            "[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools.packages.find]\nwhere = [\"lib\", \"gen\"]\n",
        ),
        ("svc/src/svc/__init__.py", "import os\n"),
    ];
    let made = repository(&folder, &home, &files).unwrap();

    let printed = asked(&folder, &home).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let profile = profiled(&printed).unwrap();
    assert_eq!(
        profile.roots.by_project.items(),
        [
            listed(None, (".", RootSource::Inferred), &[]),
            listed(
                Some("svc/pyproject.toml"),
                ("svc/src", RootSource::Inferred),
                &[("svc/lib", None), ("svc/gen", None)]
            ),
        ]
    );
}

/// The program lists a folder under each project that gives it, with that project's own source, and under the project that drops it as a root dropped.
///
/// Scenario: a repository that `git init` made holds `main.py` and `shared/kit/__init__.py`; at its top a project of hatchling whose `packages` names `shared/gone`, which is not there; and the projects `b` and `c`, of setuptools, each of whose `where` names `../shared`. The program is asked `profile` of it by its path.
///
/// Expected behavior:
/// - the repository is made, and the profile exits `0`;
/// - the roots are the top, inferred, and `shared`, stated by `b/pyproject.toml`;
/// - the list by project holds the top's project, which gave the top, inferred, and dropped `shared`, judged by `shared/gone`; `b`'s, which gave `shared`, stated by `b/pyproject.toml`; and `c`'s, which gave `shared`, stated by `c/pyproject.toml`.
#[test]
fn the_program_lists_a_folder_under_each_project_that_gives_it() {
    let (room, home) = fresh("shared").unwrap();
    let folder = room.join("shop");
    let setuptools = "[build-system]\nbuild-backend = \"setuptools.build_meta\"\n[tool.setuptools.packages.find]\nwhere = [\"../shared\"]\n";
    let files = [
        ("b/pyproject.toml", setuptools),
        ("c/pyproject.toml", setuptools),
        ("main.py", "import kit\n"),
        (
            "pyproject.toml",
            "[build-system]\nbuild-backend = \"hatchling.build\"\n[tool.hatch.build.targets.wheel]\npackages = [\"shared/gone\"]\n",
        ),
        ("shared/kit/__init__.py", "import os\n"),
    ];
    let made = repository(&folder, &home, &files).unwrap();

    let printed = asked(&folder, &home).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let profile = profiled(&printed).unwrap();
    let stated = |file: &str| RootSource::Stated {
        file: file.to_owned(),
    };
    let used: Vec<(&str, &RootSource)> = profile
        .roots
        .used
        .items()
        .iter()
        .map(|root| (root.folder.as_str(), &root.source))
        .collect();
    assert_eq!(
        used,
        [
            (".", &RootSource::Inferred),
            ("shared", &stated("b/pyproject.toml"))
        ]
    );
    assert_eq!(
        profile.roots.by_project.items(),
        [
            listed(
                Some("pyproject.toml"),
                (".", RootSource::Inferred),
                &[("shared", Some("shared/gone"))]
            ),
            listed(
                Some("b/pyproject.toml"),
                ("shared", stated("b/pyproject.toml")),
                &[]
            ),
            listed(
                Some("c/pyproject.toml"),
                ("shared", stated("c/pyproject.toml")),
                &[]
            ),
        ]
    );
}
