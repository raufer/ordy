// SPDX-License-Identifier: MIT OR Apache-2.0
//! The chains of a pair: for each file of the importing module and each of the imported module that a route joins with no step in either, the shortest such route, so that each names one place where the boundary is crossed (4.2, 4.3 and 5.1 of `docs/spec/compat.md`).

use graph::{Graph, Head};
use ordy_compat::{Given, Report, check_modules, options};

use super::cases::{Listed, built};

/// Returns the report of the contracts `contracts`, written in the INI form below a session whose root package is `shop` and which reads external packages, on the graph of `modules`, whose names stand for the external packages `externals`, and of `imports`.
#[expect(
    clippy::unwrap_used,
    reason = "contracts that do not read, or a check that refuses them, fail the test, as an assertion does: only the tests write them"
)]
fn checked(
    (modules, externals): (&[&str], &[&str]),
    imports: &[(&str, &str)],
    contracts: &str,
) -> Report {
    let listed = Listed {
        modules: modules.iter().map(|name| (*name).to_owned()).collect(),
        externals: externals.iter().map(|name| (*name).to_owned()).collect(),
        imports: imports
            .iter()
            .map(|(from, to)| ((*from).to_owned(), (*to).to_owned()))
            .collect(),
    };
    let snapshot = built(&listed);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let text = format!(
        "[importlinter]\nroot_package = shop\ninclude_external_packages = True\n{contracts}"
    );
    let read = options(&Given::Ini(text)).unwrap().unwrap();
    check_modules(&graph, &read).unwrap()
}

/// Returns each pair of each contract of `report`, in order, by its contract's id, its importer and its imported, with its chains, each written as its modules joined by ` -> `.
fn listed(report: &Report) -> Vec<(String, String, String, Vec<String>)> {
    report
        .contracts
        .iter()
        .flat_map(|contract| {
            contract.pairs.iter().map(|pair| {
                (
                    contract.id.clone(),
                    pair.importer.clone(),
                    pair.imported.clone(),
                    pair.chains.iter().map(|chain| chain.join(" -> ")).collect(),
                )
            })
        })
        .collect()
}

/// Returns the pair of `id`, from `from` to `to`, with `chains`, as [`listed`] gives it.
fn pair(
    id: &str,
    (from, to): (&str, &str),
    chains: &[&str],
) -> (String, String, String, Vec<String>) {
    (
        id.to_owned(),
        from.to_owned(),
        to.to_owned(),
        chains.iter().map(|chain| (*chain).to_owned()).collect(),
    )
}

/// A route that the importing module's own files lead into, and that goes on through the imported module's files, is listed once, from the file that crosses to the file that it crosses into.
///
/// Scenario: in `shop`, `shop.low` holds four modules, `m1` to `m3` each importing `m0`, and `m0` imports `shop.high.k0`; `shop.high` holds three, each importing the next, `k2` importing `k0`; a `forbidden` contract from `shop.low` to `shop.high`, and a `layers` contract with `shop.high` above `shop.low`.
///
/// Expected behavior:
/// - each contract is broken by the one pair from `shop.low` to `shop.high`;
/// - each pair has one chain, `shop.low.m0 -> shop.high.k0`: every route from `m1`, `m2` or `m3` takes a step in `m0`, and every route to `k1` or `k2` a step in `k0`, as import-linter 2.15 lists them too.
#[test]
fn a_route_that_the_importing_module_s_own_files_lead_into_is_listed_once() {
    let modules = [
        "shop",
        "shop.low",
        "shop.low.m0",
        "shop.low.m1",
        "shop.low.m2",
        "shop.low.m3",
        "shop.high",
        "shop.high.k0",
        "shop.high.k1",
        "shop.high.k2",
    ];
    let imports = [
        ("shop.low.m1", "shop.low.m0"),
        ("shop.low.m2", "shop.low.m0"),
        ("shop.low.m3", "shop.low.m0"),
        ("shop.low.m0", "shop.high.k0"),
        ("shop.high.k0", "shop.high.k1"),
        ("shop.high.k1", "shop.high.k2"),
        ("shop.high.k2", "shop.high.k0"),
    ];
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.low\nforbidden_modules = shop.high\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let chain = ["shop.low.m0 -> shop.high.k0"];
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.low", "shop.high"), &chain),
            pair("layers", ("shop.low", "shop.high"), &chain),
        ]
    );
}

/// Routes that share a file outside both modules give one chain for each pair of files that they join.
///
/// Scenario: in `shop`, `shop.a.x` and `shop.a.y` each import `shop.m`, which imports `shop.b.x`, `shop.b.y` and the external package `requests`; a `forbidden` contract from `shop.a` to `shop.b`, one from `shop.a` to `requests`, and an `independence` contract of `shop.a` and `shop.b`.
///
/// Expected behavior:
/// - the first contract and the third are broken by the pair from `shop.a` to `shop.b`, each with four chains, one for each file of `shop.a` and file of `shop.b`, in their order: `shop.a.x -> shop.m -> shop.b.x`, then to `shop.b.y`, then the same from `shop.a.y`;
/// - the second is broken by the pair from `shop.a` to `requests`, with a chain from each of its two files, ending at the package;
/// - import-linter 2.15 lists two of the four chains for `forbidden`, and one route for `independence` with the files at its ends grouped, as 5.1 says.
#[test]
fn routes_that_share_a_file_outside_both_modules_give_a_chain_for_each_pair_of_files() {
    let modules = [
        "shop", "shop.a", "shop.a.x", "shop.a.y", "shop.m", "shop.b", "shop.b.x", "shop.b.y",
    ];
    let imports = [
        ("shop.a.x", "shop.m"),
        ("shop.a.y", "shop.m"),
        ("shop.m", "shop.b.x"),
        ("shop.m", "shop.b.y"),
        ("shop.m", "requests"),
    ];
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\n\n[importlinter:contract:outside]\nname = outside\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = requests\n\n[importlinter:contract:independence]\nname = independence\ntype = independence\nmodules =\n    shop.a\n    shop.b\n";

    let report = checked((&modules, &["requests"]), &imports, contracts);

    let four = [
        "shop.a.x -> shop.m -> shop.b.x",
        "shop.a.x -> shop.m -> shop.b.y",
        "shop.a.y -> shop.m -> shop.b.x",
        "shop.a.y -> shop.m -> shop.b.y",
    ];
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.a", "shop.b"), &four),
            pair(
                "outside",
                ("shop.a", "requests"),
                &[
                    "shop.a.x -> shop.m -> requests",
                    "shop.a.y -> shop.m -> requests",
                ],
            ),
            pair("independence", ("shop.a", "shop.b"), &four),
        ]
    );
}

/// A pair of files joined directly is listed by its import alone, and a file whose shortest route passes its own module by the shortest route that does not.
///
/// Scenario: in `shop`, `shop.a.x` imports `shop.b.x`, `shop.a.y` and `shop.m`; `shop.m` imports `shop.b.x` and `shop.n`, which imports `shop.b.y`; `shop.a.y` imports `shop.b.y`; a `forbidden` contract from `shop.a` to `shop.b`, and the same with `allow_indirect_imports = True`.
///
/// Expected behavior:
/// - the first is broken by the pair from `shop.a` to `shop.b` with three chains: `shop.a.x -> shop.b.x`, and not the longer route by `shop.m`; `shop.a.x -> shop.m -> shop.n -> shop.b.y`, since its shorter route steps in `shop.a.y`; and `shop.a.y -> shop.b.y`. import-linter 2.15 lists the first and the third, and in place of the second a chain from `shop.a.x` to `shop.b.x` by `shop.m`, which it finds once it has taken the direct import out, and after which it has taken out the import that the route to `shop.b.y` needs;
/// - the second is broken by the same pair with the two imports alone, `shop.a.x -> shop.b.x` and `shop.a.y -> shop.b.y`.
#[test]
fn a_pair_of_files_joined_directly_is_listed_by_its_import_alone() {
    let modules = [
        "shop", "shop.a", "shop.a.x", "shop.a.y", "shop.m", "shop.n", "shop.b", "shop.b.x",
        "shop.b.y",
    ];
    let imports = [
        ("shop.a.x", "shop.b.x"),
        ("shop.a.x", "shop.a.y"),
        ("shop.a.x", "shop.m"),
        ("shop.m", "shop.b.x"),
        ("shop.m", "shop.n"),
        ("shop.n", "shop.b.y"),
        ("shop.a.y", "shop.b.y"),
    ];
    let contracts = "\n[importlinter:contract:reaching]\nname = reaching\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\n\n[importlinter:contract:naming]\nname = naming\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\nallow_indirect_imports = True\n";

    let report = checked((&modules, &[]), &imports, contracts);

    assert_eq!(
        listed(&report),
        [
            pair(
                "reaching",
                ("shop.a", "shop.b"),
                &[
                    "shop.a.x -> shop.b.x",
                    "shop.a.x -> shop.m -> shop.n -> shop.b.y",
                    "shop.a.y -> shop.b.y",
                ],
            ),
            pair(
                "naming",
                ("shop.a", "shop.b"),
                &["shop.a.x -> shop.b.x", "shop.a.y -> shop.b.y"],
            ),
        ]
    );
}

/// Where every file of one module imports every file of another, each pair of files is listed, as import-linter 2.15 lists them.
///
/// Scenario: in `shop`, each of the 100 modules of `shop.low` imports each of the 20 of `shop.high`; a `forbidden` contract from `shop.low` to `shop.high`, and a `layers` contract with `shop.high` above `shop.low`.
///
/// Expected behavior:
/// - each contract is broken by the one pair from `shop.low` to `shop.high`;
/// - each pair has 2,000 chains, the imports themselves, one for each module of `shop.low` and module of `shop.high`, and no other.
#[test]
fn every_pair_of_files_of_two_modules_joined_is_listed() {
    let low: Vec<String> = (0..100).map(|at| format!("shop.low.m{at:03}")).collect();
    let high: Vec<String> = (0..20).map(|at| format!("shop.high.k{at:02}")).collect();
    let mut modules = vec!["shop", "shop.low", "shop.high"];
    modules.extend(low.iter().chain(&high).map(String::as_str));
    let imports: Vec<(&str, &str)> = low
        .iter()
        .flat_map(|from| high.iter().map(move |to| (from.as_str(), to.as_str())))
        .collect();
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.low\nforbidden_modules = shop.high\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let every: Vec<String> = imports
        .iter()
        .map(|(from, to)| format!("{from} -> {to}"))
        .collect();
    let every: Vec<&str> = every.iter().map(String::as_str).collect();
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.low", "shop.high"), &every),
            pair("layers", ("shop.low", "shop.high"), &every),
        ]
    );
}
