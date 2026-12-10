// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of `release`, and the version that a release takes.

use super::{Ask, parse, version};
use crate::changelog::release::entry::{Change, Entry};
use crate::changelog::release::version::Version;

/// Returns `line` as the words after `cargo xtask release`.
fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_owned).collect()
}

/// Returns what a release of 21 November 2026 asks, with no option.
fn ask() -> Ask {
    Ask {
        day: "2026-11-21".to_owned(),
        minor: false,
        empty: false,
        alpha: false,
    }
}

/// Returns what a release of 21 November 2026 asks with `--minor`.
fn minor() -> Ask {
    Ask {
        minor: true,
        ..ask()
    }
}

/// Returns what a release of 21 November 2026 asks with `--empty`.
fn empty() -> Ask {
    Ask {
        empty: true,
        ..ask()
    }
}

/// Returns what a release of 21 November 2026 asks with `--alpha`.
fn alpha() -> Ask {
    Ask {
        alpha: true,
        ..ask()
    }
}

/// Returns the alpha `number` of the version `0.minor.patch`.
const fn alpha_of(minor: u64, patch: u64, number: u64) -> Version {
    Version {
        alpha: Some(number),
        ..at(minor, patch)
    }
}

/// Returns the version `0.minor.patch`.
const fn at(minor: u64, patch: u64) -> Version {
    Version {
        major: 0,
        minor,
        patch,
        alpha: None,
    }
}

/// Returns a program at `version`, which the root's manifest states.
const fn program(version: Version) -> (Version, &'static str) {
    (version, "Cargo.toml")
}

/// Returns the entry of `version`, of 1 November 2026, with no change.
fn entry(version: Version) -> Entry {
    Entry {
        version,
        day: "2026-11-01".to_owned(),
        changes: Vec::new(),
    }
}

/// Returns a change named `name`, which breaks.
fn breaking(name: &str) -> Change {
    Change {
        breaks: true,
        ..change(name)
    }
}

/// Returns a change named `name`, which does not break.
fn change(name: &str) -> Change {
    Change {
        name: name.to_owned(),
        kind: "changed".to_owned(),
        breaks: false,
        surfaces: vec!["output.v1".to_owned()],
        text: "Says something.".to_owned(),
    }
}

/// The line of `release` gives the day, and its three options in any order.
///
/// Scenario: five lines are read: `--day 2026-11-21`; `--minor --day 2026-11-21`; `--day 2026-11-21 --empty --minor`; `--alpha --day 2026-11-21`; and `--day 2026-11-21 --alpha --minor --empty`.
///
/// Expected behavior:
/// - the first asks for a release of 21 November 2026, neither a minor, nor empty, nor an alpha;
/// - the second asks for a minor of that day;
/// - the third asks for a minor of that day that gathers no file;
/// - the fourth asks for an alpha of that day;
/// - the fifth asks for an alpha of a minor of that day that gathers no file.
#[test]
fn the_line_of_release_gives_the_day_and_its_three_options_in_any_order() {
    assert_eq!(parse(&words("--day 2026-11-21")), Ok(ask()));
    assert_eq!(parse(&words("--minor --day 2026-11-21")), Ok(minor()));
    assert_eq!(
        parse(&words("--day 2026-11-21 --empty --minor")),
        Ok(Ask {
            empty: true,
            ..minor()
        })
    );
    assert_eq!(parse(&words("--alpha --day 2026-11-21")), Ok(alpha()));
    assert_eq!(
        parse(&words("--day 2026-11-21 --alpha --minor --empty")),
        Ok(Ask {
            minor: true,
            empty: true,
            ..alpha()
        })
    );
}

/// A line of `release` that cannot be read is refused with the command's own usage.
///
/// Scenario: eight lines are read: `--minor`, with no day; `--day`, with nothing after it; `--day 2026-02-30`, which names no day; `--day 2026-11-21 --patch`; and each option given twice, `--day 2026-11-21 --day 2026-11-22`, `--day 2026-11-21 --minor --minor`, `--empty --day 2026-11-21 --empty` and `--alpha --alpha --day 2026-11-21`.
///
/// Expected behavior:
/// - each is refused as a failure of `xtask`, with the message written out here for it;
/// - an option given twice is refused by its name, as in `` `--minor` is given twice. ``;
/// - the fix of each is the usage of `release`, whole: the command with `--day`, `--minor`, `--empty` and `--alpha`, what each asks, and that each is given once.
#[test]
fn a_line_of_release_that_cannot_be_read_is_refused_with_its_usage() {
    let usage = "Run `cargo xtask release --day YYYY-MM-DD [--minor] [--empty] [--alpha]`: `--day` gives the day of the release, `--minor` makes it the next minor whatever the waiting files ask, `--empty` makes a release that gathers no file, and `--alpha` makes it an alpha of the release that it would be. Each is given once.";
    let refusal = |line: &str| {
        parse(&words(line))
            .err()
            .map(|refused| (refused.tool, refused.message, refused.fix))
    };
    let with = |message: &str| Some(("xtask".to_owned(), message.to_owned(), usage.to_owned()));

    assert_eq!(refusal("--minor"), with("`release` is given no `--day`."));
    assert_eq!(refusal("--day"), with("`--day` is given no day."));
    assert_eq!(
        refusal("--day 2026-02-30"),
        with("`--day 2026-02-30` names no day of the form `YYYY-MM-DD`.")
    );
    assert_eq!(
        refusal("--day 2026-11-21 --patch"),
        with("`release` takes no argument `--patch`.")
    );
    assert_eq!(
        refusal("--day 2026-11-21 --day 2026-11-22"),
        with("`--day` is given twice.")
    );
    assert_eq!(
        refusal("--day 2026-11-21 --minor --minor"),
        with("`--minor` is given twice.")
    );
    assert_eq!(
        refusal("--empty --day 2026-11-21 --empty"),
        with("`--empty` is given twice.")
    );
    assert_eq!(
        refusal("--alpha --alpha --day 2026-11-21"),
        with("`--alpha` is given twice.")
    );
}

/// The first release carries the version that the program's manifest states, and `--minor` alone raises it.
///
/// Scenario: with no entry and the program at `0.1.0`, a release gathers one file that does not break; then one that breaks; then one that does not break, with `--minor`.
///
/// Expected behavior:
/// - the first is `0.1.0`, and so is the second: the first release is the manifest's version, whatever its files state;
/// - the third is `0.2.0`.
#[test]
fn the_first_release_carries_the_version_that_the_manifest_states() {
    let stated = program(at(1, 0));

    assert_eq!(version(&ask(), stated, &[], &[change("a")]), Ok(at(1, 0)));
    assert_eq!(version(&ask(), stated, &[], &[breaking("a")]), Ok(at(1, 0)));
    assert_eq!(version(&minor(), stated, &[], &[change("a")]), Ok(at(2, 0)));
}

/// A first release of a program whose manifest states an alpha is the release that the alpha leads to, and never the alpha itself.
///
/// Scenario: with no entry and the program at `0.1.0-alpha.3`, as a manifest may state it before any entry is gathered, a release gathers one file that does not break; then one that breaks.
///
/// Expected behavior:
/// - each is `0.1.0`: a release that `--alpha` does not ask for is no alpha.
#[test]
fn a_first_release_of_a_program_at_an_alpha_is_the_release_that_it_leads_to() {
    let stated = program(alpha_of(1, 0, 3));

    assert_eq!(version(&ask(), stated, &[], &[change("a")]), Ok(at(1, 0)));
    assert_eq!(version(&ask(), stated, &[], &[breaking("a")]), Ok(at(1, 0)));
}

/// After the first, a release is the next minor when a file breaks or `--minor` asks, and else the next patch, counted from the program's version.
///
/// Scenario: with the entry of `0.1.0` and the program at `0.1.0`, a release gathers two files of which neither breaks; then two of which the second breaks; then two of which neither breaks, with `--minor`. Then, with the program at `0.3.0`, ahead of the one entry, a release gathers one file that does not break.
///
/// Expected behavior:
/// - the first is `0.1.1`, the second `0.2.0` and the third `0.2.0`;
/// - the fourth is `0.3.1`: the number is counted from the program's version.
#[test]
fn a_later_release_is_the_next_minor_when_a_file_breaks_and_else_the_next_patch() {
    let stated = program(at(1, 0));
    let entries = [entry(at(1, 0))];
    let plain = [change("a"), change("b")];
    let one_breaks = [change("a"), breaking("b")];

    assert_eq!(version(&ask(), stated, &entries, &plain), Ok(at(1, 1)));
    assert_eq!(version(&ask(), stated, &entries, &one_breaks), Ok(at(2, 0)));
    assert_eq!(version(&minor(), stated, &entries, &plain), Ok(at(2, 0)));
    assert_eq!(
        version(&ask(), program(at(3, 0)), &entries, &[change("a")]),
        Ok(at(3, 1))
    );
}

/// An alpha is the first of the release that the command would make, or the one after the newest alpha of that release among the entries.
///
/// Scenario: with no entry and the program at `0.1.0`, an alpha gathers one file that does not break. With the entry of `0.1.0-alpha.1` and the program there, an alpha gathers one file that breaks. With the entries of `0.1.0` and of `0.2.0-alpha.1` and `0.2.0-alpha.2`, the program at the second alpha, an alpha gathers one file that does not break. With the entry of `0.1.0` and the program there, an alpha gathers one file that does not break, then one that breaks. With the entries of `0.1.0-alpha.1`, `0.1.0-alpha.2` and `0.1.0`, the program at `0.1.0`, an alpha gathers one file that does not break.
///
/// Expected behavior:
/// - the first is `0.1.0-alpha.1`: the first alpha of the release that the manifest states;
/// - the second is `0.1.0-alpha.2`: after an alpha of a minor, a break still leads to that minor;
/// - the third is `0.2.0-alpha.3`;
/// - the fourth is `0.1.1-alpha.1` and the fifth `0.2.0-alpha.1`: an alpha of the next patch, and of the next minor when a file breaks;
/// - the sixth is `0.1.1-alpha.1`: the alphas of another release are not counted.
#[test]
fn an_alpha_is_the_first_of_its_release_or_the_one_after_the_newest_alpha_of_it() {
    let one = [change("a")];
    let breaks = [breaking("a")];
    let alphas = [
        entry(at(1, 0)),
        entry(alpha_of(2, 0, 1)),
        entry(alpha_of(2, 0, 2)),
    ];
    let released = [
        entry(alpha_of(1, 0, 1)),
        entry(alpha_of(1, 0, 2)),
        entry(at(1, 0)),
    ];

    assert_eq!(
        version(&alpha(), program(at(1, 0)), &[], &one),
        Ok(alpha_of(1, 0, 1))
    );
    assert_eq!(
        version(
            &alpha(),
            program(alpha_of(1, 0, 1)),
            &[entry(alpha_of(1, 0, 1))],
            &breaks
        ),
        Ok(alpha_of(1, 0, 2))
    );
    assert_eq!(
        version(&alpha(), program(alpha_of(2, 0, 2)), &alphas, &one),
        Ok(alpha_of(2, 0, 3))
    );
    assert_eq!(
        version(&alpha(), program(at(1, 0)), &[entry(at(1, 0))], &one),
        Ok(alpha_of(1, 1, 1))
    );
    assert_eq!(
        version(&alpha(), program(at(1, 0)), &[entry(at(1, 0))], &breaks),
        Ok(alpha_of(2, 0, 1))
    );
    assert_eq!(
        version(&alpha(), program(at(1, 0)), &released, &one),
        Ok(alpha_of(1, 1, 1))
    );
}

/// The release after an alpha is the release that the alpha leads to, whether a file breaks or `--minor` asks; and an alpha below the newest entry is refused.
///
/// Scenario: with the entry of `0.1.0-alpha.2` and the program there, a release gathers one file that does not break; then one that breaks; then one that does not break, with `--minor`. Then, with the entries of `0.1.0-alpha.1` and `0.1.0` and the program at `0.1.0-alpha.1`, behind its newest entry, an alpha gathers one file that does not break.
///
/// Expected behavior:
/// - the first three are each `0.1.0`;
/// - the last is one `[release]` finding at `releases/0.1.0.toml`, which names the alpha that the release would be and the entry that it is not above.
#[test]
fn the_release_after_an_alpha_is_the_release_that_it_leads_to() {
    let stated = program(alpha_of(1, 0, 2));
    let entries = [entry(alpha_of(1, 0, 2))];

    assert_eq!(
        version(&ask(), stated, &entries, &[change("a")]),
        Ok(at(1, 0))
    );
    assert_eq!(
        version(&ask(), stated, &entries, &[breaking("a")]),
        Ok(at(1, 0))
    );
    assert_eq!(
        version(&minor(), stated, &entries, &[change("a")]),
        Ok(at(1, 0))
    );
    assert_eq!(
        refused(
            &alpha(),
            program(alpha_of(1, 0, 1)),
            &[entry(alpha_of(1, 0, 1)), entry(at(1, 0))],
            &[change("a")]
        ),
        Some("[release] releases/0.1.0.toml:1: The release would be `0.1.0-alpha.2`, and this entry holds `0.1.0`: a number is never used twice, and a release is numbered above the last. — fix: State `0.1.0`, the last version released, as the program's version in `Cargo.toml`; the release then takes the number after it.".to_owned())
    );
}

/// Returns the finding that refuses a release, as its line.
fn refused(
    ask: &Ask,
    stated: (Version, &str),
    entries: &[Entry],
    changes: &[Change],
) -> Option<String> {
    version(ask, stated, entries, changes)
        .err()
        .map(|finding| finding.to_string())
}

/// A release that gathers no file is asked for with `--empty`, and `--empty` refuses a file that waits.
///
/// Scenario: with the entry of `0.1.0` and the program at `0.1.0`, a release is asked for with no waiting file; then with none and `--empty`; then with two waiting files and `--empty`.
///
/// Expected behavior:
/// - the first is one `[release]` finding at `changes`, which says that no file waits, and whose fix names `--empty`;
/// - the second is `0.1.1`;
/// - the third is one `[release]` finding at the first file, which says that 2 files wait, and whose fix is to run without `--empty`.
#[test]
fn a_release_that_gathers_no_file_is_asked_for_with_empty() {
    let stated = program(at(1, 0));
    let entries = [entry(at(1, 0))];
    let waiting = [change("a"), change("b")];

    assert_eq!(
        refused(&ask(), stated, &entries, &[]),
        Some("[release] changes:1: No file waits under `changes/`, so a release would record no change. — fix: Add the file of each change that the release holds; for a release that changes no surface, run the command with `--empty`.".to_owned())
    );
    assert_eq!(version(&empty(), stated, &entries, &[]), Ok(at(1, 1)));
    assert_eq!(
        refused(&empty(), stated, &entries, &waiting),
        Some("[release] changes/a.toml:1: `--empty` asks for a release that gathers no file, and 2 file(s) wait under `changes/`. — fix: Run the command without `--empty`, so that the release gathers them.".to_owned())
    );
}

/// A release whose number an entry holds, or that is below the last entry, is refused at that entry.
///
/// Scenario: the program is at `0.1.0` and one file waits that does not break. First the entries are `0.1.0` and `0.1.1`, so that the release would be `0.1.1` again; then they are `0.1.0` and `0.2.0`, so that it would be `0.1.1`, below the last.
///
/// Expected behavior:
/// - the first is one `[release]` finding at `releases/0.1.1.toml`, which names the number that the release would take and the one that the entry holds, and whose fix is to set the program's version to `0.1.1`;
/// - the second is one at `releases/0.2.0.toml`, of the same form, with `0.2.0`.
#[test]
fn a_release_whose_number_an_entry_holds_or_that_is_below_the_last_is_refused() {
    let stated = program(at(1, 0));
    let waiting = [change("a")];

    assert_eq!(
        refused(&ask(), stated, &[entry(at(1, 0)), entry(at(1, 1))], &waiting),
        Some("[release] releases/0.1.1.toml:1: The release would be `0.1.1`, and this entry holds `0.1.1`: a number is never used twice, and a release is numbered above the last. — fix: State `0.1.1`, the last version released, as the program's version in `Cargo.toml`; the release then takes the number after it.".to_owned())
    );
    assert_eq!(
        refused(&ask(), stated, &[entry(at(2, 0)), entry(at(1, 0))], &waiting),
        Some("[release] releases/0.2.0.toml:1: The release would be `0.1.1`, and this entry holds `0.2.0`: a number is never used twice, and a release is numbered above the last. — fix: State `0.2.0`, the last version released, as the program's version in `Cargo.toml`; the release then takes the number after it.".to_owned())
    );
}

/// From 1.0 on the command numbers no release, the first or a later one.
///
/// Scenario: the program is at `1.0.0` and one file waits. First no entry exists; then the entry of `0.9.0` does.
///
/// Expected behavior:
/// - each is one `[release]` finding at the program's manifest, which says that the command numbers no release from 1.0 on, and whose fix names the page's list of what is not built.
#[test]
fn from_one_point_zero_on_the_command_numbers_no_release() {
    let one = Version {
        major: 1,
        minor: 0,
        patch: 0,
        alpha: None,
    };
    let waiting = [change("a")];
    let finding = Some("[release] Cargo.toml:1: The program is at `1.0.0`, and the command numbers no release from 1.0 on. — fix: Keep the program below 1.0 until that numbering is built: `docs/versioning.md` lists it under \"Not built yet\".".to_owned());

    assert_eq!(refused(&ask(), program(one), &[], &waiting), finding);
    assert_eq!(
        refused(&ask(), program(one), &[entry(at(9, 0))], &waiting),
        finding
    );
}

/// A release is of no earlier day than the newest entry, and may be of the same day.
///
/// Scenario: the program is at `0.1.1`, one file waits, and the entries are `0.1.0` and `0.1.1`, each of 1 November 2026. A release is asked for 31 October 2026; then for 1 November 2026.
///
/// Expected behavior:
/// - the first is one `[release]` finding at `releases/0.1.1.toml`, the newest entry, which names both days, and whose fix gives the earliest day;
/// - the second is `0.1.2`.
#[test]
fn a_release_is_of_no_earlier_day_than_the_newest_entry() {
    let entries = [entry(at(1, 0)), entry(at(1, 1))];
    let waiting = [change("a")];
    let of = |day: &str| Ask {
        day: day.to_owned(),
        ..ask()
    };

    assert_eq!(
        refused(&of("2026-10-31"), program(at(1, 1)), &entries, &waiting),
        Some("[release] releases/0.1.1.toml:1: The release would be of `2026-10-31`, and this entry, the newest, is of `2026-11-01`: a release is of no earlier day than the one before it. — fix: Give `--day` the day of the release: `2026-11-01` or a later one.".to_owned())
    );
    assert_eq!(
        version(&of("2026-11-01"), program(at(1, 1)), &entries, &waiting),
        Ok(at(1, 2))
    );
}
