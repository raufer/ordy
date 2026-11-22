// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{File, Files, Node, agree, oldest_node};

/// A `package.json` that names perch at 1.2.3, on line 3.
const PACKAGE: &str = "{\n  \"dependencies\": {\n    \"@lakeday/perch\": \"1.2.3\"\n  }\n}\n";

/// A lock that holds perch at 1.2.3, on line 3, the parser pack at 4.5.6,
/// on line 9, and one more package, on line 13, each with its integrity;
/// perch's own entry says that it runs on Node 22 or a later one.
const LOCK: &str = "{\n  \"packages\": {\n    \"node_modules/@lakeday/perch\": {\n      \"version\": \"1.2.3\",\n      \"integrity\": \"sha512-AAAA\",\n      \"engines\": { \"node\": \">=22\" }\n    },\n    \"\": { \"name\": \"stand-in\" },\n    \"node_modules/@xberg-io/tree-sitter-language-pack\": {\n      \"version\": \"4.5.6\",\n      \"integrity\": \"sha512-BBBB\"\n    },\n    \"node_modules/yaml\": {\n      \"version\": \"2.0.0\",\n      \"integrity\": \"sha512-CCCC\"\n    }\n  }\n}\n";

/// A parsers' manifest of the pack at 4.5.6, on line 2, with one platform,
/// on line 4, whose bundle is fixed by a SHA-256 that holds the first and
/// the last of each range of digits.
const PARSERS: &str = "{\n  \"version\": \"4.5.6\",\n  \"platforms\": {\n    \"linux-x86_64\": {\n      \"sha256\": \"09af09af09af09af09af09af09af09af09af09af09af09af09af09af09af09af\"\n    }\n  }\n}\n";

/// The three files, with these texts.
fn files(package: &str, lock: &str, parsers: &str) -> Files {
    let file = |name: &str, text: &str| File {
        path: format!("tools/xtask/perch/{name}"),
        text: text.to_owned(),
    };
    Files {
        package: file("package.json", package),
        lock: file("package-lock.json", lock),
        parsers: file("parsers.json", parsers),
    }
}

/// Holds that every finding of `agree` for a pin of 1.2.3 is `PIN-001`, and
/// returns each as its file's name, its line and its message.
fn assert_pin_findings(package: &str, lock: &str, parsers: &str) -> Vec<(String, u32, String)> {
    agree("1.2.3", &files(package, lock, parsers))
        .into_iter()
        .map(|finding| {
            assert_eq!(finding.lint, "PIN-001");
            let name = finding.path.trim_start_matches("tools/xtask/perch/");
            (name.to_owned(), finding.line, finding.message)
        })
        .collect()
}

/// A pin whose four parts agree gives no finding.
///
/// Scenario: the pin is 1.2.3; `package.json` names perch at 1.2.3; the
/// lock holds perch at 1.2.3 and the parser pack at 4.5.6, each package
/// with its integrity; and the parsers' manifest is of 4.5.6, its one
/// platform fixed by a SHA-256.
///
/// Expected behavior:
/// - every finding is `PIN-001`;
/// - nothing is found.
#[test]
fn a_pin_whose_four_parts_agree_gives_no_finding() {
    assert_eq!(assert_pin_findings(PACKAGE, LOCK, PARSERS), []);
}

/// A part that names another version than the pin is a finding at its line.
///
/// Scenario: the members are three files changed one at a time against a
/// pin of 1.2.3: `package.json` names perch at `^1.2.3`, a range; the lock
/// holds perch at 1.2.4; and the parsers' manifest is of 4.5.7, where the
/// lock holds the pack at 4.5.6.
///
/// Expected behavior:
/// - every finding is `PIN-001`;
/// - the first gives one finding, at line 3 of `package.json`, that the
///   file names perch at `^1.2.3` and the pin is 1.2.3;
/// - the second gives one, at line 3 of the lock, that the lock holds perch
///   at 1.2.4 and the pin is 1.2.3;
/// - the third gives one, at line 2 of the manifest, that it is of 4.5.7
///   and the lock holds the pack at 4.5.6.
#[test]
fn a_part_that_names_another_version_than_the_pin_is_a_finding_at_its_line() {
    assert_eq!(
        assert_pin_findings(&PACKAGE.replace("\"1.2.3\"", "\"^1.2.3\""), LOCK, PARSERS),
        [(
            "package.json".to_owned(),
            3,
            "The file names `@lakeday/perch` at ^1.2.3, and the pin is 1.2.3.".to_owned()
        )]
    );
    assert_eq!(
        assert_pin_findings(PACKAGE, &LOCK.replace("\"1.2.3\"", "\"1.2.4\""), PARSERS),
        [(
            "package-lock.json".to_owned(),
            3,
            "The lock holds `@lakeday/perch` at 1.2.4, and the pin is 1.2.3.".to_owned()
        )]
    );
    assert_eq!(
        assert_pin_findings(PACKAGE, LOCK, &PARSERS.replace("4.5.6", "4.5.7")),
        [(
            "parsers.json".to_owned(),
            2,
            "The parsers' manifest is of version 4.5.7, and the lock holds `@xberg-io/tree-sitter-language-pack` at 4.5.6.".to_owned()
        )]
    );
}

/// A package or a bundle that nothing fixes is a finding at its line.
///
/// Scenario: the members are four files changed one at a time: the lock's
/// last package, on line 13, loses its integrity; the same package's
/// integrity is a SHA-1; the manifest's one platform, on line 4, states a
/// SHA-256 of 63 digits; and the same digest holds a capital letter.
///
/// Expected behavior:
/// - every finding is `PIN-001`;
/// - each of the two locks gives one finding at line 13 of the lock, that
///   the lock fixes `node_modules/yaml` by no SHA-512 integrity;
/// - each of the two manifests gives one at line 4 of the manifest, that
///   it fixes the bundle of `linux-x86_64` by no SHA-256 of 64 digits.
#[test]
fn a_package_or_a_bundle_that_nothing_fixes_is_a_finding_at_its_line() {
    let unfixed = (
        "package-lock.json".to_owned(),
        13,
        "The lock fixes `node_modules/yaml` by no SHA-512 integrity.".to_owned(),
    );
    let loose = (
        "parsers.json".to_owned(),
        4,
        "The parsers' manifest fixes the bundle of `linux-x86_64` by no SHA-256 of 64 hexadecimal digits in small letters.".to_owned(),
    );
    let without = LOCK.replace(",\n      \"integrity\": \"sha512-CCCC\"", "");
    let weak = LOCK.replace("sha512-CCCC", "sha1-CCCC");
    let short = PARSERS.replace("09af09af09af09af", "09af09af09af09a");
    let capital = PARSERS.replace("09af09af09af09af", "09AF09af09af09af");
    assert_ne!(without, LOCK);
    assert_ne!(short, PARSERS);

    for (lock, parsers, expected) in [
        (without.as_str(), PARSERS, &unfixed),
        (weak.as_str(), PARSERS, &unfixed),
        (LOCK, short.as_str(), &loose),
        (LOCK, capital.as_str(), &loose),
    ] {
        let found = assert_pin_findings(PACKAGE, lock, parsers);

        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found.first(), Some(expected));
    }
}

/// A file that is no JSON, and a manifest with no platform, are findings.
///
/// Scenario: the lock is cut to its first line, the other two files whole;
/// then the parsers' manifest states an empty `platforms`, on line 3.
///
/// Expected behavior:
/// - every finding is `PIN-001`;
/// - the cut lock gives one finding, at line 1 of the lock, that the file
///   cannot be read since it is not JSON, in the one clause of the tool's
///   reader of JSON, and nothing is found in the other two;
/// - the manifest with no platform gives one, at line 3 of the manifest,
///   that it states no platform.
#[test]
fn a_file_that_is_no_json_and_a_manifest_with_no_platform_are_findings() {
    assert_eq!(
        assert_pin_findings(PACKAGE, "{\n", PARSERS),
        [(
            "package-lock.json".to_owned(),
            1,
            "The file cannot be read: it is not JSON (EOF while parsing an object at line 2 column 0).".to_owned()
        )]
    );
    assert_eq!(
        assert_pin_findings(
            PACKAGE,
            LOCK,
            "{\n  \"version\": \"4.5.6\",\n  \"platforms\": {}\n}\n"
        ),
        [(
            "parsers.json".to_owned(),
            3,
            "The parsers' manifest states no platform.".to_owned()
        )]
    );
}

/// The oldest Node is the number after `>=` in the lock's entry of perch.
///
/// Scenario: the members are five ranges that a lock may state for perch:
/// `>=22`, as the stand-in lock has it; `>= 22`, with a space, as the
/// parser pack writes its own; `>=22.3.0`; `^22`, another form; and no
/// `engines` at all.
///
/// Expected behavior:
/// - each of the first three says Node 22 or a later one;
/// - `^22` is a range that is not read, given back as stated;
/// - a lock with no `engines` states nothing.
#[test]
fn the_oldest_node_is_the_number_after_the_sign_in_the_lock_s_entry_of_perch() {
    let with = |range: &str| LOCK.replace("\">=22\"", &format!("\"{range}\""));
    let without = LOCK.replace(",\n      \"engines\": { \"node\": \">=22\" }", "");
    assert_ne!(without, LOCK);

    assert_eq!(oldest_node(LOCK), Node::From(22));
    assert_eq!(oldest_node(&with(">= 22")), Node::From(22));
    assert_eq!(oldest_node(&with(">=22.3.0")), Node::From(22));
    assert_eq!(oldest_node(&with("^22")), Node::Unread("^22".to_owned()));
    assert_eq!(oldest_node(&without), Node::Unstated);
}

/// The digest of the three files changes with each of them.
///
/// Scenario: the digest is taken of the three stand-in files, and then
/// with one more character at the end of each file in turn.
///
/// Expected behavior:
/// - the four digests differ from one another.
#[test]
fn the_digest_of_the_three_files_changes_with_each_of_them() {
    let whole = files(PACKAGE, LOCK, PARSERS).digest();
    let package = files(&format!("{PACKAGE} "), LOCK, PARSERS).digest();
    let lock = files(PACKAGE, &format!("{LOCK} "), PARSERS).digest();
    let parsers = files(PACKAGE, LOCK, &format!("{PARSERS} ")).digest();

    for (left, right) in [
        (&whole, &package),
        (&whole, &lock),
        (&whole, &parsers),
        (&package, &lock),
        (&package, &parsers),
        (&lock, &parsers),
    ] {
        assert_ne!(left, right);
    }
}
