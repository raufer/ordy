// SPDX-License-Identifier: MIT OR Apache-2.0
//! The name of an entry as a finding's fix prints it, written in a trailer
//! to the letter and read back by git's own parser.

use xtask::finding::Exit;

use super::{NONE, recorded, replayed};
use crate::fake::{Answer, heads};

/// The trailer that a fix prints admits its entry, whatever white space the
/// key holds.
///
/// Scenario: a branch adds three rows whose keys hold a no-break space, an
/// ideographic space and a tab, as the lines of their findings do. A first
/// run prints one `KNOWN-001` finding for each; a second commit of the
/// branch carries the three trailers that the fixes print, to the letter,
/// each with a reason.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding: git's own parser hands each name back as the fix spelt it;
/// - the trailers spell each character as its escape, and hold none of the
///   three as it is.
#[test]
fn the_trailer_that_a_fix_prints_admits_its_entry_whatever_white_space_the_key_holds() {
    let case = include_str!("../cases/known/known-odd-spaces.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
    let read: String = recorded(case)
        .fake
        .answers
        .iter()
        .filter(|(asked, _)| asked.contains("git log"))
        .filter_map(|(_, answer)| match answer {
            Answer::Exits(_, printed, _) => Some(printed.as_str()),
            Answer::Missing => None,
        })
        .collect();
    for escape in [r"a_test\u00A0with", r"a_test\u3000with", r"a_test\twith"] {
        assert!(read.contains(escape), "{escape}");
    }
    assert!(!read.contains(['\u{a0}', '\u{3000}', '\t']));
}
