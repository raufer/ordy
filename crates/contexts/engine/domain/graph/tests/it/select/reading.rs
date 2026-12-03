// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector read and written, and refused, as the reference model reads, writes and refuses it, on drawn selectors, on texts of them broken in one place, two or three, read from homes written with dots, and on texts of each kind.

use model::laws::{Hand, Mix, Random, broken, set, spelled, tree};
use ordy_graph::{Place, Reason, Selector};

/// The folders that a text is read from.
const HOMES: [&str; 4] = ["", "app", "app/web", "lib"];

/// What a text is read as: the canonical form of its selector; or the byte
/// at which it is refused, and why, in the model's words.
type Reading = Result<String, (usize, model::selector::Why)>;

/// Returns what the model reads `text` as, from the folder at `home`.
fn by_the_model(text: &str, home: &str) -> Reading {
    let read = model::selector::read(text, home);
    read.map(|selector| model::selector::canonical(&selector).unwrap_or_default())
        .map_err(|refused| (refused.at, refused.why))
}

/// Returns what the engine reads `text` as, from the folder at `home`.
fn by_the_engine(text: &str, home: &str) -> Reading {
    Selector::read(text, home)
        .map(|selector| selector.to_string())
        .map_err(|refusal| (refusal.at, why(refusal.reason)))
}

/// Returns `reason` in the model's words, which say no nearest word.
fn why(reason: Reason) -> model::selector::Why {
    use model::selector::Why;
    match reason {
        Reason::NoSelector => Why::NoSelector,
        Reason::NotOpened => Why::NotOpened,
        Reason::NotClosed => Why::NotClosed,
        Reason::NotEnded => Why::NotEnded,
        Reason::NotUnquoted => Why::NotUnquoted,
        Reason::NoName => Why::NoName,
        Reason::NoOption => Why::NoOption,
        Reason::NoValue => Why::NoValue,
        Reason::NotSelf => Why::NotSelf,
        Reason::Unknown { place, word, .. } => Why::Unknown(
            match place {
                Place::Call => model::selector::Place::Call,
                Place::Operator => model::selector::Place::Operator,
                Place::Option => model::selector::Place::Option,
                Place::Point => model::selector::Place::Point,
                Place::Kind => model::selector::Place::Kind,
                Place::Prefix => model::selector::Place::Prefix,
            },
            word,
        ),
        Reason::Mixed { left, right } => Why::Mixed(left, right),
        Reason::Tag => Why::Kept("tag".to_owned()),
        Reason::Changed => Why::Kept("changed".to_owned()),
        Reason::NotTaken { option, call } => Why::NotTaken(option.to_owned(), call.to_owned()),
        Reason::Again { option } => Why::Again(option.to_owned()),
        Reason::Climbs => Why::Climbs,
        Reason::HomeClimbs => Why::HomeClimbs,
        Reason::NotDotted => Why::NotDotted,
        Reason::OneSlash => Why::OneSlash,
        Reason::UpFromAGlob => Why::UpFromAGlob,
        Reason::TooDeep => Why::TooDeep,
    }
}

/// Returns a drawn selector spelled, where a text writes it, and the folder
/// that it is spelled from.
fn drawn(random: &mut Random) -> Option<(String, &'static str)> {
    let graph = tree(random, Mix::Mixed);
    let hand = if random.one_in(2) {
        Hand::Member
    } else {
        Hand::Nothing
    };
    let selector = set(random, &graph, 4, hand);
    let home = random.pick(&HOMES).copied().unwrap_or_default();
    Some((spelled(random, &selector, home)?, home))
}

/// A drawn selector is read and written as the model reads and writes it, and its canonical form is read back from any home.
///
/// Scenario: over the seeds 0 to 5,999, a selector of a drawn tree is spelled, in a drawn folder, and read; its canonical form is read from the top and from that folder.
///
/// Expected behavior:
/// - the engine's canonical form is the model's, and the same selector is read from it at both;
/// - a text writes three drawn selectors in four at least, each read without a refusal.
#[test]
fn a_drawn_selector_is_read_and_written_as_the_model_reads_and_writes_it() {
    let mut written = 0;
    for seed in 0..6000 {
        let mut random = Random::new(seed);
        let Some((text, home)) = drawn(&mut random) else {
            continue;
        };
        written += 1;

        let read = by_the_engine(&text, home);

        assert_eq!(read, by_the_model(&text, home), "{seed}: {text:?}");
        let form = read.unwrap();
        assert_eq!(by_the_engine(&form, home).as_ref(), Ok(&form), "{seed}");
        assert_eq!(
            Selector::read(&form, ""),
            Selector::read(&text, home),
            "{seed}: {text:?}"
        );
    }

    assert!(written >= 4500, "{written}");
}

/// A text broken in one place, two or three is read, or is refused at the byte and for the reason that the model refuses it.
///
/// Scenario: over the seeds 0 to 11,999, a selector of a drawn tree is spelled, its text broken once, twice or three times, and read from a drawn folder.
///
/// Expected behavior:
/// - the engine reads it as the model does, or refuses it at that byte for that reason;
/// - one text in ten at least is read, and one in ten at least refused.
#[test]
fn a_broken_text_is_read_or_refused_as_the_model_reads_or_refuses_it() {
    let (mut read, mut refused) = (0, 0);
    for seed in 0..12_000 {
        let mut random = Random::new(seed);
        let Some((mut text, home)) = drawn(&mut random) else {
            continue;
        };
        for _ in 0..=random.below(3) {
            text = broken(&mut random, &text);
        }

        let reading = by_the_engine(&text, home);

        assert_eq!(reading, by_the_model(&text, home), "{seed}: {text:?}");
        match reading {
            Ok(_) => read += 1,
            Err(_) => refused += 1,
        }
    }

    assert!(
        read >= 1200 && refused >= 1200,
        "{read} read, {refused} refused"
    );
}

/// The homes, written with dots and empty parts, that a drawn text is read from as well.
const WRITTEN_HOMES: [&str; 6] = [
    ".",
    "./app/",
    "lib/../app",
    "app/web/..",
    "app/./web//",
    "..",
];

/// A drawn text is read from a home written with dots and empty parts as the model reads it, and the canonical form of what it is read as is read back as the same selector.
///
/// Scenario: over the seeds 0 to 1,999, a selector of a drawn tree is spelled from the top and read from each of six homes written with dots and empty parts, `..` among them.
///
/// Expected behavior:
/// - the engine reads it as the model does, or refuses it at that byte for that reason;
/// - each form that it is read as is read from the top as the same selector;
/// - from `..`, a text with a path from the home is refused, and one with none is read.
#[test]
fn a_text_is_read_from_a_written_home_as_the_model_reads_it() {
    let (mut read, mut climbed) = (0, 0);
    for seed in 0..2000 {
        let mut random = Random::new(seed);
        let graph = tree(&mut random, Mix::Mixed);
        let selector = set(&mut random, &graph, 4, Hand::Member);
        let Some(text) = spelled(&mut random, &selector, "") else {
            continue;
        };

        for home in WRITTEN_HOMES {
            let reading = by_the_engine(&text, home);

            assert_eq!(
                reading,
                by_the_model(&text, home),
                "{seed}: {home}: {text:?}"
            );
            match reading {
                Ok(form) => {
                    assert_eq!(
                        Selector::read(&form, ""),
                        Selector::read(&text, home),
                        "{seed}: {home}: {text:?}"
                    );
                    read += 1;
                }
                Err((_, model::selector::Why::HomeClimbs)) => climbed += 1,
                Err(other) => panic!("{seed}: {home}: {text:?}: {other:?}"),
            }
        }
    }

    assert!(
        read >= 5000 && climbed >= 100,
        "{read} read, {climbed} refused"
    );
}
