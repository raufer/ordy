// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Lines, Omitted, Pin, hexadecimal, inside, read};

/// Where the pin under test lies.
const PATH: &str = "upstream/grimp/PIN.toml";

/// A commit and a SHA-256 that read: 40 and 64 characters of hexadecimal.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const SHA256: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// A pin's text with these three values, and `rest` after them.
fn pin(repository: &str, tag: &str, commit: &str, rest: &str) -> String {
    format!("repository = {repository}\ntag = {tag}\ncommit = {commit}\n{rest}")
}

/// A pin that reads, with `rest` after its three values.
fn whole(rest: &str) -> String {
    pin(
        "\"https://example.org/grimp\"",
        "\"v1.0\"",
        &format!("\"{COMMIT}\""),
        rest,
    )
}

/// Each finding that a pin with faults gives, as it prints.
fn faults(text: &str) -> Vec<String> {
    read(PATH, text)
        .expect_err("the pin has a fault")
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// The fix for a text of the pin that does not read.
fn give(key: &str, what: &str) -> String {
    format!("Give `{key}` {what}, as a text.")
}

const REPOSITORY: &str = "the `https://` address of the upstream repository";
const TAG: &str = "the name of the release's tag";
const FULL_COMMIT: &str =
    "the full commit that the tag names, 40 characters of `0` to `9` and `a` to `f`";
const FILE_PATH: &str = "the file's path upstream, from the repository's root";
const FILE_SHA: &str =
    "the file's SHA-256 at the commit, 64 characters of `0` to `9` and `a` to `f`";
const BYTES: &str = "Give `bytes` the file's size at the commit, as a whole number above 0.";

/// A pin states the repository, the tag and the commit, and each file it
/// leaves out.
///
/// Scenario: a pin with its three values and, from line 5, two files left
/// out, the second with its size written with an underscore.
///
/// Expected behavior:
/// - the three values are read as written, each with its line;
/// - each file left out carries its path, its bytes, its SHA-256 and the
///   line of its entry.
#[test]
fn a_pin_states_what_the_copy_is_taken_at_and_each_file_it_leaves_out() {
    let text = whole(&format!(
        "\n[[omitted]]\npath = \"tests/assets/large.json\"\nbytes = 7\nsha256 = \"{SHA256}\"\n\n[[omitted]]\npath = \"tests/data.bin\"\nbytes = 6_851_706\nsha256 = \"{SHA256}\"\n"
    ));

    let pin = read(PATH, &text).expect("the pin reads");

    assert_eq!(
        pin,
        Pin {
            repository: "https://example.org/grimp".to_owned(),
            tag: "v1.0".to_owned(),
            commit: COMMIT.to_owned(),
            omitted: vec![
                Omitted {
                    path: "tests/assets/large.json".to_owned(),
                    bytes: 7,
                    sha256: SHA256.to_owned(),
                    line: 5,
                },
                Omitted {
                    path: "tests/data.bin".to_owned(),
                    bytes: 6_851_706,
                    sha256: SHA256.to_owned(),
                    line: 10,
                },
            ],
            lines: Lines {
                repository: 1,
                tag: 2,
                commit: 3,
            },
        }
    );
}

/// Each of a pin's three values is found at its own line, in any order.
///
/// Scenario: a pin that opens with a comment, then states its `commit`, a
/// blank line, its `tag` and its `repository`.
///
/// Expected behavior:
/// - the pin reads;
/// - `commit` is at line 2, `tag` at line 4 and `repository` at line 5.
#[test]
fn each_of_a_pin_s_three_values_is_found_at_its_own_line() {
    let text = format!(
        "# A pin.\ncommit = \"{COMMIT}\"\n\ntag = \"v1.0\"\nrepository = \"https://example.org/grimp\"\n"
    );

    let pin = read(PATH, &text).expect("the pin reads");

    assert_eq!(
        pin.lines,
        Lines {
            repository: 5,
            tag: 4,
            commit: 2,
        }
    );
}

/// A pin that leaves no file out states its three values alone.
///
/// Scenario: a pin with its three values and no `omitted`.
///
/// Expected behavior:
/// - it reads, and leaves no file out.
#[test]
fn a_pin_that_leaves_no_file_out_states_its_three_values_alone() {
    let pin = read(PATH, &whole("")).expect("the pin reads");

    assert_eq!(pin.omitted, Vec::new());
    assert_eq!(pin.tag, "v1.0");
}

/// A pin that is not TOML is one finding at the faulty line.
///
/// Scenario: a pin whose second line opens a text and never closes it.
///
/// Expected behavior:
/// - one finding at line 2 of the pin, which says that it is not TOML that
///   can be read.
#[test]
fn a_pin_that_is_not_toml_is_one_finding_at_the_faulty_line() {
    let said = faults("repository = \"https://example.org/grimp\"\ntag = \"v1.0\n");

    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with(
            "[UPSTREAM-001] upstream/grimp/PIN.toml:2: The pin is not TOML that can be read: "
        ),
        "{said:?}"
    );
    assert!(
        said[0].ends_with(" — fix: Correct the TOML at this line."),
        "{said:?}"
    );
}

/// A key that a pin does not hold is a fault at its line.
///
/// Scenario: a pin that reads, with `branch = "main"` on its fourth line.
///
/// Expected behavior:
/// - one finding at line 4, which names the key and the four that a pin
///   holds.
#[test]
fn a_key_that_a_pin_does_not_hold_is_a_fault_at_its_line() {
    assert_eq!(
        faults(&whole("branch = \"main\"\n")),
        [
            "[UPSTREAM-001] upstream/grimp/PIN.toml:4: The pin has no key `branch`. — fix: Remove it, or spell it as one of `repository`, `tag`, `commit` and `omitted`."
        ]
    );
}

/// A pin that lacks one of its three values is a fault at its first line.
///
/// Scenario: three pins, each without one of `repository`, `tag` and
/// `commit`; then a pin that holds nothing.
///
/// Expected behavior:
/// - each of the three is one finding at line 1 that names the missing key
///   and says what to give it;
/// - the empty pin is three findings, one for each key.
#[test]
fn a_pin_that_lacks_one_of_its_three_values_is_a_fault() {
    let commit = format!("commit = \"{COMMIT}\"\n");
    let expected = |key: &str, what: &str| {
        format!(
            "[UPSTREAM-001] upstream/grimp/PIN.toml:1: The pin states no `{key}`. — fix: {}",
            give(key, what)
        )
    };

    assert_eq!(
        faults(&format!("tag = \"v1.0\"\n{commit}")),
        [expected("repository", REPOSITORY)]
    );
    assert_eq!(
        faults(&format!(
            "repository = \"https://example.org/grimp\"\n{commit}"
        )),
        [expected("tag", TAG)]
    );
    assert_eq!(
        faults("repository = \"https://example.org/grimp\"\ntag = \"v1.0\"\n"),
        [expected("commit", FULL_COMMIT)]
    );
    assert_eq!(
        faults(""),
        [
            expected("repository", REPOSITORY),
            expected("tag", TAG),
            expected("commit", FULL_COMMIT),
        ]
    );
}

/// Each of a pin's three values is held to what it is.
///
/// Scenario: pins that read but for one value: a repository over `http://`,
/// one that is `https://` and nothing more, one with a space, and one that
/// is a number; a tag that is empty, and one with a space; a commit of 39
/// characters, of 41, with a capital, and with a `g`.
///
/// Expected behavior:
/// - each is one finding at the line of its key, which says what the value
///   is not, and what to give it.
#[test]
fn each_of_a_pin_s_three_values_is_held_to_what_it_is() {
    let expected = |line: u32, key: &str, what: &str| {
        format!(
            "[UPSTREAM-001] upstream/grimp/PIN.toml:{line}: The pin states a `{key}` that is not {what}. — fix: {}",
            give(key, what)
        )
    };
    let commit = format!("\"{COMMIT}\"");
    for repository in [
        "\"http://example.org/grimp\"",
        "\"https://\"",
        "\"https://example.org/a b\"",
        "7",
    ] {
        assert_eq!(
            faults(&pin(repository, "\"v1.0\"", &commit, "")),
            [expected(1, "repository", REPOSITORY)],
            "{repository}"
        );
    }
    for tag in ["\"\"", "\"v1 0\""] {
        assert_eq!(
            faults(&pin("\"https://example.org/grimp\"", tag, &commit, "")),
            [expected(2, "tag", TAG)],
            "{tag}"
        );
    }
    let short = COMMIT.strip_prefix('0').expect("the commit opens with `0`");
    for commit in [
        short.to_owned(),
        format!("{COMMIT}0"),
        format!("A{short}"),
        format!("g{short}"),
    ] {
        assert_eq!(
            faults(&pin(
                "\"https://example.org/grimp\"",
                "\"v1.0\"",
                &format!("\"{commit}\""),
                ""
            )),
            [expected(3, "commit", FULL_COMMIT)],
            "{commit}"
        );
    }
}

/// What a pin leaves out is a list of files, each a table of three keys.
///
/// Scenario: a pin whose `omitted` is a text; one whose `omitted` holds a
/// number; and one whose file left out holds a key `size` beside its three.
///
/// Expected behavior:
/// - the first two are one finding each, at line 4, which says how a file
///   left out is written;
/// - the third is one finding at the line of `size`, which names the three
///   keys.
#[test]
fn what_a_pin_leaves_out_is_a_list_of_files_each_a_table_of_three_keys() {
    let written = "Write each file that the copy leaves out as `[[omitted]]`, with its `path`, its `bytes` and its `sha256`.";

    assert_eq!(
        faults(&whole("omitted = \"tests/a.json\"\n")),
        [format!(
            "[UPSTREAM-001] upstream/grimp/PIN.toml:4: The pin's `omitted` is not a list of files. — fix: {written}"
        )]
    );
    assert_eq!(
        faults(&whole("omitted = [1]\n")),
        [format!(
            "[UPSTREAM-001] upstream/grimp/PIN.toml:4: An entry of `omitted` is not a table. — fix: {written}"
        )]
    );
    assert_eq!(
        faults(&whole(&format!(
            "[[omitted]]\npath = \"tests/a.json\"\nbytes = 7\nsha256 = \"{SHA256}\"\nsize = 7\n"
        ))),
        [
            "[UPSTREAM-001] upstream/grimp/PIN.toml:8: A file that the pin leaves out has no key `size`. — fix: Remove it, or spell it as one of `path`, `bytes` and `sha256`."
        ]
    );
}

/// A file that a pin leaves out states its path, its bytes and its SHA-256.
///
/// Scenario: a pin that leaves out one file, from line 4, which lacks each of
/// its three keys in turn.
///
/// Expected behavior:
/// - each is one finding at the line of the entry, `[[omitted]]`, which
///   names the missing key and says what to give it.
#[test]
fn a_file_left_out_states_its_path_its_bytes_and_its_sha() {
    let (path, bytes, sha) = (
        "path = \"tests/a.json\"\n",
        "bytes = 7\n",
        format!("sha256 = \"{SHA256}\"\n"),
    );
    let owner = "A file that the pin leaves out";
    let said = |entry: String| faults(&whole(&format!("[[omitted]]\n{entry}")));

    assert_eq!(
        said(format!("{bytes}{sha}")),
        [format!(
            "[UPSTREAM-001] upstream/grimp/PIN.toml:4: {owner} states no `path`. — fix: {}",
            give("path", FILE_PATH)
        )]
    );
    assert_eq!(
        said(format!("{path}{bytes}")),
        [format!(
            "[UPSTREAM-001] upstream/grimp/PIN.toml:4: {owner} states no `sha256`. — fix: {}",
            give("sha256", FILE_SHA)
        )]
    );
    assert_eq!(
        said(format!("{path}{sha}")),
        [format!(
            "[UPSTREAM-001] upstream/grimp/PIN.toml:4: {owner} states no `bytes`. — fix: {BYTES}"
        )]
    );
}

/// Each value of a file left out is held to what it is.
///
/// Scenario: a pin that leaves out one file, from line 4, whose path is in
/// turn absolute, empty and one that climbs out of the copy; whose bytes are
/// 0, below 0, a text, and written in hexadecimal; and whose SHA-256 has 63
/// characters, and a capital.
///
/// Expected behavior:
/// - each is one finding at the line of its key, which says what the value
///   is not.
#[test]
fn each_value_of_a_file_left_out_is_held_to_what_it_is() {
    let owner = "A file that the pin leaves out";
    let said = |path: &str, bytes: &str, sha: &str| {
        faults(&whole(&format!(
            "[[omitted]]\npath = {path}\nbytes = {bytes}\nsha256 = \"{sha}\"\n"
        )))
    };
    for path in ["\"/tests/a.json\"", "\"\"", "\"tests/../../a.json\""] {
        assert_eq!(
            said(path, "7", SHA256),
            [format!(
                "[UPSTREAM-001] upstream/grimp/PIN.toml:5: {owner} states a `path` that is not {FILE_PATH}. — fix: {}",
                give("path", FILE_PATH)
            )],
            "{path}"
        );
    }
    for bytes in ["0", "-7", "\"7\"", "0x10"] {
        assert_eq!(
            said("\"tests/a.json\"", bytes, SHA256),
            [format!(
                "[UPSTREAM-001] upstream/grimp/PIN.toml:6: {owner} states `bytes` that are not a whole number above 0. — fix: {BYTES}"
            )],
            "{bytes}"
        );
    }
    let short = SHA256
        .strip_prefix('0')
        .expect("the SHA-256 opens with `0`");
    for sha in [short.to_owned(), format!("F{short}")] {
        assert_eq!(
            said("\"tests/a.json\"", "7", &sha),
            [format!(
                "[UPSTREAM-001] upstream/grimp/PIN.toml:7: {owner} states a `sha256` that is not {FILE_SHA}. — fix: {}",
                give("sha256", FILE_SHA)
            )],
            "{sha}"
        );
    }
}

/// Lowercase hexadecimal is `0` to `9` and `a` to `f`, at the length asked.
///
/// Scenario: each end of the two ranges, alone; the character before and the
/// character after each range; a capital; and a text of another length.
///
/// Expected behavior:
/// - `0`, `9`, `a` and `f` are hexadecimal;
/// - `/` and `:`, which stand around the digits, and `` ` `` and `g`, which
///   stand around the letters, are not, and neither are `A` and `F`;
/// - a text is refused at any length but the one asked, the empty text
///   among them.
#[test]
fn lowercase_hexadecimal_is_the_digits_and_a_to_f_at_the_length_asked() {
    for inside in ["0", "9", "a", "f"] {
        assert!(hexadecimal(inside, 1), "{inside}");
    }
    for outside in ["/", ":", "`", "g", "A", "F"] {
        assert!(!hexadecimal(outside, 1), "{outside}");
    }
    assert!(hexadecimal("09af", 4));
    assert!(!hexadecimal("09af", 3));
    assert!(!hexadecimal("09af", 5));
    assert!(!hexadecimal("", 1));
}

/// A path stays inside the folder it is read from.
///
/// Scenario: a file's name, and a path of three parts; then the empty path,
/// an absolute one, one that ends with `/`, one with an empty part, one that
/// climbs at its start and one in its middle, one that opens with `.`, and
/// one written with `\`.
///
/// Expected behavior:
/// - the first two stay inside;
/// - none of the others does.
#[test]
fn a_path_stays_inside_the_folder_it_is_read_from() {
    for path in ["a.json", "tests/assets/a.json", "tests/.hidden.ini"] {
        assert!(inside(path), "{path}");
    }
    for path in [
        "",
        "/a.json",
        "tests/",
        "tests//a.json",
        "../a.json",
        "tests/../a.json",
        "./a.json",
        "tests\\a.json",
    ] {
        assert!(!inside(path), "{path}");
    }
}
