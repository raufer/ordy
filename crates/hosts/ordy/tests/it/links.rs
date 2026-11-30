// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program on a repository whose working tree holds links: what it answers through them, and the same answer where a checkout holds each link as a plain file.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;
use std::path::Path;

use formats::{LeftLink, NotThrough, Profile, RootSource, Why};

use crate::profile::{Made, fresh, placed, profiled, ran};
use crate::projects::asked;

/// The file of a project whose backend states the folder `shared` of the project as its root.
const SHARED: &str = "[build-system]\nbuild-backend = \"uv_build\"\n[tool.uv.build-backend]\nmodule-root = \"shared\"\n";

/// Each link of the tree, by its path, with its target.
const LINKS: [(&str, &str); 9] = [
    ("app/shared", "../lib/kit"),
    ("web/shared", "../lib/kit"),
    ("vendor", "lib"),
    ("tests/test_core.py", "../lib/kit/core.py"),
    ("mirror", "third"),
    ("venv", "/opt/env"),
    ("gone", "nowhere"),
    ("self", "."),
    ("old/pyproject.toml", "../nowhere.toml"),
];

/// Runs `git` with `words` in `folder`, as the user whose home is `home`, and returns whether it succeeded.
fn git(words: &[&str], folder: &Path, home: &Path) -> bool {
    ran("git", words, folder, &[("HOME", home)]).is_ok_and(|ran| ran.status.success())
}

/// Makes at `origin` the repository that holds the tree with its links, each recorded, and at `copy` a clone of it whose own configuration states that the system has no links, so that its checkout holds each link as a plain file; then, in each, the nested repository `third/lib`, with a file. Returns whether `git` did each step.
fn made(origin: &Path, copy: &Path, home: &Path) -> std::io::Result<Vec<bool>> {
    let files = [
        ("lib/pyproject.toml", "[project]\nname = \"lib\"\n"),
        ("lib/kit/__init__.py", ""),
        ("lib/kit/core.py", "import os\n"),
        ("app/pyproject.toml", SHARED),
        ("app/main.py", "import core\n"),
        ("web/pyproject.toml", SHARED),
    ];
    for (name, text) in files {
        placed(origin, name, text)?;
    }
    for (path, target) in LINKS {
        let at = origin.join(path);
        std::fs::create_dir_all(at.parent().unwrap_or(origin))?;
        symlink(target, at)?;
    }
    let recording = [
        "-c",
        "user.name=tests",
        "-c",
        "user.email=tests",
        "commit",
        "--quiet",
        "--message",
        "links",
    ];
    let cloning: Vec<&OsStr> = ["clone", "--quiet", "--config", "core.symlinks=false"]
        .into_iter()
        .map(OsStr::new)
        .chain([origin.as_os_str(), copy.as_os_str()])
        .collect();
    let mut did = vec![
        git(&["init", "--quiet"], origin, home),
        git(&["add", "--all"], origin, home),
        git(&recording, origin, home),
    ];
    let cloned = ran("git", &cloning, home, &[("HOME", home)]);
    did.push(cloned.is_ok_and(|cloned| cloned.status.success()));
    for top in [origin, copy] {
        placed(&top.join("third/lib"), "inner.py", "x = 1\n")?;
        did.push(git(&["init", "--quiet"], &top.join("third/lib"), home));
    }
    Ok(did)
}

/// Returns each root of `profile` by its folder, with how it was found.
fn used(profile: &Profile) -> Vec<(&str, &RootSource)> {
    let roots = profile.roots.used.items().iter();
    roots
        .map(|root| (root.folder.as_str(), &root.source))
        .collect()
}

/// Returns each file that `profile` passed over, with why.
fn passed(profile: &Profile) -> Vec<(&str, &Why)> {
    let passed = profile.roots.passed_over.items().iter();
    passed
        .map(|passed| (passed.file.as_str(), &passed.why))
        .collect()
}

/// Returns each entry of the list by project of `profile`: its file, how many roots of its own it counts, and why it was passed over.
fn listed(profile: &Profile) -> Vec<(Option<&str>, u64, Option<&Why>)> {
    let listed = profile.roots.by_project.items().iter();
    listed
        .map(|project| {
            (
                project.file.as_deref(),
                project.used.total(),
                project.why.as_ref(),
            )
        })
        .collect()
}

/// Returns each external package that `profile` names, with how many statements name it.
fn packages(profile: &Profile) -> Vec<(&str, u64)> {
    let packages = profile.imports.external.packages.items().iter();
    packages
        .map(|package| (package.name.as_str(), package.statements))
        .collect()
}

/// The program reads a repository's working tree through its links, and gives the same profile of a checkout that holds each link as a plain file.
///
/// Scenario: `git` records a tree with the project `lib`, which holds the package `kit` with `core.py`, which imports `os`; the projects `app`, with `main.py`, which imports `core`, and `web`, each of whose files states its folder `shared` as its root; and nine links: `app/shared` and `web/shared`, each to the folder `lib/kit`; `vendor`, to the folder `lib`; `tests/test_core.py`, to `lib/kit/core.py`; `mirror`, to the folder `third`; `venv`, to `/opt/env`; `gone`, to a name that the tree does not hold; `self`, to its own folder; and `old/pyproject.toml`, to a file that is not there. `git` clones it with `core.symlinks = false`, so that the clone holds each link as a plain file, and a nested repository `third/lib` is made in each. The program is asked the profile of each.
///
/// Expected behavior:
/// - `git` does each step, the clone's `vendor` is a plain file, and each profile exits `0`;
/// - the two profiles are the same;
/// - the graph holds 9 source files and 1 test file, `tests/test_core.py` by its own path, 7 of the 10 at paths through links;
/// - the links left out are `gone` and `old/pyproject.toml`, as leading to nothing, `self`, as a loop, and `venv`, as leading outside; the six that are read through are not listed, and the reading is not cut at the bound;
/// - the nested trees left out are `mirror/lib`, at a path through a link, and `third/lib`;
/// - the roots are the top, inferred, `app/shared`, stated by `app/pyproject.toml`, the path of a link that is read through, `lib`, inferred, and `web/shared`, stated by `web/pyproject.toml`, and none is dropped;
/// - `vendor/pyproject.toml` is passed over for `link`, listed at `lib/pyproject.toml`, and is the fourth of the five entries of the list by project, with no root, after the top, `app` and `lib` and before `web`;
/// - five statements name the external package `os`, one at each path of `core.py`, and none writes a missing import: `core`, which `app/main.py` names, is `app/shared/core.py`;
/// - one module name is borne by several files: `core`, by `app/shared/core.py` and `web/shared/core.py`, two paths of one file's bytes.
#[test]
fn the_program_reads_a_working_tree_through_its_links_and_alike_where_each_link_is_a_plain_file() {
    let (room, home) = fresh("links").unwrap();
    let _made = Made(vec![room.clone(), home.clone()]);
    let (origin, copy) = (room.join("origin"), room.join("copy"));

    let did = made(&origin, &copy, &home).unwrap();
    let printed = [&origin, &copy].map(|top| asked(top, &home).unwrap());

    assert_eq!(did, [true; 6]);
    assert!(std::fs::symlink_metadata(copy.join("vendor")).is_ok_and(|stands| stands.is_file()));
    let codes = printed.each_ref().map(|printed| printed.status.code());
    assert_eq!(codes, [Some(0); 2]);
    let [profile, plain]: [Profile; 2] = printed.map(|printed| profiled(&printed).unwrap());
    assert_eq!(plain, profile);
    let files = profile.files;
    assert_eq!((files.source, files.test, files.through_links), (9, 1, 7));
    let left = |path: &str, why| LeftLink {
        path: path.to_owned(),
        why,
    };
    assert_eq!(
        profile.unread.left_out.links.items(),
        [
            left("gone", NotThrough::Nothing),
            left("old/pyproject.toml", NotThrough::Nothing),
            left("self", NotThrough::Loop),
            left("venv", NotThrough::Outside),
        ]
    );
    assert!(!profile.unread.cut_at_bound);
    assert_eq!(
        profile.unread.left_out.nested.files(),
        ["mirror/lib", "third/lib"]
    );
    let used = used(&profile);
    let stated = |file: &str| RootSource::Stated {
        file: file.to_owned(),
    };
    assert_eq!(
        used,
        [
            (".", &RootSource::Inferred),
            ("app/shared", &stated("app/pyproject.toml")),
            ("lib", &RootSource::Inferred),
            ("web/shared", &stated("web/pyproject.toml")),
        ]
    );
    assert_eq!(profile.roots.dropped.total(), 0);
    let link = Why::Link {
        listed_at: "lib/pyproject.toml".to_owned(),
    };
    let passed = passed(&profile);
    assert_eq!(passed, [("vendor/pyproject.toml", &link)]);
    let listed = listed(&profile);
    assert_eq!(
        listed,
        [
            (None, 1, None),
            (Some("app/pyproject.toml"), 1, None),
            (Some("lib/pyproject.toml"), 1, None),
            (Some("vendor/pyproject.toml"), 0, Some(&link)),
            (Some("web/pyproject.toml"), 1, None),
        ]
    );
    let imports = &profile.imports;
    let packages = packages(&profile);
    assert_eq!(
        (imports.external.statements, packages),
        (5, vec![("os", 5)])
    );
    assert_eq!(imports.missing.statements, 0);
    assert_eq!(imports.several.names, 1);
}
