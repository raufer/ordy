// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering of a profile: the few lines that a person reads, made from the output alone.

use std::fmt::Write as _;

use formats::{Bounded, Listed, Outcome, Output, Profile, Revision, RootSource, Why, plain};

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

/// Writes the items of `bounded` to `text`, each as `item` writes it on a line of its own after `margin`, the first [`SHOWN`] at most, and then how many more the list counts.
fn items<T>(text: &mut String, margin: &str, bounded: &Bounded<T>, item: impl Fn(&T) -> String) {
    let mut shown = 0_u64;
    for each in bounded.items().iter().take(SHOWN) {
        text.push_str(margin);
        text.push_str(&item(each));
        text.push('\n');
        shown += 1;
    }
    let more = bounded.total().saturating_sub(shown);
    if more > 0 {
        // A `String` takes every write, so this cannot fail.
        let _ = writeln!(text, "{margin}… and {} more", grouped(more));
    }
}

/// Writes the roots that `profile` was read under, each with how it was found; the stated roots dropped, each with the file that states it, the path judged for it where that is not the root itself, and why; and the projects passed over, each with why.
fn roots(text: &mut String, profile: &Profile) {
    let roots = &profile.roots;
    if roots.used.total() == 0 {
        text.push_str("  roots: none\n");
    } else {
        text.push_str("  roots:\n");
    }
    items(text, "    ", &roots.used, |root| {
        let source = match &root.source {
            RootSource::Given => "given".to_owned(),
            RootSource::Stated { file } => format!("stated by {}", plain(file)),
            RootSource::Inferred => "inferred".to_owned(),
        };
        format!("{}, {source}", plain(&root.folder))
    });
    if roots.dropped.total() > 0 {
        text.push_str("  dropped:\n");
        items(text, "    ", &roots.dropped, |dropped| {
            let (folder, file) = (plain(&dropped.folder), plain(&dropped.file));
            match &dropped.judged {
                None => format!("{folder}, stated by {file}, holds no file of the codebase"),
                Some(judged) => format!(
                    "{folder}, stated by {file} through {}, which holds no file of the codebase",
                    plain(judged)
                ),
            }
        });
    }
    if roots.passed_over.total() > 0 {
        text.push_str("  passed over:\n");
        items(text, "    ", &roots.passed_over, |passed| {
            let why = match &passed.why {
                Why::Form => "a form that is not read".to_owned(),
                Why::Invalid { detail } => format!("invalid: {}", plain(detail)),
            };
            format!("{}, {why}", plain(&passed.file))
        });
    }
}

/// Writes what the statements of `profile` name outside the graph: the external packages, the most named first, each that the profile marks said to be of the standard library, and the missing imports.
fn imports(text: &mut String, profile: &Profile) {
    let imports = &profile.imports;
    // A `String` takes every write, so this cannot fail.
    let _ = writeln!(
        text,
        "  imports: {} into {}, {} writing {}",
        counted(imports.external.statements, "statement", "statements"),
        counted(
            imports.external.packages.total(),
            "external package",
            "external packages"
        ),
        counted(imports.missing.statements, "statement", "statements"),
        counted(imports.missing.names, "missing import", "missing imports"),
    );
    if imports.external.packages.total() > 0 {
        text.push_str("  external packages:\n");
        items(text, "    ", &imports.external.packages, |package| {
            let library = if package.standard_library {
                ", standard library"
            } else {
                ""
            };
            format!(
                "{}, {}{library}",
                plain(&package.name),
                counted(package.statements, "statement", "statements")
            )
        });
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
/// of each kind, the files of the largest cycle, the cycles that only
/// possible edges close with the files of their largest, the roots, the
/// roots dropped and the projects passed over, what the
/// statements name outside the graph, what was not read whole, what was
/// left out, which state of the files was read and what wrote the
/// profile, and the commands that may follow. Each path is written as the
/// rendering writes a text: no control character raw.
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
    let possible = &profile.cycles.possible;
    // A `String` takes every write, so neither this nor the writes below can fail.
    match &possible.largest {
        None => text.push_str("  no cycle that only possible edges close\n"),
        Some(largest) => {
            let size = counted(largest.total(), "file", "files");
            let _ = if possible.count == 1 {
                writeln!(text, "  1 cycle that only possible edges close, of {size}:")
            } else {
                writeln!(
                    text,
                    "  {} cycles that only possible edges close, the largest of {size}:",
                    grouped(possible.count)
                )
            };
            list(&mut text, "    ", largest);
        }
    }
    roots(&mut text, &profile);
    imports(&mut text, &profile);
    let unread = &profile.unread;
    let _ = writeln!(
        text,
        "  not read whole: {}, {}",
        counted(
            unread.not_admitted.total(),
            "file not admitted",
            "files not admitted"
        ),
        counted(unread.capped.total(), "file capped", "files capped"),
    );
    for (label, listed) in [
        ("not admitted", &unread.not_admitted),
        ("capped", &unread.capped),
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
