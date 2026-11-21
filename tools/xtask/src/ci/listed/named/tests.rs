// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Answered, Held, answered};
use crate::ci::listed::{Gone, Lost};
use crate::known::branch::Trailer;

/// A file of the tool that the base holds.
const FILE: &str = "tools/xtask/src/ci/plan/tests.rs";

/// A test of the tool that the change's list does not hold.
fn lost(binary: &str, name: &str) -> Lost {
    Lost {
        binary: binary.to_owned(),
        name: name.to_owned(),
        folder: "tools/xtask".to_owned(),
        how: Gone::Removed,
    }
}

/// A `Test-Change` trailer with this value.
fn trailer(value: &str) -> Trailer {
    Trailer {
        key: "Test-Change".to_owned(),
        value: value.to_owned(),
    }
}

/// What the base holds: the tests that it runs, each by its crate's folder
/// and its whole name, and the files that the trailers name and it holds.
fn held(ran: &[(&str, &str)], files: &[&str]) -> Held {
    Held {
        ran: ran
            .iter()
            .map(|(folder, whole)| ((*folder).to_owned(), (*whole).to_owned()))
            .collect(),
        files: files.iter().map(|file| (*file).to_owned()).collect(),
    }
}

/// A trailer names a lost test by a file of the base in its crate and an
/// end of its whole name, from a `::` on.
///
/// Scenario: the tool's test `ci::plan::tests::a_job_is_due`, of the binary
/// `xtask`, is lost. The base runs it, another test of the tool, and a test
/// of the same name in another crate. In turn one trailer is read, with a
/// file of the base in the tool's folder: the function's name alone; its
/// name from its last `mod`; its whole name, the binary first; an end
/// inside a word; another test's name; a value with no `::`; the same
/// value under the key `Known-Finding`; and under `test-change`, in small
/// letters.
///
/// Expected behavior:
/// - the first three admit it, and so does the key in small letters: the
///   same name in another crate is no second test that ends so;
/// - none of the others names it.
#[test]
fn a_trailer_names_a_lost_test_by_a_file_of_its_crate_and_an_end_of_its_whole_name() {
    let gone = lost("xtask", "ci::plan::tests::a_job_is_due");
    let base = held(
        &[
            ("tools/xtask", "xtask::ci::plan::tests::a_job_is_due"),
            ("tools/xtask", "xtask::ci::plan::tests::a_job_is_never_due"),
            ("crates/formats", "importa-formats::tests::a_job_is_due"),
        ],
        &[FILE],
    );
    for (key, value, expected) in [
        ("Test-Change", "a_job_is_due", Answered::Admitted),
        ("Test-Change", "tests::a_job_is_due", Answered::Admitted),
        (
            "Test-Change",
            "xtask::ci::plan::tests::a_job_is_due",
            Answered::Admitted,
        ),
        ("Test-Change", "job_is_due", Answered::Unnamed),
        ("Test-Change", "a_job_is_never_due", Answered::Unnamed),
        ("Known-Finding", "a_job_is_due", Answered::Unnamed),
        ("test-change", "a_job_is_due", Answered::Admitted),
    ] {
        let one = Trailer {
            key: key.to_owned(),
            value: format!("{FILE}::{value} the plan changed"),
        };

        assert_eq!(answered(&[one], &gone, &base), expected, "{key}: {value}");
    }
    assert_eq!(
        answered(
            &[trailer(&format!("{FILE} a_job_is_due the plan changed"))],
            &gone,
            &base
        ),
        Answered::Unnamed
    );
}

/// A trailer whose end of a name more than one test of the crate ends with
/// names none of them, and one that tells them apart admits.
///
/// Scenario: the base runs three tests of the tool whose names end
/// `same_name`: two of the binary `xtask`, under `first::tests` and
/// `second::tests`, and one of the binary `xtask::verify`, under `planted`.
/// The first is lost, then the third. In turn the trailers give: the
/// function's name; `tests::same_name`; `first::tests::same_name`; the
/// function's name and, beside it, `first::tests::same_name`; the
/// function's name under the key `Known-Finding`; and, for the third,
/// `verify::planted::same_name`, an end that holds a part of its binary.
///
/// Expected behavior:
/// - the function's name is shared by 3 tests, and names none;
/// - under another key it is no trailer for a test at all;
/// - `tests::same_name` is shared by 2, and names none;
/// - `first::tests::same_name` ends the first alone, and admits it, beside
///   a trailer that is shared too;
/// - the end that holds the binary's own name admits the third.
#[test]
fn a_trailer_whose_end_more_than_one_test_of_the_crate_ends_with_names_none() {
    let first = lost("xtask", "first::tests::same_name");
    let third = lost("xtask::verify", "planted::same_name");
    let base = held(
        &[
            ("tools/xtask", "xtask::first::tests::same_name"),
            ("tools/xtask", "xtask::second::tests::same_name"),
            ("tools/xtask", "xtask::verify::planted::same_name"),
        ],
        &[FILE],
    );
    let gives = |end: &str| trailer(&format!("{FILE}::{end} it went"));
    let shared = |given: &str, ends: usize| Answered::Shared {
        given: given.to_owned(),
        ends,
    };

    assert_eq!(
        answered(&[gives("same_name")], &first, &base),
        shared("same_name", 3)
    );
    assert_eq!(
        answered(&[gives("tests::same_name")], &first, &base),
        shared("tests::same_name", 2)
    );
    assert_eq!(
        answered(&[gives("first::tests::same_name")], &first, &base),
        Answered::Admitted
    );
    assert_eq!(
        answered(
            &[gives("same_name"), gives("first::tests::same_name")],
            &first,
            &base
        ),
        Answered::Admitted
    );
    let another_key = Trailer {
        key: "Known-Finding".to_owned(),
        value: format!("{FILE}::same_name it went"),
    };
    assert_eq!(answered(&[another_key], &first, &base), Answered::Unnamed);
    assert_eq!(
        answered(&[gives("verify::planted::same_name")], &third, &base),
        Answered::Admitted
    );
}

/// Two tests of one crate with one whole name count as one, since no end
/// tells them apart.
///
/// Scenario: the base runs a test `it::works` in the tool's binary `xtask`
/// and a test `works` in its binary `xtask::it`: one whole name,
/// `xtask::it::works`, twice. The second is lost, and one trailer gives
/// `it::works`.
///
/// Expected behavior:
/// - the trailer admits it.
#[test]
fn two_tests_of_one_crate_with_one_whole_name_count_as_one() {
    let twin = lost("xtask::it", "works");
    let base = held(
        &[
            ("tools/xtask", "xtask::it::works"),
            ("tools/xtask", "xtask::it::works"),
        ],
        &[FILE],
    );

    assert_eq!(
        answered(
            &[trailer(&format!("{FILE}::it::works it went"))],
            &twin,
            &base
        ),
        Answered::Admitted
    );
}

/// A path that is no file of the base under the test's crate admits
/// nothing.
///
/// Scenario: the tool's test `ci::plan::tests::a_job_is_due` is lost, and
/// the base holds three of the files that trailers name: one of the tool,
/// one of another crate, and one of a folder whose name opens as the
/// tool's does. In turn one trailer names the test alone with a reason, by:
/// a path of the tool that the base does not hold; the file of the other
/// crate; the file of the folder that opens as the tool's; and the file of
/// the tool. Then a test of a crate at the root is lost, with a trailer by
/// a file of the base.
///
/// Expected behavior:
/// - each of the first three is that path, as no file of the base under
///   the crate;
/// - the file of the tool admits;
/// - any file of the base is under the crate at the root, and admits.
#[test]
fn a_path_that_is_no_file_of_the_base_under_the_test_s_crate_admits_nothing() {
    let gone = lost("xtask", "ci::plan::tests::a_job_is_due");
    let other = "crates/formats/src/lib.rs";
    let beside = "tools/xtask-more/src/lib.rs";
    let base = held(
        &[
            ("tools/xtask", "xtask::ci::plan::tests::a_job_is_due"),
            ("", "probe::tests::holds"),
        ],
        &[FILE, other, beside, "src/lib.rs"],
    );
    let by = |path: &str| trailer(&format!("{path}::a_job_is_due it went"));

    for path in ["tools/xtask/src/gone.rs", other, beside] {
        assert_eq!(
            answered(&[by(path)], &gone, &base),
            Answered::NoFile(path.to_owned()),
            "{path}"
        );
    }
    assert_eq!(answered(&[by(FILE)], &gone, &base), Answered::Admitted);
    let at_the_root = Lost {
        folder: String::new(),
        ..lost("probe", "tests::holds")
    };
    assert_eq!(
        answered(&[trailer("src/lib.rs::holds it went")], &at_the_root, &base),
        Answered::Admitted
    );
}

/// Of several trailers for one test, the one that admits decides, then the
/// one with no reason, then the one whose path is no file, then the shared
/// one.
///
/// Scenario: the base runs the tool's tests `first::tests::same_name` and
/// `second::tests::same_name`, and the first is lost. The trailers are, in
/// turn: one that names it alone and stops; the same with the place that a
/// fix leaves for the reason; that one beside one that gives a reason after
/// two spaces; a shared one beside one by a path that is no file; and none.
///
/// Expected behavior:
/// - a name with nothing after it, or with `<reason>` alone, gives no
///   reason;
/// - beside it, the one with a reason admits;
/// - of a shared one and one with no file, the path is what is said;
/// - no trailer names nothing.
#[test]
fn of_several_trailers_for_one_test_the_one_that_admits_decides() {
    let first = lost("xtask", "first::tests::same_name");
    let base = held(
        &[
            ("tools/xtask", "xtask::first::tests::same_name"),
            ("tools/xtask", "xtask::second::tests::same_name"),
        ],
        &[FILE],
    );
    let alone = format!("{FILE}::first::tests::same_name");
    let stopped = trailer(&alone);
    let placeholder = trailer(&format!("{alone} <reason>"));
    let reasoned = trailer(&format!("{alone}  the plan gained a job"));
    let shared = trailer(&format!("{FILE}::same_name it went"));
    let nowhere = trailer("tools/xtask/src/gone.rs::first::tests::same_name it went");

    assert_eq!(
        answered(std::slice::from_ref(&stopped), &first, &base),
        Answered::NoReason
    );
    assert_eq!(answered(&[placeholder], &first, &base), Answered::NoReason);
    assert_eq!(
        answered(&[stopped, reasoned], &first, &base),
        Answered::Admitted
    );
    assert_eq!(
        answered(&[shared, nowhere], &first, &base),
        Answered::NoFile("tools/xtask/src/gone.rs".to_owned())
    );
    assert_eq!(answered(&[], &first, &base), Answered::Unnamed);
}
