// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `GUIDE-005` refuses in a guide's prose, form by form, and what it
//! lets stand.

use super::{Form, findings, refused};
use crate::stages::guides::roster::{Guide, Kind};

/// How each refused form of `text` is written, with its form.
fn forms(text: &str) -> Vec<(Form, String)> {
    refused(text)
        .into_iter()
        .map(|(_, form, written)| (form, written))
        .collect()
}

/// The lines that `GUIDE-005` prints for a guide of `kind` at `path`.
fn printed(kind: Kind, path: &str, text: &str) -> Vec<String> {
    let guide = Guide {
        path: path.to_owned(),
        kind,
        text: text.to_owned(),
    };
    findings(&guide).iter().map(ToString::to_string).collect()
}

/// A date in digits is three numbers joined by one mark, with a year of four digits at either end.
///
/// Scenario: six sentences, each with one date: year first with `-`, with `/` and with `.`; year last with `/`, day first and month first; and a date that closes its sentence.
///
/// Expected behavior:
/// - each is one date, written as the sentence writes it.
#[test]
fn a_date_in_digits_is_three_numbers_joined_by_one_mark() {
    for (text, written) in [
        ("merged on 2026-11-20 by hand", "2026-11-20"),
        ("since 2026/11/20 it holds", "2026/11/20"),
        ("as of 2026.1.5 it holds", "2026.1.5"),
        ("from 20/11/2026 on", "20/11/2026"),
        ("from 11/20/2026 on", "11/20/2026"),
        ("It was decided on 2026-11-20.", "2026-11-20"),
    ] {
        assert_eq!(forms(text), [(Form::Date, written.to_owned())], "{text}");
    }
}

/// A number that is no date is let stand: a version, a count, a range, a slug and a number joined to more.
///
/// Scenario: fifteen sentences with numbers: three versions; a count with a comma; a month past 12; a month of 0; a day past 31; a day of 0; two marks that differ; a date with a fourth number joined to it; a date inside a longer word; a date that its own mark joins to a number before it; a year of five digits; a month of three digits; and a day of three digits.
///
/// Expected behavior:
/// - none holds a refused form.
#[test]
fn a_number_that_is_no_date_is_let_stand() {
    for text in [
        "the pin is 0.13.6 here",
        "the compiler is 1.100.0 here",
        "cargo-nextest 0.9.152 runs",
        "a chain holds 7,800 tokens and 32,768 bytes",
        "the form 2026-13-01 is no date",
        "the form 2026-00-10 is no date",
        "the form 2026-11-32 is no date",
        "the form 2026-11-00 is no date",
        "the form 2026-11/20 mixes its marks",
        "the build 2026-11-20-4 is a name",
        "the tag v2026-11-20 is a name",
        "the number 3-2026-11-20 is longer",
        "the number 12026-11-20 is no date",
        "the form 2026-011-20 is no date",
        "the form 2026-11-020 is no date",
    ] {
        assert_eq!(forms(text), [], "{text}");
    }
}

/// A date that a time follows is a date, written without its time.
///
/// Scenario: three sentences: a date with the year first and a time after a `T`; a date with the year last and a time after a `T`; and a date with the year last that a `T` and a letter follow.
///
/// Expected behavior:
/// - each of the first two is one date, written up to the `T`;
/// - the third, whose year a word is joined to, is none.
#[test]
fn a_date_that_a_time_follows_is_a_date_written_without_its_time() {
    for (text, written) in [
        ("Shipped on 2026-11-21T10:00:00Z.", "2026-11-21"),
        ("Shipped on 21-11-2026T09:30 by hand", "21-11-2026"),
    ] {
        assert_eq!(forms(text), [(Form::Date, written.to_owned())], "{text}");
    }
    assert_eq!(forms("the name 21-11-2026Tx is no date"), []);
}

/// A date with its year first is a date whatever stands around it, save a number that the date's own mark joins to it.
///
/// Scenario: ten sentences with a date whose year comes first: two dates of an interval, with a `/` between them; a date with a time after `T` whose parts a hyphen joins; one with a small `t` and a time; one with a `Z` after it; one with a `T` and nothing after; one with a word joined to its day; one that an underscore joins to a number; one in a path, after a `/`; one that its own hyphen joins to a word after it; and one that its own hyphen joins to a word before it. Then three numbers that are longer than a date: a date with a fourth number joined by its own hyphen, one with a fourth number joined by its own full stop, and one that its own hyphen joins to a number before it.
///
/// Expected behavior:
/// - the interval is two dates, each written as its three numbers;
/// - each of the nine others is one date, written as its three numbers, without what stands around them: a word that the date's own mark joins to it makes no longer number;
/// - none of the three longer numbers is a date.
#[test]
fn a_date_with_its_year_first_is_a_date_whatever_stands_around_it() {
    let date = |written: &str| (Form::Date, written.to_owned());

    assert_eq!(
        forms("Between 2026-11-20/2026-11-21 it ran."),
        [date("2026-11-20"), date("2026-11-21")]
    );
    for text in [
        "The stamp 2026-11-21T10-30-00 names a file.",
        "At 2026-11-21t10:00 it ran.",
        "At 2026-11-21Z it ran.",
        "At 2026-11-21T it stops.",
        "On 2026-11-21Tuesday it ran.",
        "The stamp 2026-11-21_10 names a file.",
        "the folder notes/2026-11-21 is a path",
        "the branch 2026-11-21-notes is a name",
        "the file notes-2026-11-21 is a name",
    ] {
        assert_eq!(forms(text), [date("2026-11-21")], "{text}");
    }
    for text in [
        "the build 2026-11-21-3 is a name",
        "the number 2026.11.21.4 is longer",
        "the number 3-2026-11-21 is longer",
    ] {
        assert_eq!(forms(text), [], "{text}");
    }
}

/// A year is of four digits and from 1900 to 2099, in a date in digits and after a month's name.
///
/// Scenario: four dates whose year is the first or the last of the range, in digits with the year first and with it last, and after a month's name; then six texts whose number of four digits lies outside the range: a port and two numbers with the year first, a ratio with the number last, and a month before each of two such numbers.
///
/// Expected behavior:
/// - each of the four is one date;
/// - none of the six holds a refused form.
#[test]
fn a_year_is_of_four_digits_and_from_1900_to_2099() {
    for (text, written) in [
        ("since 1900-01-01 it holds", "1900-01-01"),
        ("until 2099-12-31 it holds", "2099-12-31"),
        ("the build 5-10-2020 of the engine", "5-10-2020"),
        ("landed in March 1900 by hand", "March 1900"),
    ] {
        assert_eq!(forms(text), [(Form::Date, written.to_owned())], "{text}");
    }
    for text in [
        "the port 8080-1-1 is no date",
        "the form 1899-12-31 is no date",
        "the form 2100-01-01 is no date",
        "the ratio 12/25/1000 holds",
        "in March 3000 parts moved",
        "in March 1899 parts moved",
    ] {
        assert_eq!(forms(text), [], "{text}");
    }
}

/// A version in calendar form, and a month's name beside a number that is no day of it, are read as dates: the lint reads forms.
///
/// Scenario: a version of three numbers whose first is a year of the range and whose others could be a month and a day; and a sentence in which a month's name, a verb's homograph, stands before a count.
///
/// Expected behavior:
/// - the version is one date, written whole;
/// - the month and the count are one date.
#[test]
fn a_version_in_calendar_form_and_a_month_beside_a_number_are_read_as_dates() {
    assert_eq!(
        forms("CalVer 2024.8.30 of a package"),
        [(Form::Date, "2024.8.30".to_owned())]
    );
    assert_eq!(
        forms("May 2 crates share one name?"),
        [(Form::Date, "May 2".to_owned())]
    );
}

/// A date with a month's name is a month beside a day, or before a year.
///
/// Scenario: eight sentences, each with one date: a day before a month; a month before a day; a day with its ordinal; a month before a year; a month in three letters before a day, with and without its full stop; a month, a comma and a year; and the first and the last month of the year.
///
/// Expected behavior:
/// - each is one date, written from its first word to its last.
#[test]
fn a_date_with_a_month_s_name_is_a_month_beside_a_day_or_before_a_year() {
    for (text, written) in [
        ("landed on 20 November by hand", "20 November"),
        ("landed on November 20 by hand", "November 20"),
        ("landed on the 3rd March by hand", "3rd March"),
        ("landed in November 2026 by hand", "November 2026"),
        ("landed on Nov 20 by hand", "Nov 20"),
        ("landed on Nov. 20 by hand", "Nov. 20"),
        ("landed in May, 2026 by hand", "May, 2026"),
        ("from January 1 to 31 December", "January 1"),
    ] {
        assert_eq!(
            forms(text).first(),
            Some(&(Form::Date, written.to_owned())),
            "{text}"
        );
    }
    assert_eq!(
        forms("from January 1 to 31 December"),
        [
            (Form::Date, "January 1".to_owned()),
            (Form::Date, "31 December".to_owned())
        ]
    );
}

/// Each of the twelve months is read, in full and as its first three letters, and each ordinal of a day.
///
/// Scenario: a day before each of the twelve months in full, and before each of the eleven that have a shorter form; then the four ordinals, `1st`, `2nd`, `3rd` and `20th`, each before a month.
///
/// Expected behavior:
/// - each of the twenty-three is one date, written as the day and the month;
/// - each of the four ordinals is one date, written with its ordinal.
#[test]
fn each_of_the_twelve_months_is_read_in_full_and_in_three_letters() {
    for month in [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
        "Jan",
        "Feb",
        "Mar",
        "Apr",
        "Jun",
        "Jul",
        "Aug",
        "Sep",
        "Oct",
        "Nov",
        "Dec",
    ] {
        let written = format!("5 {month}");
        assert_eq!(
            forms(&format!("it landed on {written} by hand")),
            [(Form::Date, written)],
            "{month}"
        );
    }
    for day in ["1st", "2nd", "3rd", "20th"] {
        let written = format!("{day} June");
        assert_eq!(
            forms(&format!("it landed on the {written} by hand")),
            [(Form::Date, written)],
            "{day}"
        );
    }
}

/// A month's name with no day and no year beside it, and a word that only looks like one, is let stand.
///
/// Scenario: eleven sentences: a month alone; the verb `may` in small letters before a number; a month before a number of three digits, and before one of five; a month before a day past 31; a number that a full stop joins to another before a month; a month before a number that a full stop joins to another; a month before a time; a year alone; a word that only opens like a month; a month with a semicolon before its year; and a day joined to a month by a hyphen, and by a stroke.
///
/// Expected behavior:
/// - none holds a refused form.
#[test]
fn a_month_with_no_day_and_no_year_beside_it_is_let_stand() {
    for text in [
        "it landed in November and holds",
        "a hub may 5 times be read",
        "March 100 steps forward",
        "March 20261 steps forward",
        "in May 32 hubs were read",
        "version 3.5 May follow",
        "see May 2.5 for the form",
        "at March 10:30 nothing runs",
        "since 2026 it holds",
        "Decimal 12 is a number",
        "in May; 2026 hubs were read",
        "the branch 20-November is a name",
        "the pair 5/May is no date",
    ] {
        assert_eq!(forms(text), [], "{text}");
    }
}

/// A to-do mark is `TODO`, `FIXME` or `XXX`, in capitals, as a word of its own.
///
/// Scenario: the three marks, each in a sentence, one of them closed by a colon; then six words that only hold a mark: in small letters, with a letter after it, inside a longer name with `_`, a longer run of the letter, with a digit after it, and with a letter before it.
///
/// Expected behavior:
/// - each of the three is one mark, written as it stands;
/// - none of the six is a mark.
#[test]
fn a_to_do_mark_is_one_of_three_words_in_capitals() {
    for (text, written) in [
        ("TODO: say why", "TODO"),
        ("this is a FIXME for later", "FIXME"),
        ("the part marked XXX is open", "XXX"),
    ] {
        assert_eq!(forms(text), [(Form::Mark, written.to_owned())], "{text}");
    }
    for text in [
        "a todo list",
        "the TODOs of a file",
        "the name TODO_LIST",
        "the size XXXL",
        "the mark XXX1",
        "the word AFIXME",
    ] {
        assert_eq!(forms(text), [], "{text}");
    }
}

/// A promise is one of three phrases, in any case, its words parted by white space alone.
///
/// Scenario: the three phrases, one with a capital, one with two spaces between its words, and one that closes its sentence; then five texts that only resemble one: a hyphen between the words, a longer first word, a longer last word, the words in another order, and a code span between them.
///
/// Expected behavior:
/// - each of the three is one promise, written as it stands;
/// - none of the five is a promise.
#[test]
fn a_promise_is_one_of_three_phrases_parted_by_white_space_alone() {
    for (text, written) in [
        ("Coming soon: the rest", "Coming soon"),
        ("this is not  yet implemented here", "not  yet implemented"),
        ("the rest will be added.", "will be added"),
    ] {
        assert_eq!(forms(text), [(Form::Promise, written.to_owned())], "{text}");
    }
    for text in [
        "a coming-soon page",
        "an upcoming soon",
        "coming sooner",
        "soon coming",
        "coming \u{fffc} soon",
    ] {
        assert_eq!(forms(text), [], "{text}");
    }
}

/// Each refused form of a guide's prose is one finding, at its own line, and nothing in a code block or a code span is read.
///
/// Scenario: a hub whose second rule holds a date on its second line; whose third line of prose holds a to-do mark and a promise; which names `TODO` and a date in code spans; and which holds a date and a promise in a fenced block.
///
/// Expected behavior:
/// - three findings: the date at line 6, the mark and the promise at line 8, each with its fix;
/// - the code spans and the fenced block give none.
#[test]
fn each_refused_form_of_the_prose_is_a_finding_at_its_line_and_code_is_not_read() {
    let hub = "A part.\n\n## Rules\n\n- **A rule,** which was\n  settled on 20 November.\n\nTODO: the rest is coming soon.\n\nNo `TODO` and no `2026-11-20` in prose.\n\n```text\n2026-11-20 coming soon\n```\n";

    assert_eq!(
        printed(Kind::Hub, "tools/AGENTS.md", hub),
        [
            "[GUIDE-005] tools/AGENTS.md:6: The prose holds the calendar date `20 November`, and a guide says what holds now, not when. — fix: Remove the date, and say what holds now: when a thing happened belongs to its commit's message.",
            "[GUIDE-005] tools/AGENTS.md:8: The prose holds the to-do mark `TODO`, and a guide says what holds now, not what is left to do. — fix: Do what the mark asks, or open an issue for it, and remove the mark.",
            "[GUIDE-005] tools/AGENTS.md:8: The prose holds \"coming soon\", a promise, and a guide says what holds now, not what is to come. — fix: Say what holds now, and open an issue for what is owed.",
        ]
    );
}

/// A skill's description is prose, and a heading is too.
///
/// Scenario: a skill's index whose description, in its front matter, holds a promise, and whose first heading holds a date.
///
/// Expected behavior:
/// - the promise is a finding at line 3, the description's line;
/// - the date is a finding at line 6, the heading's line.
#[test]
fn a_skill_s_description_and_a_heading_are_prose() {
    let index = "---\nname: x\ndescription: \"What it covers, more coming soon. Use when y.\"\n---\n\n# Since 2026-11-20\n";

    let lines = printed(Kind::Index, ".agents/skills/x/SKILL.md", index);

    let heads: Vec<&str> = lines
        .iter()
        .filter_map(|line| line.split(": ").next())
        .collect();
    assert_eq!(
        heads,
        [
            "[GUIDE-005] .agents/skills/x/SKILL.md:3",
            "[GUIDE-005] .agents/skills/x/SKILL.md:6",
        ]
    );
}
