// SPDX-License-Identifier: MIT OR Apache-2.0
//! The release's table: where a row stands says who fetches it, and a row
//! of the release holds one archive for each triple of a runner.

use super::{SUM, fetcher_with, manifest, packer};
use crate::ci::archives::judge;
use crate::doctor::Source;

/// The stand-in tools of the release's table: `fetcher`, which CI
/// installs, and `packer`, which the release alone fetches.
const RELEASE_TOOLS: [(&str, Source); 2] =
    [("fetcher", Source::Archive), ("packer", Source::Release)];

/// A row of the release for `packer` at `version`, with one archive under
/// each of `archives`, each a triple and an archive's kind.
fn release_row(version: &str, archives: &[(&str, &str)]) -> String {
    let head = format!(
        "\n[package.metadata.release-archives.packer]\nversion = \"{version}\"\nprograms = [\"packer\"]\n"
    );
    let tables = archives
        .iter()
        .map(|(triple, kind)| {
            format!(
                "\n[package.metadata.release-archives.packer.{triple}]\naddress = \"https://example.org/packer/v{version}/packer.{kind}\"\nsha256 = \"{SUM}\"\nkind = \"{kind}\"\n"
            )
        })
        .collect::<Vec<String>>()
        .concat();
    head + &tables
}

/// The findings of a manifest with `rows`, judged against the tools of the
/// release's table, each as its printed line.
fn found_with_release(rows: &str) -> Vec<String> {
    judge("tools/xtask/Cargo.toml", &manifest(rows), &RELEASE_TOOLS)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A tool of the release with a row at its pin, and an archive of a kind
/// that the release unpacks under each triple of a runner, has no finding.
///
/// Scenario: `fetcher` has its row in CI's table; `packer` has its row in
/// the release's table at its pin, `0.4.0`, with a `tar.xz` for
/// `x86_64-unknown-linux-gnu` and a `zip` for `x86_64-pc-windows-msvc`.
///
/// Expected behavior:
/// - nothing is found.
#[test]
fn a_row_of_the_release_with_an_archive_for_each_of_its_triples_has_no_finding() {
    let rows = fetcher_with(0, "version = \"1.2.3\"")
        + &release_row(
            "0.4.0",
            &[
                ("x86_64-unknown-linux-gnu", "tar.xz"),
                ("x86_64-pc-windows-msvc", "zip"),
            ],
        );

    assert_eq!(found_with_release(&rows), Vec::<String>::new());
}

/// Where a row stands says who fetches it: a tool of the release with no
/// row there, or with its row in CI's table, is found, and so is a tool
/// with a row in both tables.
///
/// Scenario: in turn, `packer`, pinned on line 6, has no row; its row,
/// written as CI's, stands in CI's table from line 15; and `fetcher`,
/// whose row in CI's table opens on line 9, has a row in the release's
/// table too, from line 16.
///
/// Expected behavior:
/// - with no row, one finding at line 6, which names the release's table;
/// - with its row in CI's table, a finding at line 15, that CI does not
///   install it, beside the one at line 6;
/// - with a row in both tables, a finding at line 9 that names both, and
///   one at line 16, that the release does not fetch it alone, beside the
///   one at line 6 for `packer`.
#[test]
fn where_a_row_stands_says_who_fetches_it() {
    let missing = "[PIN-001] tools/xtask/Cargo.toml:6: The release fetches `packer` from its release's archive, and `[package.metadata.release-archives]` holds no row for it. — fix: Add `[package.metadata.release-archives.packer]` with `version` and `programs` and an archive for each triple that it runs on, from the release that the pin names.";
    let fetcher = fetcher_with(0, "version = \"1.2.3\"");

    assert_eq!(found_with_release(&fetcher), [missing]);
    assert_eq!(
        found_with_release(&(fetcher.clone() + &packer())),
        [
            missing,
            "[PIN-001] tools/xtask/Cargo.toml:16: `[package.metadata.archives]` holds a row for `packer`, which CI does not install from an archive. — fix: Remove the row, or say in `Pinned::source` of `tools/xtask/src/doctor.rs` that CI installs the tool from an archive."
        ]
    );
    let both = format!(
        "{fetcher}\n[package.metadata.release-archives.fetcher]\nversion = \"1.2.3\"\nprograms = [\"fetcher\"]\n"
    );
    assert_eq!(
        found_with_release(&both),
        [
            missing,
            "[PIN-001] tools/xtask/Cargo.toml:9: `fetcher` has a row in `[package.metadata.archives]` and one in `[package.metadata.release-archives]`, so two workflows would fetch it. — fix: Keep the one row that the tool's source names: in the second table for a tool that the release alone fetches, and in the first for one that CI installs.",
            "[PIN-001] tools/xtask/Cargo.toml:16: `[package.metadata.release-archives]` holds a row for `fetcher`, which the release does not fetch alone. — fix: Remove the row, or name the tool in `RELEASED` of `tools/xtask/src/ci/archives.rs` and in no `Pinned::source`."
        ]
    );
}

/// An archive of the release stands under a triple of a runner and is of a
/// kind that the release unpacks, a row holds one at least, and CI's table
/// admits no `tar.xz`.
///
/// Scenario: in turn, `packer`'s row of the release, whose header is on
/// line 16, holds an archive for `riscv64gc-unknown-linux-gnu`; an archive
/// of the kind `tar.bz2`; and no archive; and `fetcher`'s row in CI's
/// table, whose header is on line 9, is of the kind `tar.xz`.
///
/// Expected behavior:
/// - the triple is found, with the five that runners use;
/// - the kind is found, with the three that the release unpacks;
/// - a row with no archive is found;
/// - CI's `tar.xz` is found, with the two kinds that `ci.yml` unpacks.
#[test]
fn an_archive_of_the_release_is_under_a_runner_s_triple_and_of_a_kind_it_unpacks() {
    let fetcher = fetcher_with(0, "version = \"1.2.3\"");
    let at = |rows: String| found_with_release(&(fetcher.clone() + &rows));

    assert_eq!(
        at(release_row(
            "0.4.0",
            &[("riscv64gc-unknown-linux-gnu", "tar.xz")]
        )),
        [
            "[PIN-001] tools/xtask/Cargo.toml:16: The row of `packer` holds an archive for `riscv64gc-unknown-linux-gnu`, a triple that no runner of `release.yml` uses. — fix: Remove it, or name the triple in `TRIPLES` of `tools/xtask/src/ci/archives.rs` with the runner that uses it: `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-pc-windows-msvc`, `aarch64-unknown-linux-gnu` and `x86_64-unknown-linux-gnu`."
        ]
    );
    assert_eq!(
        at(release_row(
            "0.4.0",
            &[("x86_64-unknown-linux-gnu", "tar.bz2")]
        )),
        [
            "[PIN-001] tools/xtask/Cargo.toml:16: The `kind` of `packer` for `x86_64-unknown-linux-gnu` is `tar.bz2`, which the workflow does not unpack. — fix: Set `kind` to one of `tar.gz`, `tar.xz` and `zip`."
        ]
    );
    assert_eq!(
        at(release_row("0.4.0", &[])),
        [
            "[PIN-001] tools/xtask/Cargo.toml:16: The row of `packer` holds no archive. — fix: Add `[package.metadata.release-archives.packer.<triple>]` with `address`, `sha256` and `kind` for each triple of `TRIPLES` that its tool runs on."
        ]
    );
    let xz = fetcher_with(
        1,
        "address = \"https://example.org/fetcher/1.2.3/fetcher-linux.tar.xz\"",
    )
    .replace("kind = \"tar.gz\"", "kind = \"tar.xz\"");
    assert_eq!(
        found_with_release(&(xz + &release_row("0.4.0", &[("x86_64-unknown-linux-gnu", "zip")]))),
        [
            "[PIN-001] tools/xtask/Cargo.toml:9: The `kind` of `fetcher` is `tar.xz`, which the workflow does not unpack. — fix: Set `kind` to one of `tar.gz` and `zip`."
        ]
    );
}

/// A tool of the release with a row and no pin is found at the table of the
/// pins, so that no row stands at a version that nothing holds.
///
/// Scenario: `packer` has its row of the release at `0.4.0`, and the pins,
/// whose table opens on line 4, hold none for it.
///
/// Expected behavior:
/// - one finding at line 4, which says that `packer` has no pin and where
///   to add it.
#[test]
fn a_tool_of_the_release_with_no_pin_is_found_at_the_table_of_the_pins() {
    let rows = fetcher_with(0, "version = \"1.2.3\"")
        + &release_row("0.4.0", &[("x86_64-unknown-linux-gnu", "tar.xz")]);
    let unpinned = manifest(&rows).replace("packer = \"0.4.0\"\n", "");

    let found: Vec<String> = judge("tools/xtask/Cargo.toml", &unpinned, &RELEASE_TOOLS)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            "[PIN-001] tools/xtask/Cargo.toml:4: The tool `packer`, which the release fetches, has no pin. — fix: Add `packer = \"<version>\"` under `[package.metadata.pins]`, at the version of its row."
        ]
    );
}

/// An archive of the release states its SHA-256 as `sha256sum` prints it.
///
/// Scenario: `packer`'s row of the release, whose header is on line 16,
/// holds one archive for `x86_64-unknown-linux-gnu`, whose `sha256` is in
/// turn 63 digits, in capital letters, and with the prefix `sha256:` that a
/// release's own listing gives.
///
/// Expected behavior:
/// - each is one finding at line 16, which names the tool and the triple
///   and says how a digest is written.
#[test]
fn an_archive_of_the_release_states_its_sha_256_as_sha256sum_prints_it() {
    let fetcher = fetcher_with(0, "version = \"1.2.3\"");
    let finding = "[PIN-001] tools/xtask/Cargo.toml:16: The `sha256` of `packer` for `x86_64-unknown-linux-gnu` is not 64 hexadecimal digits in small letters. — fix: Give the archive's SHA-256 as `sha256sum` prints it, with no prefix.";
    let row = release_row("0.4.0", &[("x86_64-unknown-linux-gnu", "tar.xz")]);
    let digests = [
        SUM.get(1..).unwrap_or_default().to_owned(),
        SUM.to_uppercase(),
        format!("sha256:{SUM}"),
    ];

    for digest in digests {
        assert_eq!(
            found_with_release(&(fetcher.clone() + &row.replace(SUM, &digest))),
            [finding],
            "{digest}"
        );
    }
}
