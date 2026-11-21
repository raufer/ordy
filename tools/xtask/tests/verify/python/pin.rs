// SPDX-License-Identifier: MIT OR Apache-2.0
//! maturin's pin: `doctor` holds the tool to it, and it lies inside the
//! range that each project gives its build system, so that the wheel the
//! tool builds is one that any builder of the project may build.

use xtask::finding::Exit;

use crate::fake::{Fake, MANIFEST, exits, heads, manifest, metadata, run};

/// maturin's pin lies inside the range that each project gives its build system.
///
/// Scenario: maturin's pin is read from the tool's manifest, and the
/// requirement of `[build-system]` from the `pyproject.toml` at the top and
/// from the member's, each as the tree holds it.
///
/// Expected behavior:
/// - the manifest holds a pin, and each project a requirement of maturin
///   with a floor and a ceiling;
/// - the pin is at or above each floor, and below each ceiling.
#[test]
fn maturin_s_pin_lies_inside_the_range_that_each_project_gives_its_build_system() {
    let manifest = include_str!("../../../Cargo.toml");
    let projects = [
        include_str!("../../../../../pyproject.toml"),
        include_str!("../../../../../python/pyproject.toml"),
    ];
    let numbers = |version: &str| -> Vec<u32> {
        version
            .split('.')
            .filter_map(|part| part.parse().ok())
            .collect()
    };
    let pin = manifest
        .lines()
        .find_map(|line| line.strip_prefix("maturin = \"")?.strip_suffix('"'))
        .unwrap_or_default();

    assert!(!numbers(pin).is_empty(), "{pin}");
    for project in projects {
        let range = project
            .lines()
            .find_map(|line| {
                line.strip_prefix("requires = [\"maturin>=")?
                    .strip_suffix("\"]")
            })
            .unwrap_or_default();
        let (floor, ceiling) = range.split_once(",<").unwrap_or_default();
        assert!(
            !numbers(floor).is_empty() && !numbers(ceiling).is_empty(),
            "{range}"
        );
        assert!(
            numbers(floor) <= numbers(pin) && numbers(pin) < numbers(ceiling),
            "{pin} in {range}"
        );
    }
}

/// `doctor` holds maturin to its pin.
///
/// Scenario: `doctor` runs on the clean machine, where maturin reports its
/// pin; then on a machine whose manifest pins maturin at 1.15.0, on line
/// 10, while the maturin that `uvx` runs reports 1.16.0.
///
/// Expected behavior:
/// - on the clean machine `doctor` asks maturin its version through `uvx`,
///   at the pin, and finds nothing;
/// - on the other its one finding is exactly the line below: `PIN-001` at
///   the pin's own line, with both versions and the two ways to mend it.
#[test]
fn doctor_holds_maturin_to_its_pin() {
    let clean = Fake::clean();
    let moved = Fake::clean()
        .answering(
            "cargo metadata",
            exits(
                0,
                &metadata("0.13.6").replace(r#""maturin":"1.16.0""#, r#""maturin":"1.15.0""#),
            ),
        )
        .with_file(
            MANIFEST,
            &manifest("0.13.6").replace("maturin = \"1.16.0\"", "maturin = \"1.15.0\""),
        );

    let held = run("doctor", &clean);
    let found = run("doctor", &moved);

    assert_eq!((held.exit, held.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        clean.lines("maturin --version"),
        ["uvx --from maturin==1.16.0 maturin --version"]
    );
    assert_eq!(found.exit, Exit::Findings);
    assert_eq!(
        found.out,
        [
            "[PIN-001] tools/xtask/Cargo.toml:10: `uvx --from maturin==1.15.0 maturin --version` reports 1.16.0, and the pin is 1.15.0. — fix: Run `uvx --from 'maturin==1.15.0' maturin --version` alone to read why it does not start. Or set the pin to 1.16.0 in the change that moves the tool to it."
        ]
    );
    assert_eq!(heads(&found.out), ["[PIN-001] tools/xtask/Cargo.toml:10"]);
}
