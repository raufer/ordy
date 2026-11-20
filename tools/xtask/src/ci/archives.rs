// SPDX-License-Identifier: MIT OR Apache-2.0
//! The archives that CI installs the pinned tools from: the rows of
//! `[package.metadata.archives]` in this crate's manifest, beside the pins.
//!
//! The workflow installs every row in one loop and names no tool, so a tool
//! that CI must install is a row here and no edit of the workflow. [`judge`]
//! holds the table to the pins:
//!
//! - every tool that CI installs from an archive ([`Source::Archive`]) has its
//!   row, and no other tool has one;
//! - a row's `version` is the tool's pin, and its `address` holds that version;
//! - its `address` opens with `https://` and ends with its `kind`, which is
//!   `tar.gz` or `zip`, the two that the workflow unpacks;
//! - its `sha256` is 64 hexadecimal digits in small letters, as `sha256sum`
//!   prints them;
//! - its `programs` names at least one program, each a file's name.
//!
//! A finding is of `PIN-001`, at the row's line in the manifest.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::doctor::{LINT, Pinned, Source};
use crate::finding::Finding;
use crate::stages::quoted;

/// The table of the manifest that holds the rows.
pub const TABLE: &str = "[package.metadata.archives]";

/// The kinds of archive that the workflow unpacks.
pub const KINDS: [&str; 2] = ["tar.gz", "zip"];

/// The keys of a row.
const KEYS: [&str; 5] = ["version", "address", "sha256", "kind", "programs"];

/// What to do about a row that is not as its release is.
const MEND: &str = "Set the row's `version`, `address` and `sha256` to those of the release that the pin names, with the checksum that the release's own digest gives.";

/// Returns every tool that `doctor` holds to a pin, by the name its pin
/// spells, with how CI comes by it.
#[must_use]
pub fn pinned() -> Vec<(&'static str, Source)> {
    Pinned::ALL
        .iter()
        .map(|tool| (tool.name(), tool.source()))
        .collect()
}

/// Returns a finding for each way the rows of [`TABLE`] in `manifest`, the
/// text of the manifest at `path`, are not what the pins beside them ask for
/// of `tools`, each a pinned tool's name and how CI comes by it.
#[must_use]
pub fn judge(path: &str, manifest: &str, tools: &[(&str, Source)]) -> Vec<Finding> {
    let at = |start: usize, message: &str, fix: &str| {
        let line = 1 + manifest
            .bytes()
            .take(start)
            .filter(|byte| *byte == b'\n')
            .count();
        Finding::new(
            LINT,
            path,
            u32::try_from(line).unwrap_or(u32::MAX),
            message,
            fix,
        )
    };
    let Ok(document) = DeTable::parse(manifest) else {
        return vec![at(
            0,
            "The manifest is not TOML, so the archives that CI installs cannot be read.",
            "Correct the manifest until `cargo metadata` reads it.",
        )];
    };
    let metadata =
        table(document.get_ref(), "package").and_then(|package| table(package, "metadata"));
    let pins = metadata.and_then(|metadata| table(metadata, "pins"));
    let rows = metadata.and_then(|metadata| table(metadata, "archives"));
    let mut found = Vec::new();
    for (name, source) in tools {
        let row = rows.and_then(|rows| rows.get_key_value(*name));
        let pin = pins.and_then(|pins| text(pins, name));
        match (source, row) {
            (Source::Archive, Some((key, row))) => {
                let faults = faults(name, pin, row.get_ref());
                found.extend(
                    faults
                        .iter()
                        .map(|(message, fix)| at(key.span().start, message, fix)),
                );
            }
            (Source::Archive, None) => found.push(at(
                pins.and_then(|pins| pins.get_key_value(*name))
                    .map_or(0, |(key, _)| key.span().start),
                &format!(
                    "CI installs `{name}` from its release's archive, and `{TABLE}` holds no row for it."
                ),
                &format!(
                    "Add `[package.metadata.archives.{name}]` with {}, from the release that the pin names.",
                    quoted(&KEYS)
                ),
            )),
            (Source::Toolchain | Source::Uvx, Some((key, _))) => found.push(at(
                key.span().start,
                &format!(
                    "`{TABLE}` holds a row for `{name}`, which CI does not install from an archive."
                ),
                "Remove the row, or say in `Pinned::source` of `tools/xtask/src/doctor.rs` that CI installs the tool from an archive.",
            )),
            (Source::Toolchain | Source::Uvx, None) => {}
        }
    }
    for key in rows.into_iter().flat_map(DeTable::keys) {
        let name = key.get_ref().as_ref();
        if tools.iter().all(|(tool, _)| *tool != name) {
            found.push(at(
                key.span().start,
                &format!(
                    "`{TABLE}` holds a row for `{name}`, which is no tool that `doctor` holds to a pin."
                ),
                "Remove the row, or add the tool to `Pinned` in `tools/xtask/src/doctor.rs` with its pin.",
            ));
        }
    }
    found.sort();
    found
}

/// Returns what is wrong with the row of `name`, whose pin is `pin`: each
/// fault as what happened and what to do.
fn faults(name: &str, pin: Option<&str>, row: &DeValue<'_>) -> Vec<(String, String)> {
    let DeValue::Table(row) = row else {
        return vec![(
            format!("The row of `{name}` is not a table."),
            format!(
                "Write it as `[package.metadata.archives.{name}]`, with {}.",
                quoted(&KEYS)
            ),
        )];
    };
    let mut faults = Vec::new();
    for key in row.keys().map(|key| key.get_ref().as_ref()) {
        if !KEYS.contains(&key) {
            faults.push((
                format!("The row of `{name}` has a key `{key}`, which the workflow does not read."),
                format!("Remove it, or spell it as one of {}.", quoted(&KEYS)),
            ));
        }
    }
    let mut value = |key: &str| {
        let value = text(row, key);
        if value.is_none() {
            faults.push((
                format!("The row of `{name}` states no `{key}` as a string."),
                format!("Add `{key} = \"…\"` to the row."),
            ));
        }
        value.unwrap_or_default()
    };
    let (version, address) = (value("version"), value("address"));
    let (sha256, kind) = (value("sha256"), value("kind"));
    if let Some(pin) = pin.filter(|pin| !version.is_empty() && *pin != version) {
        faults.push((
            format!("The row of `{name}` is of version {version}, and the pin is {pin}."),
            MEND.to_owned(),
        ));
    }
    faults.extend(released(name, version, address, kind));
    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    let digest = sha256.len() == 64 && sha256.chars().all(hex);
    if !sha256.is_empty() && !digest {
        faults.push((
            format!("The `sha256` of `{name}` is not 64 hexadecimal digits in small letters."),
            "Give the archive's SHA-256 as `sha256sum` prints it, with no prefix.".to_owned(),
        ));
    }
    if programs(row).is_none_or(|programs| programs.is_empty()) {
        faults.push((
            format!("The row of `{name}` does not state `programs` as a list of one or more files' names."),
            "Set `programs` to the name of each program to take out of the archive, such as `programs = [\"uv\", \"uvx\"]`.".to_owned(),
        ));
    }
    faults
}

/// Returns what is wrong with where the row of `name` says its archive is:
/// its `address`, against its `version` and its `kind`. A value that the row
/// does not state is empty, and is not judged again here.
fn released(name: &str, version: &str, address: &str, kind: &str) -> Vec<(String, String)> {
    let mut faults = Vec::new();
    if !address.is_empty() && !version.is_empty() && !address.contains(version) {
        faults.push((
            format!("The address of `{name}` does not hold the row's version, {version}, so it may name another release."),
            MEND.to_owned(),
        ));
    }
    if !address.is_empty() && !address.starts_with("https://") {
        faults.push((
            format!("The address of `{name}` does not open with `https://`."),
            "Give the address of the archive in the tool's release, over HTTPS.".to_owned(),
        ));
    }
    if !kind.is_empty() && !KINDS.contains(&kind) {
        faults.push((
            format!("The `kind` of `{name}` is `{kind}`, which the workflow does not unpack."),
            format!("Set `kind` to one of {}.", quoted(&KINDS)),
        ));
    } else if !kind.is_empty() && !address.is_empty() && !address.ends_with(&format!(".{kind}")) {
        faults.push((
            format!("The address of `{name}` does not end with `.{kind}`, the row's `kind`."),
            "Set `kind` to what the archive is, or give the address of an archive of that kind."
                .to_owned(),
        ));
    }
    faults
}

/// The programs that a row names, or `None` when `programs` is not a list of
/// names that each read as one file's name.
fn programs<'t>(row: &'t DeTable<'_>) -> Option<Vec<&'t str>> {
    let DeValue::Array(list) = row.get("programs")?.get_ref() else {
        return None;
    };
    list.iter()
        .map(|item| match item.get_ref() {
            DeValue::String(name)
                if !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || ['-', '_', '.'].contains(&c)) =>
            {
                Some(name.as_ref())
            }
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => None,
        })
        .collect()
}

/// The table at `key` of `table`, if it is one.
fn table<'t>(table: &'t DeTable<'t>, key: &str) -> Option<&'t DeTable<'t>> {
    match table.get(key).map(Spanned::get_ref) {
        Some(DeValue::Table(inner)) => Some(inner),
        Some(_) | None => None,
    }
}

/// The string at `key` of `table`, if it is one.
fn text<'t>(table: &'t DeTable<'_>, key: &str) -> Option<&'t str> {
    match table.get(key).map(Spanned::get_ref) {
        Some(DeValue::String(value)) => Some(value.as_ref()),
        Some(_) | None => None,
    }
}

#[cfg(test)]
mod tests {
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
        let moved =
            fetcher_with(0, "version = \"1.2.4\"").replace("/1.2.3/", "/1.2.4/") + &packer();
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

    /// The one finding of a manifest in which the key at `index` of the row
    /// of `fetcher` is `key`: its message, once its place, line 9, is held.
    fn fault(index: usize, key: &str) -> String {
        let lines = found(&(fetcher_with(index, key) + &packer()));
        assert_eq!(lines.len(), 1, "{key}: {lines:?}");
        let (place, rest) = lines[0].split_at("[PIN-001] tools/xtask/Cargo.toml:9: ".len());
        assert_eq!(place, "[PIN-001] tools/xtask/Cargo.toml:9: ", "{key}");
        rest.split(" — fix: ").next().unwrap_or_default().to_owned()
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
    /// - each is the one finding that the checksum is not 64 hexadecimal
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
                fault(2, &format!("sha256 = \"{digits}\"")),
                "The `sha256` of `fetcher` is not 64 hexadecimal digits in small letters.",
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
    /// - each is one finding, which names what the address or the kind is
    ///   not.
    #[test]
    fn an_archive_is_at_an_https_address_that_ends_with_a_kind_the_workflow_unpacks() {
        assert_eq!(
            fault(
                1,
                &format!("address = \"{}\"", ADDRESS.replace("https", "http"))
            ),
            "The address of `fetcher` does not open with `https://`."
        );
        assert_eq!(
            fault(3, "kind = \"tar.xz\""),
            "The `kind` of `fetcher` is `tar.xz`, which the workflow does not unpack."
        );
        assert_eq!(
            fault(3, "kind = \"zip\""),
            "The address of `fetcher` does not end with `.zip`, the row's `kind`."
        );
        for address in [
            format!("{ADDRESS}.sig"),
            ADDRESS.replace("-linux.tar.gz", "-linuxtar.gz"),
        ] {
            assert_eq!(
                fault(1, &format!("address = \"{address}\"")),
                "The address of `fetcher` does not end with `.tar.gz`, the row's `kind`.",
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
    /// - each is the one finding that `programs` is not a list of one or
    ///   more files' names.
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
                fault(4, programs),
                "The row of `fetcher` does not state `programs` as a list of one or more files' names.",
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
    /// - each is one finding, which names the key.
    #[test]
    fn a_key_that_a_row_does_not_state_as_a_string_is_found_by_its_name() {
        for (index, key, name) in [
            (0, "# no version", "version"),
            (1, "address = 1", "address"),
            (2, "# no sha256", "sha256"),
            (3, "kind = [\"zip\"]", "kind"),
        ] {
            assert_eq!(
                fault(index, key),
                format!("The row of `fetcher` states no `{name}` as a string."),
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
}
