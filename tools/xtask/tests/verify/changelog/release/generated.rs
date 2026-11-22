// SPDX-License-Identifier: MIT OR Apache-2.0
//! `CHANGELOG.md` as `cargo xtask gen` writes it: what the changelog's
//! generator reports in its two modes, on machines built by hand.

use std::path::Path;

use xtask::changelog::release::page::report;
use xtask::r#gen::command::Mode;

use super::machine::{Watched, assert_nothing_was_written};
use super::stand_in::{TOP, entry, kept, page};

/// The generator writes a stale page, and under `--check` names it and writes nothing.
///
/// Scenario: the stand-in holds the entry of `0.1.0` and a page with one word altered. The generator runs under `--check`, and then with no mode.
///
/// Expected behavior:
/// - under `--check` it reports `stale CHANGELOG.md`, with exit 1, and writes nothing;
/// - with no mode it reports `wrote CHANGELOG.md`, with exit 0, and writes the page that the entry gives, whole.
#[test]
fn the_generator_writes_a_stale_page_and_under_check_names_it() {
    let fake = kept().with_file("/r/CHANGELOG.md", &page().replace("No surface", "No face"));
    let (checking, writing) = (Watched::over(&fake), Watched::over(&fake));

    let checked = report(Path::new("/r"), &checking, Mode::Check).unwrap();
    let written = report(Path::new("/r"), &writing, Mode::Write).unwrap();

    assert_eq!(
        (checked.lines, checked.exit),
        (vec!["stale CHANGELOG.md".to_owned()], 1)
    );
    assert_nothing_was_written(&checking);
    assert_eq!(
        (written.lines, written.exit),
        (vec!["wrote CHANGELOG.md".to_owned()], 0)
    );
    assert_eq!(
        writing.wrote(),
        [(
            "/r/CHANGELOG.md".to_owned(),
            format!("{TOP}\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n")
        )]
    );
}

/// The generator reports nothing, and writes nothing, for a page that is what the entries give, for a missing one under `--check` it reports it stale, and with no entry it leaves any page alone.
///
/// Scenario: the generator runs in both modes on the stand-in as it is, whose page is what its entry gives; then under `--check` on the stand-in with no page; then in both modes on the stand-in with no entry, whose page stays.
///
/// Expected behavior:
/// - on the stand-in as it is, each mode reports no line, with exit 0, and writes nothing;
/// - with no page, `--check` reports `stale CHANGELOG.md`, with exit 1;
/// - with no entry, each mode reports no line, with exit 0, and writes nothing.
#[test]
fn the_generator_reports_nothing_for_a_page_that_is_what_the_entries_give() {
    let whole = kept();
    let mut pageless = kept();
    pageless
        .files
        .retain(|(path, _)| !path.ends_with("CHANGELOG.md"));
    let mut entryless = kept();
    entryless
        .files
        .retain(|(path, _)| !path.starts_with("/r/releases"));

    for fake in [&whole, &entryless] {
        for mode in [Mode::Check, Mode::Write] {
            let machine = Watched::over(fake);

            let reported = report(Path::new("/r"), &machine, mode).unwrap();

            assert_eq!((reported.lines, reported.exit), (Vec::new(), 0));
            assert_nothing_was_written(&machine);
        }
    }
    let reported = report(Path::new("/r"), &Watched::over(&pageless), Mode::Check).unwrap();
    assert_eq!(
        (reported.lines, reported.exit),
        (vec!["stale CHANGELOG.md".to_owned()], 1)
    );
}

/// The generator refuses an entry that does not read, and never writes through a link.
///
/// Scenario: the generator runs with no mode on the stand-in whose entry states a day that the calendar lacks; then on the stand-in whose page is altered and is a symbolic link.
///
/// Expected behavior:
/// - the first is refused with a sentence that names the entry and says that the page is not written, and nothing is written;
/// - the second is refused with a sentence that names the page as a link, and nothing is written.
#[test]
fn the_generator_refuses_an_entry_that_does_not_read_and_never_writes_through_a_link() {
    let unread = kept().with_file(
        "/r/releases/0.1.0.toml",
        &entry().replace("2026-11-21", "2026-13-01"),
    );
    let linked = kept()
        .with_file("/r/CHANGELOG.md", "# Changelog\n")
        .linking("/r/CHANGELOG.md");
    let (first, second) = (Watched::over(&unread), Watched::over(&linked));

    assert_eq!(
        report(Path::new("/r"), &first, Mode::Write).err(),
        Some("the entry `releases/0.1.0.toml` does not read, so `CHANGELOG.md` is not written: The entry states no `day` of the form `YYYY-MM-DD`.".to_owned())
    );
    assert_nothing_was_written(&first);
    assert_eq!(
        report(Path::new("/r"), &second, Mode::Write).err(),
        Some("`CHANGELOG.md` is a symbolic link, and nothing is written through a link".to_owned())
    );
    assert_nothing_was_written(&second);
}
