// SPDX-License-Identifier: MIT OR Apache-2.0
//! A character that two readers of YAML may read apart, planted in each
//! committed workflow where the document that this reading parses stays the
//! committed one, so that no table would need an edit: each holder of that
//! workflow refuses it, before it parses.

use std::collections::BTreeSet;

use xtask::ci::{LISTED, WORKFLOWS};

use super::read::{parse, refused};
use crate::ci::runners::{committed, off_the_list};
use crate::ci::shape::judged;
use crate::ci::workflow::stated_in;
use crate::ci::{bench, release};

/// One character planted in a committed workflow.
struct Plant {
    /// The workflow's file, by its name.
    file: &'static str,
    /// The text of the workflow that the plant replaces.
    old: &'static str,
    /// What replaces it.
    new: &'static str,
    /// The one character of `new` that is refused.
    character: char,
    /// Why it is refused, as its sentence ends.
    why: &'static str,
}

/// Why U+0085, U+2028 and U+2029 are refused.
const BREAK: &str = "which YAML 1.1 reads as a line break and YAML 1.2 as a character of its line";

/// Why a control character is refused.
const CONTROL: &str = "a control character other than a tab or a line feed";

/// Why a byte-order mark is refused.
const MARK: &str = "a byte-order mark";

/// The end of the first line of each workflow.
const FIRST: &str = "MIT OR Apache-2.0\n";

/// The start of each workflow.
const START: &str = "# SPDX-License-Identifier";

/// The job `listed` of `ci.yml`, from the end of its condition to its
/// runner.
const LISTED_JOB: &str = "' listed ') }}\n    runs-on: ubuntu-26.04\n";

/// The job `drift` of `rules.yml`, with its runner.
const DRIFT: &str = "  drift:\n    runs-on: ubuntu-26.04\n";

/// The job `parse` of `bench.yml`, with its runner.
const PARSE: &str = "  parse:\n    runs-on: ubuntu-24.04\n";

/// The job `windows` of `release.yml`, to its runner.
const WINDOWS: &str = "  windows:\n    needs: [ref, notices]\n    runs-on: windows-2025\n";

/// Each plant, by workflow: in each, U+0085 and U+2028 in a comment, each
/// of which ends the comment for YAML 1.1, and goes on to a key `runs-on`
/// and a text in quotes that swallows the committed `runs-on`; a carriage
/// return before the first line feed; and a byte-order mark at the start.
/// In `release.yml`, U+0085 also hides a grant of an identity token to the
/// job `notices`.
const PLANTED: [Plant; 17] = [
    Plant {
        file: "bench.yml",
        old: PARSE,
        new: "  parse:\n    # pinned\u{85}    runs-on: ubuntu-latest\u{85}    name: '\n    runs-on: ubuntu-24.04\n    #'\n",
        character: '\u{85}',
        why: BREAK,
    },
    Plant {
        file: "bench.yml",
        old: PARSE,
        new: "  parse:\n    # pinned\u{2028}    runs-on: ubuntu-latest\u{2028}    name: '\n    runs-on: ubuntu-24.04\n    #'\n",
        character: '\u{2028}',
        why: BREAK,
    },
    Plant {
        file: "bench.yml",
        old: FIRST,
        new: "MIT OR Apache-2.0\r\n",
        character: '\r',
        why: CONTROL,
    },
    Plant {
        file: "bench.yml",
        old: START,
        new: "\u{feff}# SPDX-License-Identifier",
        character: '\u{feff}',
        why: MARK,
    },
    Plant {
        file: "ci.yml",
        old: LISTED_JOB,
        new: "' listed ') }}\n    # pinned\u{85}    runs-on: ubuntu-latest\u{85}    name: '\n    runs-on: ubuntu-26.04\n    #'\n",
        character: '\u{85}',
        why: BREAK,
    },
    Plant {
        file: "ci.yml",
        old: LISTED_JOB,
        new: "' listed ') }}\n    # pinned\u{2028}    runs-on: ubuntu-latest\u{2028}    name: '\n    runs-on: ubuntu-26.04\n    #'\n",
        character: '\u{2028}',
        why: BREAK,
    },
    Plant {
        file: "ci.yml",
        old: FIRST,
        new: "MIT OR Apache-2.0\r\n",
        character: '\r',
        why: CONTROL,
    },
    Plant {
        file: "ci.yml",
        old: START,
        new: "\u{feff}# SPDX-License-Identifier",
        character: '\u{feff}',
        why: MARK,
    },
    Plant {
        file: "release.yml",
        old: WINDOWS,
        new: "  windows:\n    needs: [ref, notices]\n    # pinned\u{85}    runs-on: windows-latest\u{85}    name: '\n    runs-on: windows-2025\n    #'\n",
        character: '\u{85}',
        why: BREAK,
    },
    Plant {
        file: "release.yml",
        old: "  notices:\n    needs: ref\n    runs-on: ubuntu-26.04\n    timeout-minutes: 15\n    permissions:\n      contents: read\n",
        new: "  notices:\n    needs: ref\n    runs-on: ubuntu-26.04\n    timeout-minutes: 15 # c\u{85}    permissions: {contents: read, id-token: write}\u{85}    name: '\n    permissions:\n      contents: read\n    #'\n",
        character: '\u{85}',
        why: BREAK,
    },
    Plant {
        file: "release.yml",
        old: WINDOWS,
        new: "  windows:\n    needs: [ref, notices]\n    # pinned\u{2028}    runs-on: windows-latest\u{2028}    name: '\n    runs-on: windows-2025\n    #'\n",
        character: '\u{2028}',
        why: BREAK,
    },
    Plant {
        file: "release.yml",
        old: FIRST,
        new: "MIT OR Apache-2.0\r\n",
        character: '\r',
        why: CONTROL,
    },
    Plant {
        file: "release.yml",
        old: START,
        new: "\u{feff}# SPDX-License-Identifier",
        character: '\u{feff}',
        why: MARK,
    },
    Plant {
        file: "rules.yml",
        old: DRIFT,
        new: "  drift:\n    # pinned\u{85}    runs-on: ubuntu-latest\u{85}    name: '\n    runs-on: ubuntu-26.04\n    #'\n",
        character: '\u{85}',
        why: BREAK,
    },
    Plant {
        file: "rules.yml",
        old: DRIFT,
        new: "  drift:\n    # pinned\u{2028}    runs-on: ubuntu-latest\u{2028}    name: '\n    runs-on: ubuntu-26.04\n    #'\n",
        character: '\u{2028}',
        why: BREAK,
    },
    Plant {
        file: "rules.yml",
        old: FIRST,
        new: "MIT OR Apache-2.0\r\n",
        character: '\r',
        why: CONTROL,
    },
    Plant {
        file: "rules.yml",
        old: START,
        new: "\u{feff}# SPDX-License-Identifier",
        character: '\u{feff}',
        why: MARK,
    },
];

/// Returns what each holder of the workflow named `name` gives of `text`,
/// by the holder: the sentences that it gives, the one that refuses the
/// text among them, and none where it reads the text and holds it.
fn held(name: &str, text: &str) -> Vec<(&'static str, Vec<String>)> {
    let file = format!("{WORKFLOWS}/{name}");
    let mut given = vec![
        (
            "its tables",
            stated_in(&file, text).err().into_iter().collect(),
        ),
        ("the list of runners", off_the_list(&file, text)),
    ];
    match name {
        "ci.yml" => given.push((
            "its structure",
            judged(&file, text).err().into_iter().collect(),
        )),
        "release.yml" => {
            given.push(("its credentials", release::reaching(text)));
            given.push((
                "the tools it fetches",
                release::fetched(text).err().into_iter().collect(),
            ));
        }
        "bench.yml" => given.push(("its credentials", bench::reaching(text))),
        _ => {}
    }
    given
}

/// Every holder of each workflow reads it through the one check of its
/// text, and refuses a character that two readers of YAML may read apart
/// before it parses, though this reading would parse the committed
/// document.
///
/// Scenario: each committed workflow, read from the disk, is given to each
/// of its holders: the tables of every workflow and the list of runners;
/// the structure of `ci.yml`; the credentials of `release.yml` and
/// `bench.yml`; and the tools that `release.yml` fetches. Then each plant
/// of `PLANTED` is made in a copy of its workflow, and the copy is given to
/// the same holders.
///
/// Expected behavior:
/// - the plants cover each workflow of the tool's list, and the text that
///   each replaces stands once in its workflow;
/// - each committed workflow is refused by nothing, and each holder gives
///   it no sentence;
/// - each planted copy parses, unchecked, to the committed document, so
///   that every table would hold it and no holder would find a thing;
/// - each holder gives exactly the one sentence that refuses the copy: the
///   file, the line and column of the plant's character as line feeds
///   count them, its code point, and why.
#[test]
fn every_holder_refuses_a_character_that_two_readers_of_yaml_may_read_apart() {
    let workflows = committed();
    let files: BTreeSet<&str> = PLANTED.iter().map(|plant| plant.file).collect();

    assert_eq!(files.into_iter().collect::<Vec<_>>(), LISTED);
    for (name, bytes) in &workflows {
        let text = std::str::from_utf8(bytes).expect("the workflow is UTF-8");

        assert_eq!(
            refused(&format!("{WORKFLOWS}/{name}"), bytes),
            None,
            "{name}"
        );
        for (holder, given) in held(name, text) {
            assert_eq!(given, Vec::<String>::new(), "{name}: {holder}");
        }
    }
    for plant in &PLANTED {
        let file = format!("{WORKFLOWS}/{}", plant.file);
        let text = workflows
            .iter()
            .find(|(name, _)| name == plant.file)
            .map_or("", |(_, bytes)| {
                std::str::from_utf8(bytes).unwrap_or_default()
            });
        let planted = text.replacen(plant.old, plant.new, 1);
        let at = text.find(plant.old).unwrap_or_default();
        let inside = plant.new.find(plant.character).unwrap_or_default();
        let before = format!(
            "{}{}",
            text.get(..at).unwrap_or_default(),
            plant.new.get(..inside).unwrap_or_default()
        );
        let line = before.matches('\n').count() + 1;
        let column = before
            .rsplit('\n')
            .next()
            .unwrap_or_default()
            .chars()
            .count()
            + 1;
        let point = u32::from(plant.character);
        let sentence = format!(
            "`{file}`, line {line}, column {column}: U+{point:04X}, {}",
            plant.why
        );

        assert_eq!(
            text.matches(plant.old).count(),
            1,
            "{}: {:?}",
            plant.file,
            plant.old
        );
        assert_eq!(parse(&planted), parse(text), "{:?}", plant.new);
        for (holder, given) in held(plant.file, &planted) {
            assert_eq!(
                given,
                std::slice::from_ref(&sentence),
                "{}: {holder}: {:?}",
                plant.file,
                plant.new
            );
        }
    }
}
