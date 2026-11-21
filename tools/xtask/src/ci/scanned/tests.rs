// SPDX-License-Identifier: MIT OR Apache-2.0
use std::collections::BTreeSet;

use super::{Found, Part, found, places};

/// What git prints of two commits, in the form of `git log -p --text -m`:
/// a merge shown against one parent, with a file that it edits in two
/// places and a file that it deletes; and a commit that adds a file whose
/// name holds a space, with no line break at its end.
const STREAM: &str = "\
commit 1111111111111111111111111111111111111111 (from 2222222222222222222222222222222222222222)
Merge: 2222222 3333333
Author: A Writer <writer@example.org>
Date:   Fri Jan 2 03:04:05 2026 +0000

    a merge

diff --git a/src/a.txt b/src/a.txt
index 1111111..2222222 100644
--- a/src/a.txt
+++ b/src/a.txt
@@ -3,4 +3,4 @@ the line above
 kept at three
-removed at four
+added at four
 kept at five

@@ -40 +40,2 @@
-removed at forty
+added at forty
+added at forty-one
diff --git a/gone.txt b/gone.txt
deleted file mode 100644
index 3333333..0000000
--- a/gone.txt
+++ /dev/null
@@ -1 +0,0 @@
-removed at one

commit 4444444444444444444444444444444444444444
Author: A Writer <writer@example.org>
Date:   Fri Jan 2 03:04:05 2026 +0000

    a file more

diff --git \"a/a name.txt\" \"b/a name.txt\"
new file mode 100644
index 0000000..4444444
--- /dev/null
+++ \"b/a name.txt\"\t
@@ -0,0 +1 @@
+added at one
\\ No newline at end of file
";

/// The first commit of [`STREAM`], a merge, and the second.
const MERGE: &str = "1111111111111111111111111111111111111111";
const SECOND: &str = "4444444444444444444444444444444444444444";

/// Where one line of [`STREAM`] stands: its commit, its line in what git
/// prints of that commit, and what it is.
fn place(line: usize) -> Option<(String, u32, Part)> {
    places(STREAM, &BTreeSet::from([line]))
        .into_iter()
        .next()
        .and_then(|(_, place)| place)
        .map(|place| (place.commit, place.shown, place.part))
}

/// The scanner's report is read as each rule with its line, once, in the
/// stream's order.
///
/// Scenario: a report of three entries, two of them the same rule at the
/// same line, with the fields that the scanner writes beside them and the
/// matched text blacked out.
///
/// Expected behavior:
/// - two findings are read, by line: the rule `generic-api-key` at line 4,
///   then `github-pat` at line 21, once.
#[test]
fn the_report_is_read_as_each_rule_with_its_line_once() {
    let report = r#"[
        {"RuleID": "github-pat", "StartLine": 21, "EndLine": 21, "Match": "REDACTED", "Secret": "REDACTED", "File": ""},
        {"RuleID": "generic-api-key", "StartLine": 4, "Secret": "REDACTED"},
        {"RuleID": "github-pat", "StartLine": 21, "Secret": "REDACTED"}
    ]"#;

    assert_eq!(
        found(report),
        Ok(vec![
            Found {
                line: 4,
                rule: "generic-api-key".to_owned()
            },
            Found {
                line: 21,
                rule: "github-pat".to_owned()
            },
        ])
    );
}

/// A report that is no list of findings is refused, and so is an entry with
/// no rule or no line.
///
/// Scenario: in turn, an empty text; an object; an entry with no `RuleID`;
/// an entry whose rule is empty; an entry with no `StartLine`; one whose
/// line is 0; and one whose line is a word. Then an empty list.
///
/// Expected behavior:
/// - the empty text is refused as no JSON, and the object as no list;
/// - the entries with no rule are refused in one sentence, and those with
///   no line from 1 in another;
/// - the empty list is read: it holds no finding.
#[test]
fn a_report_that_is_no_list_of_findings_is_refused() {
    assert!(found("").is_err_and(|why| why.starts_with("It is not JSON: ")));
    assert_eq!(
        found(r#"{"RuleID": "github-pat", "StartLine": 1}"#),
        Err("It is no list of findings.".to_owned())
    );
    for entry in [r#"{"StartLine": 3}"#, r#"{"RuleID": "", "StartLine": 3}"#] {
        assert_eq!(
            found(&format!("[{entry}]")),
            Err("A finding states no `RuleID`.".to_owned()),
            "{entry}"
        );
    }
    for entry in [
        r#"{"RuleID": "github-pat"}"#,
        r#"{"RuleID": "github-pat", "StartLine": 0}"#,
        r#"{"RuleID": "github-pat", "StartLine": "three"}"#,
    ] {
        assert_eq!(
            found(&format!("[{entry}]")),
            Err("A finding states no `StartLine` from 1.".to_owned()),
            "{entry}"
        );
    }
    assert_eq!(found("[]"), Ok(Vec::new()));
}

/// A line of a change is placed at its file and its line there, by whether
/// the commit adds it, removes it or leaves it.
///
/// Scenario: the stream of a merge that edits `src/a.txt` in two places,
/// the first with its counts stated and an empty line of the file left as
/// it was, the second with one count left out; each line of the two changes
/// is asked for.
///
/// Expected behavior:
/// - in the first change, from line 3 of the file: the line left as it was
///   is at 3, the line removed at 4 of the file before, the line added at 4,
///   the next line left at 5, and the empty line left at 6;
/// - in the second, which states `-40 +40,2`: the line removed is at 40 of
///   the file before, and the two lines added are at 40 and 41;
/// - each names the merge by the first hash of its header, not the
///   parent's, and its own line in what git prints of the merge, which
///   opens the stream.
#[test]
fn a_line_of_a_change_is_placed_at_its_file_and_its_line() {
    let file = || "src/a.txt".to_owned();
    for (line, part) in [
        (13, Part::Kept(file(), 3)),
        (14, Part::Removed(file(), 4)),
        (15, Part::Added(file(), 4)),
        (16, Part::Kept(file(), 5)),
        (17, Part::Kept(file(), 6)),
        (19, Part::Removed(file(), 40)),
        (20, Part::Added(file(), 40)),
        (21, Part::Added(file(), 41)),
    ] {
        let shown = u32::try_from(line).unwrap_or_default();

        assert_eq!(place(line), Some((MERGE.to_owned(), shown, part)), "{line}");
    }
}

/// A line that is no line of a file is placed at its commit, by its line in
/// what git prints of the commit, and a line of a file's diff names its
/// file.
///
/// Scenario: the same stream, asked for lines of the commits' headers and
/// messages, and for lines of the diffs that are no lines of the files.
///
/// Expected behavior:
/// - the header of the merge is line 1 of what git shows of it, its author
///   line 3 and its message line 6; the message of the second commit, at
///   line 34 of the stream, is line 5 of that commit;
/// - the line `diff --git`, the line `+++` and the two lines `@@` of the
///   first file are each a part of that file's diff, and so is git's remark
///   that the last file ends with no line break;
/// - the line removed from the deleted file is at line 1 of `gone.txt`,
///   which the line `---` names, since `+++` names no file;
/// - the line added to the file whose name holds a space is at line 1 of
///   `a name.txt`, without the quotes and the tab that git writes, and at
///   line 13 of what git prints of the second commit;
/// - a line past the end of the stream, and line 0, are not returned.
#[test]
fn a_line_that_is_no_line_of_a_file_is_placed_at_its_commit() {
    for (line, shown) in [(1, 1), (3, 3), (6, 6)] {
        assert_eq!(place(line), Some((MERGE.to_owned(), shown, Part::Shown)));
    }
    assert_eq!(place(34), Some((SECOND.to_owned(), 5, Part::Shown)));
    for (line, shown) in [(8, 8), (11, 11), (12, 12), (18, 18)] {
        assert_eq!(
            place(line),
            Some((MERGE.to_owned(), shown, Part::Named("src/a.txt".to_owned()))),
            "{line}"
        );
    }
    assert_eq!(
        place(28),
        Some((
            MERGE.to_owned(),
            28,
            Part::Removed("gone.txt".to_owned(), 1)
        ))
    );
    assert_eq!(
        place(42),
        Some((
            SECOND.to_owned(),
            13,
            Part::Added("a name.txt".to_owned(), 1)
        ))
    );
    assert_eq!(
        place(43),
        Some((SECOND.to_owned(), 14, Part::Named("a name.txt".to_owned())))
    );
    assert_eq!(place(0), None);
    assert_eq!(places(STREAM, &BTreeSet::from([400])), Vec::new());
}

/// A line that stands before any commit has no place.
///
/// Scenario: a text that opens with a line of a diff, with no commit above
/// it, as no stream of git's does.
///
/// Expected behavior:
/// - the line is given back with no place, so that its finding is never
///   taken for one that the change does not add.
#[test]
fn a_line_that_stands_before_any_commit_has_no_place() {
    let stream = "+added with no commit above\ncommit 5555555555555555555555555555555555555555\n";

    assert_eq!(places(stream, &BTreeSet::from([1])), [(1, None)]);
}
