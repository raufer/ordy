// SPDX-License-Identifier: MIT OR Apache-2.0
use std::collections::BTreeSet;

use super::{Part, Place, read};

/// What git prints of two commits, in the form of `git log -p --text -m`:
/// a commit that edits `src/a.txt` in two places and deletes a file; and a
/// commit that adds a file whose name holds a space, with no line break at
/// its end.
const STREAM: &str = "\
commit 1111111111111111111111111111111111111111
Author: A Writer <writer@example.org>
Date:   Fri Jan 2 03:04:05 2026 +0000

    an edit

    Merge: a line of the message, which is no header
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

diff --git a/a name.txt b/a name.txt
new file mode 100644
index 0000000..4444444
--- /dev/null
+++ b/a name.txt\t
@@ -0,0 +1 @@
+added at one
\\ No newline at end of file
";

/// The two commits of [`STREAM`].
const FIRST: &str = "1111111111111111111111111111111111111111";
const SECOND: &str = "4444444444444444444444444444444444444444";

/// What git prints of a commit with two parents, once against each: against
/// the first it adds `both.txt` and line 2 of `main.txt`; against the second
/// it adds `both.txt` and `work.txt`.
const MERGE: &str = "\
commit 7777777777777777777777777777777777777777 (from 8888888888888888888888888888888888888888)
Merge: 8888888 9999999
Author: A Writer <writer@example.org>
Date:   Fri Jan 2 03:04:05 2026 +0000

    a merge

diff --git a/both.txt b/both.txt
new file mode 100644
index 0000000..1111111
--- /dev/null
+++ b/both.txt
@@ -0,0 +1 @@
+in neither parent
diff --git a/main.txt b/main.txt
index 2222222..3333333 100644
--- a/main.txt
+++ b/main.txt
@@ -1 +1,2 @@
 held by both
+held by the second parent

commit 7777777777777777777777777777777777777777 (from 9999999999999999999999999999999999999999)
Merge: 8888888 9999999
Author: A Writer <writer@example.org>
Date:   Fri Jan 2 03:04:05 2026 +0000

    a merge

diff --git a/both.txt b/both.txt
new file mode 100644
index 0000000..1111111
--- /dev/null
+++ b/both.txt
@@ -0,0 +1 @@
+in neither parent
diff --git a/work.txt b/work.txt
new file mode 100644
index 0000000..4444444
--- /dev/null
+++ b/work.txt
@@ -0,0 +1 @@
+held by the first parent
";

/// Where one line of `stream` stands: its commit, its line in what git
/// prints of that commit, and what it is.
fn place(stream: &str, line: usize) -> Option<(String, u32, Part)> {
    read(stream, &BTreeSet::from([line]))
        .placed
        .remove(&line)
        .flatten()
        .map(|place| (place.commit, place.shown, place.part))
}

/// A line of a change is placed at its file and its line there, by whether
/// the commit adds it, removes it or leaves it.
///
/// Scenario: the stream of a commit that edits `src/a.txt` in two places,
/// the first with its counts stated, the second with one count left out;
/// each line of the two changes is asked for.
///
/// Expected behavior:
/// - in the first change, from line 3 of the file: the line left as it was
///   is at 3, the line removed at 4 of the file before, the line added at 4,
///   the next line left at 5, and the line left that holds a space alone at
///   6;
/// - in the second, which states `-40 +40,2`: the line removed is at 40 of
///   the file before, and the two lines added are at 40 and 41;
/// - each names the commit, and its own line in what git prints of it.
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

        assert_eq!(
            place(STREAM, line),
            Some((FIRST.to_owned(), shown, part)),
            "{line}"
        );
    }
}

/// A line that is no line of a file is placed at its commit, by its line in
/// what git prints of the commit; a line of a file's diff names its file,
/// and the header of a change is the line above it.
///
/// Scenario: the same stream, asked for lines of the commits' headers and
/// messages, and for lines of the diffs that are no lines of the files.
///
/// Expected behavior:
/// - the header of the first commit is line 1 of what git shows of it, its
///   author line 2 and its message line 5; a line of the message that opens
///   with `Merge:` after its indent is a line of the message; the message
///   of the second commit, at line 34 of the stream, is line 5 of that
///   commit;
/// - the line `diff --git` and the line `+++` of the first file are each a
///   part of that file's diff, and so is git's remark that the last file
///   ends with no line break, which stands after its change;
/// - the two lines `@@` of the first file are each the line above a change;
/// - the line removed from the deleted file is at line 1 of `gone.txt`,
///   which the line `---` names, since `+++` names no file;
/// - the line added to the file whose name holds a space is at line 1 of
///   `a name.txt`, without the tab that git writes after such a name, and
///   at line 13 of what git prints of the second commit;
/// - a line past the end of the stream, and line 0, are not returned.
#[test]
fn a_line_that_is_no_line_of_a_file_is_placed_at_its_commit() {
    for (line, shown) in [(1, 1), (2, 2), (5, 5), (7, 7)] {
        assert_eq!(
            place(STREAM, line),
            Some((FIRST.to_owned(), shown, Part::Shown))
        );
    }
    assert_eq!(place(STREAM, 34), Some((SECOND.to_owned(), 5, Part::Shown)));
    for line in [8, 11] {
        let shown = u32::try_from(line).unwrap_or_default();
        let named = Part::Named("src/a.txt".to_owned());

        assert_eq!(place(STREAM, line), Some((FIRST.to_owned(), shown, named)));
    }
    for line in [12, 18] {
        let shown = u32::try_from(line).unwrap_or_default();
        let above = Part::Above("src/a.txt".to_owned());

        assert_eq!(place(STREAM, line), Some((FIRST.to_owned(), shown, above)));
    }
    assert_eq!(
        place(STREAM, 28),
        Some((
            FIRST.to_owned(),
            28,
            Part::Removed("gone.txt".to_owned(), 1)
        ))
    );
    assert_eq!(
        place(STREAM, 42),
        Some((
            SECOND.to_owned(),
            13,
            Part::Added("a name.txt".to_owned(), 1)
        ))
    );
    assert_eq!(
        place(STREAM, 43),
        Some((SECOND.to_owned(), 14, Part::Named("a name.txt".to_owned())))
    );
    assert_eq!(read(STREAM, &BTreeSet::from([0, 400])).placed.len(), 0);
}

/// A file's name that git prints in quotes is kept as git gives it.
///
/// Scenario: a commit adds a file whose name holds a backslash and a space,
/// and removes one whose name holds a tab. Git prints each name in quotes,
/// with the backslash doubled and the tab as `\t`, and writes a tab after
/// the closing quote of the name that holds a space.
///
/// Expected behavior:
/// - the line of each file's diff that names both sides, and the lines that
///   name one side, are placed at the name in git's quotes, with git's own
///   escapes and without the prefix of the side or the tab after the quote;
/// - the line that the commit adds and the line that it removes are placed
///   at that same name and at line 1.
#[test]
fn a_file_s_name_that_git_prints_in_quotes_is_kept_as_git_gives_it() {
    let stream = "\
commit 1111111111111111111111111111111111111111
Author: A Writer <writer@example.org>
Date:   Fri Jan 2 03:04:05 2026 +0000

    two files with odd names

diff --git \"a/dir\\\\na me.txt\" \"b/dir\\\\na me.txt\"
new file mode 100644
index 0000000..1111111
--- /dev/null
+++ \"b/dir\\\\na me.txt\"\t
@@ -0,0 +1 @@
+a line
diff --git \"a/tab\\tname.txt\" \"b/tab\\tname.txt\"
deleted file mode 100644
index 2222222..0000000
--- \"a/tab\\tname.txt\"
+++ /dev/null
@@ -1 +0,0 @@
-a line
";
    let commit = "1111111111111111111111111111111111111111";
    let backslash = r#""dir\\na me.txt""#.to_owned();
    let tab = r#""tab\tname.txt""#.to_owned();
    let at = |line: usize| place(stream, line).map(|(of, _, part)| (of, part));

    for line in [7, 11] {
        assert_eq!(
            at(line),
            Some((commit.to_owned(), Part::Named(backslash.clone())))
        );
    }
    assert_eq!(at(13), Some((commit.to_owned(), Part::Added(backslash, 1))));
    for line in [14, 17] {
        assert_eq!(
            at(line),
            Some((commit.to_owned(), Part::Named(tab.clone())))
        );
    }
    assert_eq!(at(20), Some((commit.to_owned(), Part::Removed(tab, 1))));
}

/// A line that stands before any commit has no place.
///
/// Scenario: a text that opens with a line of a diff, with no commit above
/// it, as no stream of git's does.
///
/// Expected behavior:
/// - the line is given back with no place, so that its match is never taken
///   for one that the change does not add.
#[test]
fn a_line_that_stands_before_any_commit_has_no_place() {
    let stream = "+added with no commit above\ncommit 5555555555555555555555555555555555555555\n";

    assert_eq!(
        read(stream, &BTreeSet::from([1])).placed.get(&1),
        Some(&None)
    );
}

/// A line of a message that opens with `Merge:` after its indent makes no
/// merge of its commit.
///
/// Scenario: the stream of the commit whose message holds such a line, and
/// which has one parent: the line of the message, and the three lines that
/// the commit marks as added.
///
/// Expected behavior:
/// - the line is a line of the commit's message;
/// - each of the three lines is added by the commit, and none is taken from
///   a parent: the header that names a merge's parents stands at the start
///   of its line, where no line of a message can.
#[test]
fn a_line_of_a_message_that_opens_with_merge_makes_no_merge_of_its_commit() {
    let read = read(STREAM, &BTreeSet::from([7, 15, 20, 21]));
    let at = |line: usize| -> Place {
        read.placed
            .get(&line)
            .cloned()
            .flatten()
            .expect("the line is placed")
    };

    assert_eq!(at(7).part, Part::Shown);
    for line in [15, 20, 21] {
        assert!(matches!(at(line).part, Part::Added(..)), "{line}");
        assert_eq!(
            (read.adds(&at(line)), read.takes(&at(line))),
            (true, false),
            "{line}"
        );
    }
}

/// A line that opens as the header of a change and does not close its marks
/// opens no change.
///
/// Scenario: a file's diff, written by hand, in which a line reads `@@ -1
/// +1 and no more marks`, with a line marked as added under it.
///
/// Expected behavior:
/// - the line is a part of the file's diff, and not the line above a
///   change;
/// - the marked line under it stands in no change, so it is a part of the
///   file's diff too;
/// - the commit is taken to add both: neither is read as a line of the
///   base.
#[test]
fn a_line_that_does_not_close_the_marks_of_a_change_s_header_opens_no_change() {
    let stream = "commit 5555555555555555555555555555555555555555\n\ndiff --git a/f.txt b/f.txt\n+++ b/f.txt\n@@ -1 +1 and no more marks\n+under it\n";
    let read = read(stream, &BTreeSet::from([5, 6]));

    for line in [5, 6] {
        let place = read
            .placed
            .get(&line)
            .cloned()
            .flatten()
            .expect("the line is placed");

        assert_eq!(place.part, Part::Named("f.txt".to_owned()), "{line}");
        assert!(read.adds(&place), "{line}");
    }
}

/// A line inside a change that carries no mark of one is not read as
/// added, removed or left, and the commit is taken to add it.
///
/// Scenario: a change that states two lines after it, of which the first
/// opens with a letter and the second is empty, as no change of git's
/// holds; then a line that is marked as added.
///
/// Expected behavior:
/// - the two lines are each unread, at their file;
/// - the tool takes each for a line that the commit adds, never for one of
///   the base;
/// - the change is not moved on by them: the marked line after them is the
///   first line that it adds.
#[test]
fn a_line_inside_a_change_that_carries_no_mark_is_never_taken_for_one_of_the_base() {
    let stream = "commit 5555555555555555555555555555555555555555\n\ndiff --git a/f.txt b/f.txt\n--- a/f.txt\n+++ b/f.txt\n@@ -1,2 +1,2 @@\nno mark\n\n+added\n";
    let read = read(stream, &BTreeSet::from([7, 8, 9]));
    let part = |line: usize| {
        read.placed
            .get(&line)
            .cloned()
            .flatten()
            .map(|place| place.part)
    };

    assert_eq!(part(7), Some(Part::Unread("f.txt".to_owned())));
    assert_eq!(part(8), Some(Part::Unread("f.txt".to_owned())));
    assert_eq!(part(9), Some(Part::Added("f.txt".to_owned(), 1)));
    for line in [7, 8, 9] {
        let place = read
            .placed
            .get(&line)
            .cloned()
            .flatten()
            .expect("the line is placed");

        assert!(read.adds(&place), "{line}");
    }
}

/// A commit with more than one parent adds a line only when its difference
/// against every parent adds it.
///
/// Scenario: what git prints of a commit with two parents, once against
/// each. `both.txt` is in neither parent; line 2 of `main.txt` is added
/// against the first parent alone, so the second holds it; `work.txt` is
/// added against the second alone, so the first holds it.
///
/// Expected behavior:
/// - the line of `both.txt` is added by the commit, in each of the two
///   differences, and so is the file's own diff;
/// - line 2 of `main.txt`, and the one line of `work.txt`, are each marked
///   as added and taken from a parent: the commit does not add them, and
///   nor does it add the diff of either file;
/// - a line of the commit's message is added by it, as any commit's is;
/// - a line that the commit leaves, and the line above a change, are not
///   added and not taken from a parent.
#[test]
fn a_commit_with_more_than_one_parent_adds_a_line_only_when_every_difference_adds_it() {
    let wanted: BTreeSet<usize> = (1..=45).collect();
    let read = read(MERGE, &wanted);
    let at = |line: usize| -> Place {
        read.placed
            .get(&line)
            .cloned()
            .flatten()
            .expect("the line is placed")
    };
    let merge = "7777777777777777777777777777777777777777".to_owned();

    for line in [14, 36] {
        assert_eq!(at(line).part, Part::Added("both.txt".to_owned(), 1));
        assert_eq!((read.adds(&at(line)), read.takes(&at(line))), (true, false));
    }
    for line in [9, 31] {
        assert_eq!(at(line).part, Part::Named("both.txt".to_owned()));
        assert_eq!((read.adds(&at(line)), read.takes(&at(line))), (true, false));
    }
    for (line, file, added) in [(21, "main.txt", 2), (43, "work.txt", 1)] {
        assert_eq!(at(line).part, Part::Added(file.to_owned(), added));
        assert_eq!(at(line).commit, merge);
        assert_eq!((read.adds(&at(line)), read.takes(&at(line))), (false, true));
    }
    for line in [15, 37] {
        assert!(matches!(at(line).part, Part::Named(_)));
        assert_eq!((read.adds(&at(line)), read.takes(&at(line))), (false, true));
    }
    assert_eq!(at(6).part, Part::Shown);
    assert_eq!((read.adds(&at(6)), read.takes(&at(6))), (true, false));
    for (line, part) in [
        (20, Part::Kept("main.txt".to_owned(), 1)),
        (19, Part::Above("main.txt".to_owned())),
    ] {
        assert_eq!(at(line).part, part);
        assert_eq!(
            (read.adds(&at(line)), read.takes(&at(line))),
            (false, false)
        );
    }
}
