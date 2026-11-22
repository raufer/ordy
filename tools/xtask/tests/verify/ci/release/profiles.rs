// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the release's dry run builds with, as the files that state it hold
//! it: the two profiles of the root's manifest, and maturin's settings in
//! the project of the program and in the Python package's.

use toml::de::{DeTable, DeValue};

/// The root's manifest, as committed.
const ROOT: &str = include_str!("../../../../../../Cargo.toml");

/// The project of the program's wheel, as committed.
const PROGRAM: &str = include_str!("../../../../../../pyproject.toml");

/// The Python package's project, as committed.
const PACKAGE: &str = include_str!("../../../../../../python/pyproject.toml");

/// Returns the value at `keys` of the TOML document `text`, one key inside
/// the other, as the document writes it; none where no value stands there
/// or the document is no TOML.
fn written<'t>(text: &'t str, keys: &[&str]) -> Option<&'t str> {
    let document = DeTable::parse(text).ok()?;
    let (last, above) = keys.split_last()?;
    let mut table = document.get_ref();
    for key in above {
        let (_, inner) = table.iter().find(|(name, _)| name.get_ref() == key)?;
        let DeValue::Table(inner) = inner.get_ref() else {
            return None;
        };
        table = inner;
    }
    let (_, value) = table.iter().find(|(name, _)| name.get_ref() == last)?;
    text.get(value.span())
}

/// What a release ships is built under the two profiles that the workflow
/// names, and no wheel carries maturin's bill of materials.
///
/// Scenario: the root's manifest and the two projects that maturin builds
/// are read as committed, each by a parser of TOML, and the values that the
/// release's build rests on are read out of them.
///
/// Expected behavior:
/// - the profile `release` states full link-time optimisation and one
///   codegen unit, and states no `panic`, so that a panic in the extension
///   module is unwound;
/// - the profile `dist` inherits `release` and aborts on a panic;
/// - the program's project is the distribution `importa-cli`, built under
///   `dist`, and the Python package's is `importa-api`, which names no
///   profile, so that the workflow and an installer build it under
///   `release`;
/// - neither project lets maturin write its bill of materials.
#[test]
fn what_a_release_ships_is_built_under_its_two_profiles_and_carries_no_bill_of_materials() {
    let profile = |name: &str, key: &str| written(ROOT, &["profile", name, key]);

    assert_eq!(
        (
            profile("release", "lto"),
            profile("release", "codegen-units"),
            profile("release", "panic")
        ),
        (Some("\"fat\""), Some("1"), None)
    );
    assert_eq!(
        (profile("dist", "inherits"), profile("dist", "panic")),
        (Some("\"release\""), Some("\"abort\""))
    );
    assert_eq!(
        (
            written(PROGRAM, &["project", "name"]),
            written(PROGRAM, &["tool", "maturin", "profile"]),
            written(PACKAGE, &["project", "name"]),
            written(PACKAGE, &["tool", "maturin", "profile"])
        ),
        (
            Some("\"importa-cli\""),
            Some("\"dist\""),
            Some("\"importa-api\""),
            None
        )
    );
    for project in [PROGRAM, PACKAGE] {
        assert_eq!(
            written(project, &["tool", "maturin", "sbom", "rust"]),
            Some("false")
        );
    }
}
