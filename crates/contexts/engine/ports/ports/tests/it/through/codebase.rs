// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reference model's reading of a codebase, held to a second reading
//! of it on trees drawn from seeds: what 1.13, 1.14 and 1.67 to 1.76 of
//! `docs/spec/graph.md` say that a codebase holds, read here from the
//! answer of `read_through` and from nothing of the model but its types.

use std::collections::BTreeSet;

use fastrand::Rng;
use model::written as modelled;
use ordy_ports::{NotThrough, ReadThrough, read_through};

use super::{as_modelled, small, under_floors};

/// What a codebase holds, in the model's shapes: its files; what is left
/// out; each file with the path of the file whose bytes it holds; whether
/// the reading is cut at the bound; the folders that are projects; each
/// `pyproject.toml` at a path through a link; the path of every file
/// that stands, where it is text; and, for each project's folder, what
/// stands beside its file, each a name and whether it is a link, in the
/// order of those pairs.
type Codebase = (
    Vec<String>,
    Vec<(Vec<u8>, modelled::Left)>,
    Vec<(String, Vec<u8>)>,
    bool,
    Vec<String>,
    Vec<modelled::Unfounded>,
    Vec<String>,
    Vec<(String, Vec<(String, bool)>)>,
);

/// Returns whether the last name of `path` is `name`.
fn named(path: &[u8], name: &[u8]) -> bool {
    path.rsplit(|byte| *byte == b'/').next() == Some(name)
}

/// Returns whether the last name of `path` ends in `.py` and holds a byte
/// before it (1.13).
fn python(path: &[u8]) -> bool {
    let name = path.rsplit(|byte| *byte == b'/').next().unwrap_or(path);
    name.len() > 3 && name.ends_with(b".py")
}

/// Returns the codebase that `read` gives, statement by statement.
fn second(read: &ReadThrough<'_>) -> Codebase {
    let standing = || {
        let files = read.files.iter();
        files.map(|file| (file.path.as_bytes(), file.bytes_of.as_bytes()))
    };
    // 1.13, 1.67: each file that stands, by the path at which it stands.
    let taken = || standing().filter(|(path, _)| python(path));
    let text = |path: &[u8]| std::str::from_utf8(path).ok().map(str::to_owned);
    let files: BTreeSet<String> = taken().filter_map(|(path, _)| text(path)).collect();
    // 1.69: with the path of the file whose bytes it holds.
    let bytes_of: BTreeSet<(String, Vec<u8>)> = taken()
        .filter_map(|(path, of)| Some((text(path)?, of.to_vec())))
        .collect();
    // 1.14, 1.70, 1.72: what is left out, at each path at which it stands.
    let why = |why: NotThrough| match why {
        NotThrough::Outside => modelled::NotThrough::Outside,
        NotThrough::Nothing => modelled::NotThrough::Nothing,
        NotThrough::Loop => modelled::NotThrough::Loop,
        NotThrough::Bound => modelled::NotThrough::Bound,
    };
    let no_text = taken().filter(|(path, _)| text(path).is_none());
    let mut left_out: BTreeSet<(Vec<u8>, modelled::Left)> = no_text
        .map(|(path, _)| (path.to_vec(), modelled::Left::NotText))
        .collect();
    let nested = read.nested.iter();
    left_out.extend(nested.map(|path| (path.as_bytes().to_vec(), modelled::Left::Nested)));
    let links = read.left_out.iter();
    left_out.extend(links.map(|left| {
        (
            left.path.as_bytes().to_vec(),
            modelled::Left::Link(why(left.why)),
        )
    }));
    // 1.75, 1.76: a `pyproject.toml` founds a project where the tree lists
    // it as a file, and is passed over at a path through a link.
    let project_files = || standing().filter(|(path, _)| named(path, b"pyproject.toml"));
    let folder = |path: &[u8]| -> Option<String> {
        let slash = path.iter().rposition(|byte| *byte == b'/')?;
        text(path.get(..slash)?)
    };
    let listed = project_files().filter(|(path, of)| path == of);
    let projects: BTreeSet<String> = listed.filter_map(|(path, _)| folder(path)).collect();
    let through = project_files().filter(|(path, of)| path != of);
    let passed_over: BTreeSet<modelled::Unfounded> = through
        .map(|(path, of)| modelled::Unfounded {
            path: path.to_vec(),
            stands_at: of.to_vec(),
        })
        .collect();
    let projects: Vec<String> = std::iter::once(modelled::TOP.to_owned())
        .chain(projects)
        .collect();
    // 1.78: every file that stands, of any ending, where its path is text.
    let stands: BTreeSet<String> = standing().filter_map(|(path, _)| text(path)).collect();
    // 1.31, 1.78: beside a project's file stand, in its folder itself, each
    // file that stands there but the project's own, and each link that is
    // left out there.
    let within = |path: &[u8], project: &str| -> Option<String> {
        let path = text(path)?;
        let (at, name) = path.rsplit_once('/').unwrap_or((modelled::TOP, &path));
        (at == project && name != "pyproject.toml").then(|| name.to_owned())
    };
    let beside = |project: &String| {
        let files = standing().filter_map(|(path, _)| Some((within(path, project)?, false)));
        let links = read.left_out.iter();
        let links = links.filter_map(|left| Some((within(left.path.as_bytes(), project)?, true)));
        let beside: BTreeSet<(String, bool)> = files.chain(links).collect();
        (project.clone(), beside.into_iter().collect())
    };
    (
        files.into_iter().collect(),
        left_out.into_iter().collect(),
        bytes_of.into_iter().collect(),
        read.cut,
        projects.iter().map(String::clone).collect(),
        passed_over.into_iter().collect(),
        stands.into_iter().collect(),
        projects.iter().map(beside).collect(),
    )
}

/// The model's reading of a codebase is, on each small tree drawn from the seeds 20,000 to 21,999, what the statements say of the function's reading of the tree, and the model refuses a codebase exactly where the function refuses the entries.
///
/// Scenario: 2,000 trees are drawn from the seeds 20,000 to 21,999 by `small::tree`, whose files are named `m.py`, `M.py` and `pyproject.toml` and whose links are named `n.py` among others. Each is read by the function, and its codebase is read from that answer statement by statement; the model reads the same entries, given in another order, as a codebase.
///
/// Expected behavior:
/// - for no seed does the model's codebase differ from the second reading: its files, what is left out with why, each file with the path of the file whose bytes it holds, whether the reading is cut at the bound, the folders that are projects, each `pyproject.toml` kept as passed over, the paths that stand as text, and what stands beside each project's file; and where the function refuses the entries, the model gives no codebase;
/// - the trees drawn hold at least 500 that give a file of the codebase at a path through a link, 300 that give a `pyproject.toml` at a path through a link, 1,200 with a project besides the top, 80 that leave a nested tree out at a path through a link, and 50 that are refused.
#[test]
fn the_model_s_codebase_is_what_the_statements_say_of_the_function_s_reading_on_drawn_trees() {
    let mut differs = None;
    let mut counts = [0_usize; 5];
    for seed in 20_000..22_000 {
        let mut rng = Rng::with_seed(seed);
        let drawn = small::tree(&mut rng);
        let modelled = modelled::held(&as_modelled(&drawn.entries, &mut rng));
        let read = read_through(&drawn.entries);
        let expected = read.as_ref().ok().map(second);
        let held = modelled.ok().map(|held| {
            let named = |beside: modelled::Beside| match beside {
                modelled::Beside::File(name) => (name, false),
                modelled::Beside::Link(name) => (name, true),
            };
            let beside = |project: &String| {
                let beside: BTreeSet<(String, bool)> =
                    held.beside(project).into_iter().map(named).collect();
                (project.clone(), beside.into_iter().collect::<Vec<_>>())
            };
            let beside: Vec<_> = held.projects.iter().map(beside).collect();
            (
                held.files,
                held.left_out,
                held.bytes_of,
                held.cut,
                held.projects,
                held.passed_over,
                held.standing,
                beside,
            )
        });
        if held != expected && differs.is_none() {
            differs = Some(seed);
        }
        let Some((_, left_out, bytes_of, _, projects, passed_over, _, _)) = expected else {
            counts[4] += 1;
            continue;
        };
        let own = |listed: &&ordy_ports::TreePath| -> bool {
            drawn.entries.iter().any(|entry| entry.path == **listed)
        };
        let through = read.as_ref().map_or(0, |read| {
            read.nested.iter().filter(|path| !own(path)).count()
        });
        counts[0] += usize::from(bytes_of.iter().any(|(path, of)| path.as_bytes() != of));
        counts[1] += usize::from(!passed_over.is_empty());
        counts[2] += usize::from(projects.len() > 1);
        counts[3] += usize::from(through > 0 && !left_out.is_empty());
    }

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(
        under_floors(&counts, &[500, 300, 1_200, 80, 50]),
        Vec::new(),
        "{counts:?}"
    );
}
