// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Source, judge};

/// The stand-in tools: two that CI installs from an archive, one that
/// rustup installs and one that `uvx` fetches.
const TOOLS: [(&str, Source); 4] = [
    ("fetcher", Source::Archive),
    ("packer", Source::Archive),
    ("compiler", Source::Toolchain),
    ("runner", Source::Uvx),
];

/// A SHA-256 as `sha256sum` prints it: 64 digits, the first and the last
/// of each range among them.
const SUM: &str = "09af09af09af09af09af09af09af09af09af09af09af09af09af09af09af09af";

/// The address of the stand-in `fetcher` at its pin.
const ADDRESS: &str = "https://example.org/fetcher/1.2.3/fetcher-linux.tar.gz";

/// A manifest whose pins are the stand-ins', on lines 5 to 7, with `rows`
/// from line 8 on.
fn manifest(rows: &str) -> String {
    format!(
        "[package]\nname = \"xtask\"\n\n[package.metadata.pins]\nfetcher = \"1.2.3\"\npacker = \"0.4.0\"\nrunner = \"6.0.0\"\n{rows}"
    )
}

/// A row of seven lines: a blank one, its header, and `keys`, each on
/// its line.
fn row(tool: &str, keys: [&str; 5]) -> String {
    format!(
        "\n[package.metadata.archives.{tool}]\n{}\n",
        keys.join("\n")
    )
}

/// The keys of the stand-in `fetcher`, as its release is.
fn fetcher() -> [String; 5] {
    [
        "version = \"1.2.3\"".to_owned(),
        format!("address = \"{ADDRESS}\""),
        format!("sha256 = \"{SUM}\""),
        "kind = \"tar.gz\"".to_owned(),
        "programs = [\"fetcher\"]".to_owned(),
    ]
}

/// The row of the stand-in `fetcher`, with the key at `index` replaced.
fn fetcher_with(index: usize, key: &str) -> String {
    let mut keys = fetcher();
    keys[index] = key.to_owned();
    row("fetcher", keys.each_ref().map(String::as_str))
}

/// The row of the stand-in `packer`, a zip that holds two programs.
fn packer() -> String {
    row(
        "packer",
        [
            "version = \"0.4.0\"",
            "address = \"https://example.org/packer/v0.4.0/app.zip\"",
            &format!("sha256 = \"{SUM}\""),
            "kind = \"zip\"",
            "programs = [\"packer\", \"packer_x\"]",
        ],
    )
}

/// The findings of a manifest with `rows`, each as its printed line.
fn found(rows: &str) -> Vec<String> {
    judge("tools/xtask/Cargo.toml", &manifest(rows), &TOOLS)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// What every finding about a release says to do.
const MEND: &str = "Set the row's `version`, `address` and `sha256` to those of the release that the pin names, with the checksum that the release's own digest gives.";

/// A table that holds each tool CI installs, at its pin, has no finding.
///
/// Scenario: `fetcher` and `packer` each have a row at their pin: a
/// `tar.gz` with one program and a `zip` with two; the compiler and the
/// tool that `uvx` fetches have none.
///
/// Expected behavior:
/// - nothing is found.
#[test]
fn a_table_that_holds_each_installed_tool_at_its_pin_has_no_finding() {
    let rows = fetcher_with(0, "version = \"1.2.3\"") + &packer();

    assert_eq!(found(&rows), Vec::<String>::new());
}

/// A tool that CI installs and that has no row is found at its pin.
///
/// Scenario: `fetcher` has its row, and `packer`, pinned on line 6, has
/// none.
///
/// Expected behavior:
/// - one finding of `PIN-001`, at line 6, which names the row to add and
///   its five keys.
#[test]
fn a_tool_that_ci_installs_and_that_has_no_row_is_found_at_its_pin() {
    let rows = fetcher_with(0, "version = \"1.2.3\"");

    assert_eq!(
        found(&rows),
        [
            "[PIN-001] tools/xtask/Cargo.toml:6: CI installs `packer` from its release's archive, and `[package.metadata.archives]` holds no row for it. — fix: Add `[package.metadata.archives.packer]` with `version`, `address`, `sha256`, `kind` and `programs`, from the release that the pin names."
        ]
    );
}

/// A row at another version than its pin is found, and so is an address
/// that does not hold the row's version.
///
/// Scenario: the row of `fetcher`, whose header is on line 9, states
/// version 1.2.4 with an address of 1.2.4, where the pin is 1.2.3; then
/// it states the pin with an address that names no version.
///
/// Expected behavior:
/// - the first is one finding at line 9, with both versions;
/// - the second is one finding at line 9, which says the address may
///   name another release.
#[test]
fn a_row_at_another_version_than_its_pin_is_found_and_so_is_an_address_without_it() {
    let moved = fetcher_with(0, "version = \"1.2.4\"").replace("/1.2.3/", "/1.2.4/") + &packer();
    let latest = fetcher_with(
        1,
        "address = \"https://example.org/fetcher/latest/fetcher-linux.tar.gz\"",
    ) + &packer();

    assert_eq!(
        found(&moved),
        [format!(
            "[PIN-001] tools/xtask/Cargo.toml:9: The row of `fetcher` is of version 1.2.4, and the pin is 1.2.3. — fix: {MEND}"
        )]
    );
    assert_eq!(
        found(&latest),
        [format!(
            "[PIN-001] tools/xtask/Cargo.toml:9: The address of `fetcher` does not hold the row's version, 1.2.3, so it may name another release. — fix: {MEND}"
        )]
    );
}

/// The findings of a manifest in which the key at `index` of the row of
/// `fetcher` is `key`, each as its id, its place and its message, before
/// its fix.
fn faults(index: usize, key: &str) -> Vec<String> {
    found(&(fetcher_with(index, key) + &packer()))
        .iter()
        .map(|line| line.split(" — fix: ").next().unwrap_or_default().to_owned())
        .collect()
}

/// A checksum is 64 hexadecimal digits in small letters, and nothing
/// else.
///
/// Scenario: the checksum of `fetcher` is, in turn, of 63 digits, of 65,
/// with a capital, and with the character that comes before or after
/// each range of digits in place of the range's end: `/` for `0`, `:`
/// for `9`, a backtick for `a` and `g` for `f`.
///
/// Expected behavior:
/// - each is the one `PIN-001` finding, at line 9 of
///   `tools/xtask/Cargo.toml`, that the checksum is not 64 hexadecimal
///   digits in small letters.
#[test]
fn a_checksum_is_sixty_four_hexadecimal_digits_in_small_letters() {
    for digits in [
        SUM.chars().skip(1).collect(),
        format!("{SUM}0"),
        SUM.replace('a', "A"),
        SUM.replace('0', "/"),
        SUM.replace('9', ":"),
        SUM.replace('a', "`"),
        SUM.replace('f', "g"),
    ] {
        assert_eq!(
            faults(2, &format!("sha256 = \"{digits}\"")),
            [
                "[PIN-001] tools/xtask/Cargo.toml:9: The `sha256` of `fetcher` is not 64 hexadecimal digits in small letters."
            ],
            "{digits}"
        );
    }
}

/// An archive is at an HTTPS address that ends with its kind, and its
/// kind is one that the workflow unpacks.
///
/// Scenario: the row of `fetcher` states, in turn, its address over
/// plain HTTP; the kind `tar.xz`; the kind `zip` while its address ends
/// with `.tar.gz`; an address that holds `.tar.gz` and ends with `.sig`;
/// and an address that ends with `tar.gz` after no full stop.
///
/// Expected behavior:
/// - each is one `PIN-001` finding, at line 9 of `tools/xtask/Cargo.toml`,
///   which names what the address or the kind is not.
#[test]
fn an_archive_is_at_an_https_address_that_ends_with_a_kind_the_workflow_unpacks() {
    assert_eq!(
        faults(
            1,
            &format!("address = \"{}\"", ADDRESS.replace("https", "http"))
        ),
        [
            "[PIN-001] tools/xtask/Cargo.toml:9: The address of `fetcher` does not open with `https://`."
        ]
    );
    assert_eq!(
        faults(3, "kind = \"tar.xz\""),
        [
            "[PIN-001] tools/xtask/Cargo.toml:9: The `kind` of `fetcher` is `tar.xz`, which the workflow does not unpack."
        ]
    );
    assert_eq!(
        faults(3, "kind = \"zip\""),
        [
            "[PIN-001] tools/xtask/Cargo.toml:9: The address of `fetcher` does not end with `.zip`, the row's `kind`."
        ]
    );
    for address in [
        format!("{ADDRESS}.sig"),
        ADDRESS.replace("-linux.tar.gz", "-linuxtar.gz"),
    ] {
        assert_eq!(
            faults(1, &format!("address = \"{address}\"")),
            [
                "[PIN-001] tools/xtask/Cargo.toml:9: The address of `fetcher` does not end with `.tar.gz`, the row's `kind`."
            ],
            "{address}"
        );
    }
}

/// A row names one program or more, each by a file's name.
///
/// Scenario: `programs` of `fetcher` is, in turn, an empty list, a
/// string, a list of a number, a list of an empty name, a list whose
/// second name holds a space, a list of a name with a folder, and
/// missing.
///
/// Expected behavior:
/// - each is the one `PIN-001` finding, at line 9 of
///   `tools/xtask/Cargo.toml`, that `programs` is not a list of one or more
///   files' names.
#[test]
fn a_row_names_one_program_or_more_each_by_a_file_s_name() {
    for programs in [
        "programs = []",
        "programs = \"fetcher\"",
        "programs = [1]",
        "programs = [\"\"]",
        "programs = [\"fetcher\", \"a b\"]",
        "programs = [\"bin/fetcher\"]",
        "# no programs",
    ] {
        assert_eq!(
            faults(4, programs),
            [
                "[PIN-001] tools/xtask/Cargo.toml:9: The row of `fetcher` does not state `programs` as a list of one or more files' names."
            ],
            "{programs}"
        );
    }
}

/// A key that a row does not state as a string is found by its name, and
/// is judged for nothing else.
///
/// Scenario: the row of `fetcher` lacks, in turn, its `version` and its
/// `sha256`, states its `address` as a number, and its `kind` as a list.
///
/// Expected behavior:
/// - each is one `PIN-001` finding, at line 9 of `tools/xtask/Cargo.toml`,
///   which names the key.
#[test]
fn a_key_that_a_row_does_not_state_as_a_string_is_found_by_its_name() {
    for (index, key, name) in [
        (0, "# no version", "version"),
        (1, "address = 1", "address"),
        (2, "# no sha256", "sha256"),
        (3, "kind = [\"zip\"]", "kind"),
    ] {
        assert_eq!(
            faults(index, key),
            [format!(
                "[PIN-001] tools/xtask/Cargo.toml:9: The row of `fetcher` states no `{name}` as a string."
            )],
            "{key}"
        );
    }
}

/// A row that the workflow would install and that no pin asks for is
/// found, and so is a key that the workflow does not read.
///
/// Scenario: beside the rows of `fetcher` and `packer`, from line 23 on,
/// there is a row for the compiler, one for the tool that `uvx` fetches
/// and one for a tool that `doctor` does not know; then the row of
/// `fetcher` gains a key `url`; then the table sets `fetcher` to a
/// string.
///
/// Expected behavior:
/// - the three rows are each found at their header, in the file's order;
/// - the key is found at the row's header, by name;
/// - a row that is no table is found, and `packer`, which then has no
///   row, at its pin.
#[test]
fn a_row_that_no_pin_asks_for_is_found_and_so_is_a_key_that_is_not_read() {
    let keys = fetcher();
    let keys = keys.each_ref().map(String::as_str);
    let extra = fetcher_with(0, "version = \"1.2.3\"")
        + &packer()
        + &row("compiler", keys)
        + &row("runner", keys)
        + &row("stranger", keys);
    let another = "Remove the row, or say in `Pinned::source` of `tools/xtask/src/doctor.rs` that CI installs the tool from an archive.";

    assert_eq!(
        found(&extra),
        [
            format!("[PIN-001] tools/xtask/Cargo.toml:23: `[package.metadata.archives]` holds a row for `compiler`, which CI does not install from an archive. — fix: {another}"),
            format!("[PIN-001] tools/xtask/Cargo.toml:30: `[package.metadata.archives]` holds a row for `runner`, which CI does not install from an archive. — fix: {another}"),
            "[PIN-001] tools/xtask/Cargo.toml:37: `[package.metadata.archives]` holds a row for `stranger`, which is no tool that `doctor` holds to a pin. — fix: Remove the row, or add the tool to `Pinned` in `tools/xtask/src/doctor.rs` with its pin.".to_owned(),
        ]
    );
    assert_eq!(
        found(&(fetcher_with(4, "programs = [\"fetcher\"]\nurl = \"x\"") + &packer())),
        [
            "[PIN-001] tools/xtask/Cargo.toml:9: The row of `fetcher` has a key `url`, which the workflow does not read. — fix: Remove it, or spell it as one of `version`, `address`, `sha256`, `kind` and `programs`."
        ]
    );
    assert_eq!(
        found("\n[package.metadata.archives]\nfetcher = \"1.2.3\"\n"),
        [
            "[PIN-001] tools/xtask/Cargo.toml:6: CI installs `packer` from its release's archive, and `[package.metadata.archives]` holds no row for it. — fix: Add `[package.metadata.archives.packer]` with `version`, `address`, `sha256`, `kind` and `programs`, from the release that the pin names.",
            "[PIN-001] tools/xtask/Cargo.toml:10: The row of `fetcher` is not a table. — fix: Write it as `[package.metadata.archives.fetcher]`, with `version`, `address`, `sha256`, `kind` and `programs`.",
        ]
    );
}

/// A manifest that is not TOML is one finding, and never an empty table.
///
/// Scenario: the manifest's text opens a table that it does not close.
///
/// Expected behavior:
/// - one finding at line 1, which says that the archives cannot be read.
#[test]
fn a_manifest_that_is_not_toml_is_a_finding_and_never_an_empty_table() {
    let lines: Vec<String> = judge("tools/xtask/Cargo.toml", "[package\n", &TOOLS)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        lines,
        [
            "[PIN-001] tools/xtask/Cargo.toml:1: The manifest is not TOML, so the archives that CI installs cannot be read. — fix: Correct the manifest until `cargo metadata` reads it."
        ]
    );
}

mod release;
