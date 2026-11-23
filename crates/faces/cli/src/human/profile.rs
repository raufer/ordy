// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a profile: the few lines that a person reads, made from the output alone.

use std::fmt::Write as _;

use formats::{Listed, Outcome, Output, Profile, Revision, plain};

/// How many files of one list the rendering shows, at most.
const SHOWN: usize = 10;

/// Returns `number` with a comma between each three of its digits, counted from the right.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut written = String::with_capacity(digits.len() + digits.len() / 3);
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            written.push(',');
        }
        written.push(digit);
    }
    written
}

/// Returns `number` and what it counts: `one` for 1, and `many` for any other number.
fn counted(number: u64, one: &str, many: &str) -> String {
    let what = if number == 1 { one } else { many };
    format!("{} {what}", grouped(number))
}

/// Writes the paths of `listed` to `text`, each on a line of its own after `margin`, the first [`SHOWN`] at most, and then how many more the list counts.
fn list(text: &mut String, margin: &str, listed: &Listed) {
    let mut shown = 0_u64;
    for path in listed.files().iter().take(SHOWN) {
        text.push_str(margin);
        text.push_str(&plain(path));
        text.push('\n');
        shown += 1;
    }
    let more = listed.total().saturating_sub(shown);
    if more > 0 {
        // A `String` takes every write, so this cannot fail.
        let _ = writeln!(text, "{margin}… and {} more", grouped(more));
    }
}

/// Returns what `profile` says of its cycles, as the first line says it: none, one with its size, or how many with the size of the largest.
///
/// A profile that was read states the point `at-import` under `when`, since the reader refuses any other: its cycles follow the edges that load at import.
fn cycles(profile: &Profile) -> String {
    match (&profile.cycles.largest, profile.cycles.count) {
        (None, _) => "no cycle at import".to_owned(),
        (Some(largest), 1) => format!(
            "1 cycle at import, of {}",
            counted(largest.total(), "file", "files")
        ),
        (Some(largest), count) => format!(
            "{} cycles at import, the largest of {}",
            grouped(count),
            counted(largest.total(), "file", "files")
        ),
    }
}

/// Returns the rendering of `output` when it is a result that reads as a profile, and `None` for any other output.
///
/// The first line says how many files the graph holds, how many cycles at
/// import and the size of the largest. The lines under it give the files
/// of each kind, the files of the largest cycle, what was not read, what
/// was left out, the files whose statements of roots were not read, which
/// state of the files was read and what wrote the profile, and the
/// commands that may follow. Each path is written as the rendering
/// writes a text: no control character raw.
pub(crate) fn rendering(output: &Output) -> Option<String> {
    let Outcome::Result { result, .. } = output.outcome() else {
        return None;
    };
    let profile = Profile::read(result).ok()?;
    let files = profile.files.source.saturating_add(profile.files.test);
    let mut text = format!(
        "{}, {}\n  {}, {}\n",
        counted(files, "file", "files"),
        cycles(&profile),
        counted(profile.files.source, "source file", "source files"),
        counted(profile.files.test, "test file", "test files"),
    );
    if let Some(largest) = &profile.cycles.largest {
        text.push_str("  the largest cycle:\n");
        list(&mut text, "    ", largest);
    }
    let unread = &profile.unread;
    // A `String` takes every write, so neither this nor the label's below can fail.
    let _ = writeln!(
        text,
        "  not read: {}, {}, {}",
        counted(
            unread.not_admitted.total(),
            "file that the grammar does not admit",
            "files that the grammar does not admit"
        ),
        counted(
            unread.capped.total(),
            "file with a statement left out at a cap",
            "files with a statement left out at a cap"
        ),
        counted(unread.missing_imports, "missing import", "missing imports"),
    );
    for (label, listed) in [
        ("not admitted", &unread.not_admitted),
        ("with a statement left out at a cap", &unread.capped),
    ] {
        if listed.total() > 0 {
            let _ = writeln!(text, "  {label}:");
            list(&mut text, "    ", listed);
        }
    }
    let left_out = &unread.left_out;
    let _ = writeln!(
        text,
        "  left out: {}, {}, {}",
        counted(left_out.links.total(), "link", "links"),
        counted(left_out.nested.total(), "nested tree", "nested trees"),
        counted(
            left_out.not_text.total(),
            "file whose path is no text",
            "files whose path is no text"
        ),
    );
    let stated = &unread.stated_roots;
    let in_files = counted(stated.total(), "file", "files");
    if stated.total() > 0 {
        let _ = writeln!(text, "  stated roots not read, in {in_files}:");
        list(&mut text, "    ", stated);
    } else {
        let _ = writeln!(text, "  stated roots not read, in {in_files}");
    }
    let read = match &profile.revision {
        Revision::Fixed { id } => format!("the revision {}", plain(id)),
        Revision::Working => "the files as they stand".to_owned(),
    };
    let _ = writeln!(text, "  read from {read}, by {}", plain(&profile.producer));
    for (place, next) in output.next_actions().iter().enumerate() {
        let lead = if place == 0 { "try   " } else { "      " };
        text.push_str(lead);
        text.push_str(&plain(&next.command));
        text.push('\n');
    }
    Some(text)
}
