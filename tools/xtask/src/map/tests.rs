// SPDX-License-Identifier: MIT OR Apache-2.0
//! The paths whose change wakes the map lint, and the paths that leave it
//! asleep.

use super::watched;

/// A manifest, the map, an example or a bench wakes the lint.
///
/// Scenario: the root manifest, a crate's manifest, the map, an example of a crate and a bench of a crate are each the one changed path.
///
/// Expected behavior:
/// - each is a path that the lint watches.
#[test]
fn a_manifest_the_map_an_example_or_a_bench_wakes_the_lint() {
    for path in [
        "Cargo.toml",
        "crates/formats/Cargo.toml",
        "crates/map.toml",
        "crates/formats/examples/schemas.rs",
        "crates/mechanisms/fold/benches/join.rs",
    ] {
        assert!(watched(path), "{path}");
    }
}

/// A source file, a hub or the lockfile leaves the lint asleep.
///
/// Scenario: a crate's source file, a hub, the lockfile and a file of the lint itself are each the one changed path.
///
/// Expected behavior:
/// - none is a path that the lint watches.
#[test]
fn a_source_file_a_hub_or_the_lock_leaves_the_lint_asleep() {
    for path in [
        "crates/formats/src/lib.rs",
        "tools/AGENTS.md",
        "Cargo.lock",
        "tools/xtask/src/map/mod.rs",
    ] {
        assert!(!watched(path), "{path}");
    }
}
