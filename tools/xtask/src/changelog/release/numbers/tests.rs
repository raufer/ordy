// SPDX-License-Identifier: MIT OR Apache-2.0
//! The numbers of a stand-in tree: where each is stated, each file with
//! the numbers raised, and each way of stating one that is refused.

use super::located;
use crate::changelog::release::version::Version;

/// The root's manifest of a stand-in: the product at `0.1.0`, and two
/// requirements on its own crates at `0.0.1`.
const ROOT: &str = "[workspace]\nmembers = [\"crates/hosts/ordy\", \"crates/hosts/pymodule\", \"crates/faces/cli\", \"crates/formats\", \"tools/xtask\"]\n\n[workspace.package]\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace.dependencies]\ncli = { package = \"ordy-cli\", path = \"crates/faces/cli\", version = \"0.0.1\" }\nformats = { package = \"ordy-formats\", path = \"crates/formats\", version = \"0.0.1\" }\nserde_json = { version = \"1.0.154\" }\n";

/// The manifest of a host, which takes the workspace's version.
const HOST: &str = "[package]\nname = \"ordy\"\nversion.workspace = true\n";

/// The manifest of a crate that is no host, at `0.0.1`.
const CRATE: &str =
    "[package]\nname = \"ordy-cli\"\nversion = \"0.0.1\"\ndescription = \"At 0.0.1 and 0.1.0.\"\n";

/// The Python member's project file: its own version, and the program's
/// that it requires, beside a requirement on another distribution.
const PROJECT: &str = "[project]\nname = \"ordy-api\"\nversion = \"0.1.0\"\ndependencies = [\"left==0.1.0\", \"ordy==0.1.0\"]\n\n[tool.uv]\nrequired-version = \"==0.1.0\"\n";

/// The module of the Python package that states its version.
const MODULE: &str = "\"\"\"The package's version.\"\"\"\n\nfrom typing import Final\n\nVERSION: Final = \"0.1.0\"\n\"\"\"The version, such as \"0.1.0\".\"\"\"\n";

/// The tool's manifest of the stand-in, which states `0.0.0`.
const TOOL: &str = "tools/xtask/Cargo.toml";

/// The members of the stand-in that are neither the program nor the tool.
const MEMBERS: [&str; 3] = [
    "crates/hosts/pymodule/Cargo.toml",
    "crates/faces/cli/Cargo.toml",
    "crates/formats/Cargo.toml",
];

/// Returns the text of a file of the stand-in, with each pair of `altered` in place of the file of that path; none for a path that it does not hold, and for one altered to nothing.
fn tree(altered: &[(&str, String)], path: &str) -> Option<String> {
    if let Some((_, text)) = altered.iter().find(|(file, _)| *file == path) {
        return (!text.is_empty()).then(|| text.clone());
    }
    let text = match path {
        "Cargo.toml" => ROOT,
        "crates/hosts/ordy/Cargo.toml" | "crates/hosts/pymodule/Cargo.toml" => HOST,
        "crates/faces/cli/Cargo.toml" | "crates/formats/Cargo.toml" => CRATE,
        "tools/xtask/Cargo.toml" => "[package]\nname = \"xtask\"\nversion = \"0.0.0\"\n",
        "python/pyproject.toml" => PROJECT,
        "python/src/ordy/version.py" => MODULE,
        _ => return None,
    };
    Some(text.to_owned())
}

/// Returns the findings of the stand-in's numbers with `altered` in place, each as its line.
fn refused(altered: &[(&str, String)]) -> Vec<String> {
    located(&MEMBERS, TOOL, &|path| tree(altered, path))
        .err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Returns the version `0.minor.patch`.
const fn at(minor: u64, patch: u64) -> Version {
    Version {
        major: 0,
        minor,
        patch,
        alpha: None,
    }
}

/// A tree states the product's version in one manifest and three places of the Python package, and N in each crate that is no host and each requirement on one; a release raises each, and nothing else.
///
/// Scenario: the numbers of a stand-in are read: the root states the product at `0.1.0` and two requirements at `0.0.1`, two hosts take the workspace's version, two crates state `0.0.1`, and the Python package states `0.1.0` three times; other texts of those files hold `0.1.0` and `0.0.1` too. The files are then raised to `0.2.0`, and to `0.1.0`.
///
/// Expected behavior:
/// - the product is `0.1.0`, stated in `Cargo.toml`, and N is 1;
/// - the files that state a number are the root's manifest, the two crates' and the Python package's two, and neither host's;
/// - raised to `0.2.0`, each of those five files is the text written out here: the product's version is `0.2.0` and N is 2 in each place that states one, and the description, the other requirement, the setting of `uv` and the docstring keep what they held;
/// - raised to `0.1.0`, the version that the tree states, no file is rewritten.
#[test]
fn a_release_raises_each_number_where_it_is_stated_and_nothing_else() {
    let numbers =
        located(&MEMBERS, TOOL, &|path| tree(&[], path)).expect("the stand-in states its numbers");

    assert_eq!(
        (numbers.product, numbers.home.as_str(), numbers.internal),
        (at(1, 0), "Cargo.toml", Some(1))
    );
    assert_eq!(
        numbers.paths(),
        [
            "Cargo.toml",
            "crates/faces/cli/Cargo.toml",
            "crates/formats/Cargo.toml",
            "python/pyproject.toml",
            "python/src/ordy/version.py"
        ]
    );
    let raised = numbers.raised(at(2, 0));
    let crate_raised = "[package]\nname = \"ordy-cli\"\nversion = \"0.0.2\"\ndescription = \"At 0.0.1 and 0.1.0.\"\n";
    assert_eq!(
        raised,
        [
            (
                "Cargo.toml".to_owned(),
                "[workspace]\nmembers = [\"crates/hosts/ordy\", \"crates/hosts/pymodule\", \"crates/faces/cli\", \"crates/formats\", \"tools/xtask\"]\n\n[workspace.package]\nversion = \"0.2.0\"\nedition = \"2024\"\n\n[workspace.dependencies]\ncli = { package = \"ordy-cli\", path = \"crates/faces/cli\", version = \"0.0.2\" }\nformats = { package = \"ordy-formats\", path = \"crates/formats\", version = \"0.0.2\" }\nserde_json = { version = \"1.0.154\" }\n".to_owned()
            ),
            ("crates/faces/cli/Cargo.toml".to_owned(), crate_raised.to_owned()),
            ("crates/formats/Cargo.toml".to_owned(), crate_raised.to_owned()),
            (
                "python/pyproject.toml".to_owned(),
                "[project]\nname = \"ordy-api\"\nversion = \"0.2.0\"\ndependencies = [\"left==0.1.0\", \"ordy==0.2.0\"]\n\n[tool.uv]\nrequired-version = \"==0.1.0\"\n".to_owned()
            ),
            (
                "python/src/ordy/version.py".to_owned(),
                "\"\"\"The package's version.\"\"\"\n\nfrom typing import Final\n\nVERSION: Final = \"0.2.0\"\n\"\"\"The version, such as \"0.1.0\".\"\"\"\n".to_owned()
            ),
        ]
    );
    assert_eq!(numbers.raised(at(1, 0)), Vec::new());
}

/// An alpha is stated as Cargo spells it in the manifest and as Python's index spells it in the Python package, and a release raises each in its own spelling, to an alpha and from one.
///
/// Scenario: the stand-in's numbers are raised to `0.2.0-alpha.1`. Then a stand-in at `0.2.0-alpha.1` is read, stating `0.2.0a1` in the Python package, and raised to `0.2.0`. Last, the same stand-in is read with the module stating `0.2.0-alpha.1`, Cargo's spelling.
///
/// Expected behavior:
/// - raised to the alpha, the root's manifest states `0.2.0-alpha.1`, and the project file and the module state `0.2.0a1`, the requirement `ordy==0.2.0a1`;
/// - the stand-in at the alpha reads, with the product at `0.2.0-alpha.1`, and raised to `0.2.0` its root's manifest, project file and module state `0.2.0`, the requirement `ordy==0.2.0`;
/// - the module in Cargo's spelling is one `[release]` finding at its line 5, which says that it does not state `0.2.0a1`.
#[test]
fn an_alpha_is_stated_in_cargo_s_spelling_and_in_python_s_and_raised_in_each() {
    let alpha = Version {
        alpha: Some(1),
        ..at(2, 0)
    };
    let raised = located(&MEMBERS, TOOL, &|path| tree(&[], path))
        .map_or_default(|numbers| numbers.raised(alpha));
    let text = |raised: &[(String, String)], path: &str| {
        raised
            .iter()
            .find(|(file, _)| file == path)
            .map(|(_, text)| text.clone())
    };
    assert_eq!(
        text(&raised, "Cargo.toml"),
        Some(
            ROOT.replace("version = \"0.1.0\"", "version = \"0.2.0-alpha.1\"")
                .replace("0.0.1", "0.0.2")
        )
    );
    assert_eq!(
        text(&raised, "python/pyproject.toml"),
        Some("[project]\nname = \"ordy-api\"\nversion = \"0.2.0a1\"\ndependencies = [\"left==0.1.0\", \"ordy==0.2.0a1\"]\n\n[tool.uv]\nrequired-version = \"==0.1.0\"\n".to_owned())
    );
    assert_eq!(
        text(&raised, "python/src/ordy/version.py"),
        Some(MODULE.replacen("0.1.0", "0.2.0a1", 1))
    );

    let at_alpha = [
        (
            "Cargo.toml",
            ROOT.replace("version = \"0.1.0\"", "version = \"0.2.0-alpha.1\""),
        ),
        (
            "python/pyproject.toml",
            PROJECT
                .replace("version = \"0.1.0\"", "version = \"0.2.0a1\"")
                .replace("ordy==0.1.0", "ordy==0.2.0a1"),
        ),
        (
            "python/src/ordy/version.py",
            MODULE.replacen("0.1.0", "0.2.0a1", 1),
        ),
    ];
    let numbers = located(&MEMBERS, TOOL, &|path| tree(&at_alpha, path))
        .expect("the stand-in at an alpha states its numbers");
    assert_eq!(numbers.product, alpha);
    let released = numbers.raised(at(2, 0));
    assert_eq!(
        text(&released, "Cargo.toml"),
        Some(
            ROOT.replace("version = \"0.1.0\"", "version = \"0.2.0\"")
                .replace("0.0.1", "0.0.2")
        )
    );
    assert_eq!(
        text(&released, "python/pyproject.toml"),
        Some(
            PROJECT
                .replace("version = \"0.1.0\"", "version = \"0.2.0\"")
                .replace("ordy==0.1.0", "ordy==0.2.0")
        )
    );
    assert_eq!(
        text(&released, "python/src/ordy/version.py"),
        Some(MODULE.replacen("0.1.0", "0.2.0", 1))
    );

    let mut cargo_spelt = at_alpha.to_vec();
    cargo_spelt[2].1 = MODULE.replacen("0.1.0", "0.2.0-alpha.1", 1);
    assert_eq!(
        located(&MEMBERS, TOOL, &|path| tree(&cargo_spelt, path))
            .err()
            .unwrap_or_default()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        [
            "[release] python/src/ordy/version.py:5: `python/src/ordy/version.py` does not state `0.2.0a1`, and the program is at `0.2.0-alpha.1`. — fix: State the program's version in the three places of the Python package: `VERSION` of `python/src/ordy/version.py`, and `version` and the requirement `ordy==` of `[project]` in `python/pyproject.toml`."
        ]
    );
}

/// A member's own requirement on a crate of the workspace, by its path and a version, states N, and a release raises it with the rest.
///
/// Scenario: the stand-in's crate `cli` requires the crate `formats` by its path at `0.0.1` among its development requirements, and again under a target, beside a requirement on a crate of the index at `0.0.1` with no path; the numbers are read and raised to `0.2.0`. Then the first requirement by path states `0.0.3`.
///
/// Expected behavior:
/// - raised, the crate's manifest states `0.0.2` as its own version and in both requirements by path, and leaves the requirement with no path at `0.0.1`;
/// - at `0.0.3`, the read is refused with one `[release]` finding at the crate's manifest, which names both N.
#[test]
fn a_member_s_own_requirement_by_path_states_n_and_is_raised() {
    let requiring = format!(
        "{CRATE}\n[dev-dependencies]\nformats = {{ package = \"ordy-formats\", path = \"../../formats\", version = \"0.0.1\" }}\nleft = \"0.0.1\"\n\n[target.'cfg(unix)'.dependencies]\nformats = {{ package = \"ordy-formats\", path = \"../../formats\", version = \"0.0.1\" }}\n"
    );
    let altered = [("crates/faces/cli/Cargo.toml", requiring.clone())];
    let raised: Vec<(String, String)> = located(&MEMBERS, TOOL, &|path| tree(&altered, path))
        .map_or_default(|numbers| numbers.raised(at(2, 0)))
        .into_iter()
        .filter(|(path, _)| path == "crates/faces/cli/Cargo.toml")
        .collect();
    let apart = requiring.replacen("version = \"0.0.1\" }", "version = \"0.0.3\" }", 1);

    assert_eq!(
        raised,
        [(
            "crates/faces/cli/Cargo.toml".to_owned(),
            requiring.replace("version = \"0.0.1\"", "version = \"0.0.2\"")
        )]
    );
    assert_eq!(
        refused(&[("crates/faces/cli/Cargo.toml", apart)]),
        [
            "[release] crates/faces/cli/Cargo.toml:1: `crates/faces/cli/Cargo.toml` states `0.0.3`, and `Cargo.toml` states `0.0.1`: the crates that are no host state one N. — fix: Give every crate that is no host, and every requirement on one by its path, under `[workspace.dependencies]` or in a member's own tables, the same `0.0.N`."
        ]
    );
}

/// A tree with no Python member states its numbers in its manifests alone.
///
/// Scenario: the numbers of the stand-in are read with no file under `python/`.
///
/// Expected behavior:
/// - the numbers read, with the product at `0.1.0` and N at 1;
/// - the files that state a number are the root's manifest and the two crates'.
#[test]
fn a_tree_with_no_python_member_states_its_numbers_in_its_manifests_alone() {
    let numbers = located(&MEMBERS, TOOL, &|path| {
        tree(
            &[
                ("python/pyproject.toml", String::new()),
                ("python/src/ordy/version.py", String::new()),
            ],
            path,
        )
    })
    .expect("the stand-in states its numbers");

    assert_eq!((numbers.product, numbers.internal), (at(1, 0), Some(1)));
    assert_eq!(
        numbers.paths(),
        [
            "Cargo.toml",
            "crates/faces/cli/Cargo.toml",
            "crates/formats/Cargo.toml"
        ]
    );
}

/// A crate that is no host and states no `0.0.N`, a requirement that states none, two crates that state two, a crate that states no version, and a crate outside the hosts' folder that takes the workspace's are each a finding.
///
/// Scenario: the stand-in's numbers are read six times with one file altered: the crate `cli` states `0.3.0`; the root's requirement on `formats` states `0.1.0`; the crate `formats` states `0.0.2`; the crate `cli` states no version and does not take the workspace's; the crate `cli`, under `crates/faces/`, takes the workspace's version; the tool takes the workspace's version.
///
/// Expected behavior:
/// - the first is one `[release]` finding at line 3 of the crate's manifest, which names what it states;
/// - the second is one at line 10 of the root's manifest;
/// - the third is one at the crate's manifest, which names both numbers and where the other is stated;
/// - the fourth is one at line 1 of the crate's manifest, which says that it states no version;
/// - the fifth is one at line 1 of the crate's manifest, which says that it takes the workspace's version outside the hosts' folder, and whose fix gives the crate its `0.0.N`;
/// - the sixth says the same at line 1 of the tool's manifest, and its fix gives the tool `0.0.0`.
#[test]
fn a_crate_or_a_requirement_that_states_no_one_n_is_a_finding() {
    let fix = "Give the crate the `0.0.N` that the other crates state; a crate under `crates/hosts/` alone takes the workspace's version, with `version.workspace = true`.";

    assert_eq!(
        refused(&[(
            "crates/faces/cli/Cargo.toml",
            "[package]\nname = \"ordy-cli\"\nversion = \"0.3.0\"\n".to_owned()
        )]),
        [format!(
            "[release] crates/faces/cli/Cargo.toml:3: `crates/faces/cli/Cargo.toml` states `0.3.0` where a crate that is no host states `0.0.N`. — fix: {fix}"
        )]
    );
    assert_eq!(
        refused(&[(
            "Cargo.toml",
            ROOT.replace(
                "path = \"crates/formats\", version = \"0.0.1\"",
                "path = \"crates/formats\", version = \"0.1.0\""
            )
        )]),
        [format!(
            "[release] Cargo.toml:10: `Cargo.toml` states `0.1.0` where a crate that is no host states `0.0.N`. — fix: {fix}"
        )]
    );
    assert_eq!(
        refused(&[(
            "crates/formats/Cargo.toml",
            "[package]\nname = \"ordy-formats\"\nversion = \"0.0.2\"\n".to_owned()
        )]),
        [
            "[release] crates/formats/Cargo.toml:1: `crates/formats/Cargo.toml` states `0.0.2`, and `Cargo.toml` states `0.0.1`: the crates that are no host state one N. — fix: Give every crate that is no host, and every requirement on one by its path, under `[workspace.dependencies]` or in a member's own tables, the same `0.0.N`."
        ]
    );
    assert_eq!(
        refused(&[(
            "crates/faces/cli/Cargo.toml",
            "[package]\nname = \"ordy-cli\"\n".to_owned()
        )]),
        [format!(
            "[release] crates/faces/cli/Cargo.toml:1: `crates/faces/cli/Cargo.toml` states no `version`, and does not take the workspace's. — fix: {fix}"
        )]
    );
    let tool = "State `version = \"0.0.0\"` in the tool's manifest: no release raises the tool's version, and a crate under `crates/hosts/` alone takes the workspace's.";
    for (path, mend) in [
        ("crates/faces/cli/Cargo.toml", fix),
        ("tools/xtask/Cargo.toml", tool),
    ] {
        assert_eq!(
            refused(&[(
                path,
                "[package]\nname = \"a-crate\"\nversion.workspace = true\n".to_owned()
            )]),
            [format!(
                "[release] {path}:1: `{path}` takes the workspace's version, which is the product's, and lies outside `crates/hosts/`. — fix: {mend}"
            )]
        );
    }
}

/// A place of the Python package that does not state the program's version is a finding.
///
/// Scenario: the stand-in's numbers are read five times with one file of the Python member altered: the project's version is `0.2.0`; it requires `ordy==0.2.0`; it requires the program at no version; the module states `0.2.0`; the module states its version twice.
///
/// Expected behavior:
/// - each is one `[release]` finding, which names the file and what it should state, and whose fix names the three places;
/// - the first is at line 3 of the project file, the second at line 4, the third at line 1, the fourth at line 5 of the module, and the fifth at line 1.
#[test]
fn a_place_of_the_python_package_that_does_not_state_the_version_is_a_finding() {
    let fix = "State the program's version in the three places of the Python package: `VERSION` of `python/src/ordy/version.py`, and `version` and the requirement `ordy==` of `[project]` in `python/pyproject.toml`.";
    let project = |line: u32, expected: &str| {
        vec![format!(
            "[release] python/pyproject.toml:{line}: `python/pyproject.toml` does not state `{expected}`, and the program is at `0.1.0`. — fix: {fix}"
        )]
    };
    let module = |line: u32| {
        vec![format!(
            "[release] python/src/ordy/version.py:{line}: `python/src/ordy/version.py` does not state `0.1.0`, and the program is at `0.1.0`. — fix: {fix}"
        )]
    };

    assert_eq!(
        refused(&[(
            "python/pyproject.toml",
            PROJECT.replace("version = \"0.1.0\"", "version = \"0.2.0\"")
        )]),
        project(3, "0.1.0")
    );
    assert_eq!(
        refused(&[(
            "python/pyproject.toml",
            PROJECT.replace("ordy==0.1.0", "ordy==0.2.0")
        )]),
        project(4, "ordy==0.1.0")
    );
    assert_eq!(
        refused(&[(
            "python/pyproject.toml",
            PROJECT.replace("\"ordy==0.1.0\"", "\"ordy\"")
        )]),
        project(1, "ordy==0.1.0")
    );
    assert_eq!(
        refused(&[(
            "python/src/ordy/version.py",
            MODULE.replace("Final = \"0.1.0\"", "Final = \"0.2.0\"")
        )]),
        module(5)
    );
    assert_eq!(
        refused(&[(
            "python/src/ordy/version.py",
            format!("{MODULE}VERSION: Final = \"0.1.0\"\n")
        )]),
        module(1)
    );
}

/// The program is required on the index by its own name, and a requirement on a longer name that opens with it is not its.
///
/// Scenario: the stand-in's numbers are read twice with the project file altered: it requires `ordy-cli==0.1.0` in place of `ordy==0.1.0`; and it requires both.
///
/// Expected behavior:
/// - the first is one `[release]` finding at line 1 of the project file, which says that it does not state `ordy==0.1.0`;
/// - the second reads, and a release at `0.2.0` raises `ordy==0.1.0` and leaves `ordy-cli==0.1.0` as it is.
#[test]
fn the_program_is_required_by_its_own_name_and_not_by_a_longer_one() {
    let fix = "State the program's version in the three places of the Python package: `VERSION` of `python/src/ordy/version.py`, and `version` and the requirement `ordy==` of `[project]` in `python/pyproject.toml`.";
    let both = PROJECT.replace("\"ordy==0.1.0\"]", "\"ordy-cli==0.1.0\", \"ordy==0.1.0\"]");
    let read = |path: &str| tree(&[("python/pyproject.toml", both.clone())], path);

    assert_eq!(
        refused(&[(
            "python/pyproject.toml",
            PROJECT.replace("ordy==0.1.0", "ordy-cli==0.1.0")
        )]),
        [format!(
            "[release] python/pyproject.toml:1: `python/pyproject.toml` does not state `ordy==0.1.0`, and the program is at `0.1.0`. — fix: {fix}"
        )]
    );
    let raised: Vec<(String, String)> = located(&MEMBERS, TOOL, &read)
        .map_or_default(|numbers| numbers.raised(at(2, 0)))
        .into_iter()
        .filter(|(path, _)| path == "python/pyproject.toml")
        .collect();
    assert_eq!(
        raised,
        [(
            "python/pyproject.toml".to_owned(),
            "[project]\nname = \"ordy-api\"\nversion = \"0.2.0\"\ndependencies = [\"left==0.1.0\", \"ordy-cli==0.1.0\", \"ordy==0.2.0\"]\n\n[tool.uv]\nrequired-version = \"==0.1.0\"\n".to_owned()
        )]
    );
}
