// SPDX-License-Identifier: MIT OR Apache-2.0
//! maturin's pin: `doctor` holds the tool to it, and it lies inside the
//! range that each project gives its build system, so that the wheel the
//! tool builds is one that any builder of the project may build. And uv's
//! pin: the member's project requires that one version of uv, so that the
//! tool's pin is the one home that both state.
//!
//! The range is read in one form and in no other: one entry of `requires`
//! for maturin, `maturin>=<lower>,<<upper>`, each bound numbers joined by
//! dots, with no space, no other clause and no marker. Any other spelling
//! is refused with [`FORM`], and no part of an entry is ever left out of
//! the reading. A parser of Python's version specifiers would be a
//! dependency for this one test; a single stated form that refuses every
//! other never misreads.

use toml::de::{DeTable, DeValue};
use xtask::changelog::release::program::value_at;
use xtask::finding::Exit;

use crate::fake::{Fake, MANIFEST, exits, heads, manifest, metadata, run};

/// What a range in another form is refused with: the one form that is read.
const FORM: &str = "the range of maturin is read in one form: one line `requires = [...]`, with one entry for maturin, `maturin>=<lower>,<<upper>`, each bound numbers joined by dots, and no space, no other clause and no marker in it";

/// Returns the numbers of a version that is numbers joined by dots; nothing
/// when a part of it is anything but digits.
fn numbers(version: &str) -> Option<Vec<u32>> {
    version
        .split('.')
        .map(|part| {
            if part.chars().all(|digit| digit.is_ascii_digit()) {
                part.parse().ok()
            } else {
                None
            }
        })
        .collect()
}

/// Returns the bounds that the text of a project gives maturin in its
/// build system, the lower and the upper, or the refusal of a range that
/// is not in the one form that is read.
fn range(project: &str) -> Result<(Vec<u32>, Vec<u32>), String> {
    let refused = |what: &str| format!("{what}; {FORM}.");
    let lines: Vec<&str> = project
        .lines()
        .filter(|line| line.starts_with("requires = "))
        .collect();
    let [line] = lines.as_slice() else {
        return Err(refused(&format!(
            "the project holds {} line(s) that open with `requires = `",
            lines.len()
        )));
    };
    let unread = || refused(&format!("`{line}` is not read"));
    let list = line
        .strip_prefix("requires = [")
        .and_then(|rest| rest.strip_suffix(']'))
        .ok_or_else(unread)?;
    // Between two quotes is an entry; outside them, nothing before the
    // first, nothing after the last, and a comma and a space between two.
    let pieces: Vec<&str> = list.split('"').collect();
    let closing = pieces.len().saturating_sub(1);
    let spaced = pieces.iter().step_by(2).enumerate().all(|(place, piece)| {
        if place == 0 || place * 2 == closing {
            piece.is_empty()
        } else {
            *piece == ", "
        }
    });
    if pieces.len().is_multiple_of(2) || !spaced {
        return Err(unread());
    }
    let named = |entry: &&str| {
        entry.strip_prefix("maturin").is_some_and(|rest| {
            !rest.starts_with(|next: char| next.is_ascii_alphanumeric() || "._-".contains(next))
        })
    };
    let entries: Vec<&str> = pieces
        .iter()
        .skip(1)
        .step_by(2)
        .copied()
        .filter(named)
        .collect();
    let [entry] = entries.as_slice() else {
        return Err(refused(&format!(
            "`{line}` holds {} entries for maturin",
            entries.len()
        )));
    };
    entry
        .strip_prefix("maturin>=")
        .and_then(|bounds| bounds.split_once(",<"))
        .and_then(|(lower, upper)| Some((numbers(lower)?, numbers(upper)?)))
        .ok_or_else(|| refused(&format!("`{entry}` is not read")))
}

/// Returns whether `pin` is at or above `lower` and below `upper`, each a
/// version's numbers; a version with fewer numbers ends in zeros.
fn inside(pin: &[u32], lower: &[u32], upper: &[u32]) -> bool {
    let length = pin.len().max(lower.len()).max(upper.len());
    let whole = |version: &[u32]| {
        let mut padded = version.to_vec();
        padded.resize(length, 0);
        padded
    };
    whole(lower) <= whole(pin) && whole(pin) < whole(upper)
}

/// Returns the string at `keys` of the TOML `text`, one key inside the
/// other, as the parser reads it; nothing for a key that is missing or a
/// value that is no string.
fn string_at(text: &str, keys: &[&str]) -> Option<String> {
    let document = DeTable::parse(text).ok()?;
    let value = value_at(document.get_ref(), keys)?;
    if let DeValue::String(stated) = value.get_ref() {
        Some(stated.to_string())
    } else {
        None
    }
}

/// uv's pin is the one version that the member's project requires of uv.
///
/// Scenario: uv's pin is read from `[package.metadata.pins]` of the tool's
/// manifest, and `required-version` of `[tool.uv]` from the member's
/// project, each as the tree holds it.
///
/// Expected behavior:
/// - the manifest pins uv;
/// - the project requires exactly that version: `==` and the pin, and no
///   range.
#[test]
fn uv_s_pin_is_the_one_version_that_the_member_s_project_requires() {
    let manifest = include_str!("../../../Cargo.toml");
    let project = include_str!("../../../../../python/pyproject.toml");
    let pin = string_at(manifest, &["package", "metadata", "pins", "uv"]);
    let required = string_at(project, &["tool", "uv", "required-version"]);

    assert!(pin.is_some(), "the manifest pins no uv");
    assert_eq!(required, pin.map(|pin| format!("=={pin}")));
}

/// maturin's pin lies inside the range that each project gives its build system.
///
/// Scenario: maturin's pin is read from the tool's manifest, and the range
/// of `[build-system]` from the `pyproject.toml` at the top and from the
/// member's, each as the tree holds it.
///
/// Expected behavior:
/// - the manifest holds a pin that is numbers joined by dots;
/// - each project gives the range in the one form that is read;
/// - the pin is at or above each lower bound, and below each upper bound.
#[test]
fn maturin_s_pin_lies_inside_the_range_that_each_project_gives_its_build_system() {
    let manifest = include_str!("../../../Cargo.toml");
    let projects = [
        include_str!("../../../../../pyproject.toml"),
        include_str!("../../../../../python/pyproject.toml"),
    ];
    let written = manifest
        .lines()
        .find_map(|line| line.strip_prefix("maturin = \"")?.strip_suffix('"'))
        .unwrap_or_default();
    let pin = numbers(written).unwrap_or_default();

    assert!(!pin.is_empty(), "the pin `{written}` is not read");
    for project in projects {
        let (lower, upper) = range(project).unwrap_or_else(|why| panic!("{why}"));
        assert!(
            inside(&pin, &lower, &upper),
            "the pin {written} is outside {lower:?} to {upper:?}"
        );
    }
}

/// A range of maturin in any other form is refused, and no part of it is dropped.
///
/// Scenario: the range is read from two projects in the form that is read,
/// one of them with a second entry for another distribution; then from
/// fifteen that are not: a compatible release, a space after the comma, an
/// environment marker, a third clause that excludes one version, two
/// entries for maturin, an extra, a bound that is no number, a bound with a
/// sign, an upper bound that is admitted, a lower bound that is not, one
/// version alone, single quotes, a list over two lines, two lists, and no
/// list at all.
///
/// Expected behavior:
/// - each of the first two gives the bounds 1.16 and 2;
/// - each of the others is refused, and its refusal ends with the one form
///   that is read.
#[test]
fn a_range_of_maturin_in_any_other_form_is_refused_and_no_part_of_it_is_dropped() {
    for read in [
        "requires = [\"maturin>=1.16,<2\"]",
        "requires = [\"maturin>=1.16,<2\", \"wheel\"]",
    ] {
        assert_eq!(range(read), Ok((vec![1, 16], vec![2])), "{read}");
    }
    for other in [
        "requires = [\"maturin~=1.16\"]",
        "requires = [\"maturin>=1.16, <2\"]",
        "requires = [\"maturin>=1.16,<2; python_version >= '3.11'\"]",
        "requires = [\"maturin>=1.16,<2,!=1.16.0\"]",
        "requires = [\"maturin>=1.16,<2\", \"maturin<3\"]",
        "requires = [\"maturin[patchelf]>=1.16,<2\"]",
        "requires = [\"maturin>=1.x,<2\"]",
        "requires = [\"maturin>=+1.16,<2\"]",
        "requires = [\"maturin>=1.16,<=2\"]",
        "requires = [\"maturin>1.16,<2\"]",
        "requires = [\"maturin==1.16.0\"]",
        "requires = ['maturin>=1.16,<2']",
        "requires = [\n    \"maturin>=1.16,<2\",\n]",
        "requires = [\"maturin>=1.16,<2\"]\nrequires = [\"maturin>=1.16,<2\"]",
        "name = \"importa\"",
    ] {
        let refusal = range(other).err().unwrap_or_default();
        assert!(
            refusal.ends_with(&format!("; {FORM}.")),
            "{other}: {refusal}"
        );
    }
}

/// A pin is inside its range from the lower bound itself up to the last version below the upper bound.
///
/// Scenario: the range from 1.16 to 2 is asked of seven pins: the lower
/// bound written with two numbers and with three, the version before it,
/// the last patch below the upper bound, and the upper bound written with
/// one number, with three, and one patch past it.
///
/// Expected behavior:
/// - `1.16`, `1.16.0` and `1.99.99` are inside;
/// - `1.15.9`, `2`, `2.0.0` and `2.0.1` are outside.
#[test]
fn a_pin_is_inside_its_range_from_the_lower_bound_itself_up_to_below_the_upper_bound() {
    let (lower, upper) = ([1, 16], [2]);

    for pin in [vec![1, 16], vec![1, 16, 0], vec![1, 99, 99]] {
        assert!(inside(&pin, &lower, &upper), "{pin:?}");
    }
    for pin in [vec![1, 15, 9], vec![2], vec![2, 0, 0], vec![2, 0, 1]] {
        assert!(!inside(&pin, &lower, &upper), "{pin:?}");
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
