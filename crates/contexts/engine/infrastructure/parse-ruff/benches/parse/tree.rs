// SPDX-License-Identifier: MIT OR Apache-2.0
//! The report on a tree: what its files are, how many the grammar admits
//! and what their facts hold, and the time of each way of reading them.
//!
//! - `cold-all`: in a fresh process, each file read from the file system
//!   and then read into its facts, on every thread, once. The file system's
//!   own cache holds what it holds: nothing here empties it.
//! - `warm`: each file read into its facts from bytes already in memory, on
//!   one thread, the best of the passes; `file-*` are the times of one file
//!   in that pass, the floor of an answer for the files a caller names.
//! - `parse`: each file read by the parser alone, on one thread, the best
//!   of the passes: what the extractor adds is `warm` less `parse`.
//! - `warm-all`: `warm` on every thread, the best of the passes.
//! - `ten-times-all`: ten copies of the tree's bytes, on every thread, once:
//!   the tree at ten times its size.
//! - `stat` and `hash`: the metadata of every file, and every file read and
//!   hashed, each on one thread, and `hash-all` the second on every thread:
//!   the floor of learning which files changed, by their times or by their
//!   bytes, before any of them is read again.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hasher as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use facts::{Cap, Facts, ParseStatus};
use ordy_parse_ruff::extract;

use crate::Faults;
use crate::measure::{all, bare, best, each, now, rate, share, spread, whole};

/// Returns every `.py` and `.pyi` file under `folder`, in the order of their
/// paths, leaving out each folder whose name opens with `.` and every
/// `__pycache__`, and following no symbolic link.
fn found(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(here) = folders.pop() {
        let entries = std::fs::read_dir(&here)
            .map_err(|error| format!("The folder `{}` cannot be read: {error}.", here.display()))?;
        for entry in entries {
            let entry = entry.map_err(|error| {
                format!("The folder `{}` cannot be read: {error}.", here.display())
            })?;
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() && !name.starts_with('.') && name != "__pycache__" {
                folders.push(path);
            } else if kind.is_file() && (name.ends_with(".py") || name.ends_with(".pyi")) {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Returns a line of the report: a name and a value, apart by a tab.
fn line(name: &str, value: impl std::fmt::Display) -> String {
    format!("{name}\t{value}\n")
}

/// Returns the lines of a time and of the files read in a second at it.
fn timed(name: &str, files: usize, took: Duration) -> String {
    line(
        &format!("{name}-seconds"),
        format!("{:.3}", took.as_secs_f64()),
    ) + &line(
        &format!("{name}-files-per-second"),
        format!("{:.0}", rate(files, took)),
    )
}

/// Returns the line of the megabytes, of 1,000,000 bytes, read in a second
/// where `bytes` took `took`.
fn megabytes(name: &str, bytes: usize, took: Duration) -> String {
    line(
        &format!("{name}-megabytes-per-second"),
        format!("{:.1}", rate(bytes, took) / 1_000_000.0),
    )
}

/// Returns the report on the tree under `folder`, with each warm way of
/// reading run `passes` times, and each place that the grammar refuses on
/// its own line where `faults` lists them.
pub(crate) fn report(folder: &Path, passes: usize, faults: Faults) -> Result<String, String> {
    let start = now();
    let paths = found(folder)?;
    let walked = start.elapsed();
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let (cold, read_files) = spread(paths.len(), threads, |at| {
        let bytes = std::fs::read(paths.get(at)?).ok()?;
        let facts = extract(&bytes);
        Some((bytes, facts))
    });
    let (files, answers): (Vec<Vec<u8>>, Vec<Facts>) = read_files.into_iter().flatten().unzip();
    if files.len() != paths.len() {
        return Err(format!(
            "{} of the {} files under `{}` could not be read.",
            paths.len() - files.len(),
            paths.len(),
            folder.display()
        ));
    }
    let count = files.len();
    let (warm, mut times) = best(passes, || {
        let times = each(&files, whole);
        (times.iter().sum(), times)
    })
    .unwrap_or_default();
    let parsed = best(passes, || (each(&files, bare).iter().sum(), ()))
        .map_or(Duration::ZERO, |(took, ())| took);
    let size = files.iter().map(Vec::len).sum::<usize>();
    let slowest = paths
        .iter()
        .zip(&times)
        .max_by_key(|(_, took)| **took)
        .map(|(path, _)| path.display().to_string());
    times.sort();
    let warm_all =
        best(passes, || (all(&files, 1, threads), ())).map_or(Duration::ZERO, |(took, ())| took);
    let ten = all(&files, 10, threads);
    let mut text = line("folder", folder.display());
    text += &line("python", "3.15");
    text += &line("files", count);
    text += &line("bytes", size);
    text += &line("threads", threads);
    text += &counts(&answers);
    text += &line("walk-seconds", format!("{:.3}", walked.as_secs_f64()));
    text += &timed("cold-all", count, cold);
    text += &timed("warm", count, warm);
    text += &megabytes("warm", size, warm);
    text += &timed("parse", count, parsed);
    text += &megabytes("parse", size, parsed);
    text += &timed("warm-all", count, warm_all);
    text += &timed("ten-times-all", count * 10, ten);
    text += &shares(&times);
    text += &line("file-max-path", slowest.unwrap_or_default());
    text += &timed("stat", count, stat(&paths)?);
    text += &timed("hash", count, hash(&paths)?);
    let (hashed, sums) = spread(count, threads, |at| {
        let mut hasher = DefaultHasher::new();
        hasher.write(&std::fs::read(paths.get(at)?).ok()?);
        Some(hasher.finish())
    });
    std::hint::black_box(sums);
    text += &timed("hash-all", count, hashed);
    text += &messages(&answers);
    if faults == Faults::Listed {
        text += &listed(&paths, &answers);
    }
    Ok(text)
}

/// Returns the lines of the times below which half, nine in ten, ninety-nine
/// in a hundred and all of `times` fall, `times` sorted from the shortest.
fn shares(times: &[Duration]) -> String {
    [
        ("file-p50-ms", 50),
        ("file-p90-ms", 90),
        ("file-p99-ms", 99),
        ("file-max-ms", 100),
    ]
    .into_iter()
    .map(|(name, at)| {
        line(
            name,
            format!("{:.3}", share(times, at).as_secs_f64() * 1000.0),
        )
    })
    .collect()
}

/// Returns how long it takes to ask the metadata of every file of `paths`.
fn stat(paths: &[PathBuf]) -> Result<Duration, String> {
    let start = now();
    for path in paths {
        std::fs::metadata(path)
            .map_err(|error| format!("The file `{}` cannot be read: {error}.", path.display()))?;
    }
    Ok(start.elapsed())
}

/// Returns how long it takes to read every file of `paths` and hash its bytes.
fn hash(paths: &[PathBuf]) -> Result<Duration, String> {
    let start = now();
    let mut hasher = DefaultHasher::new();
    for path in paths {
        let bytes = std::fs::read(path)
            .map_err(|error| format!("The file `{}` cannot be read: {error}.", path.display()))?;
        hasher.write(&bytes);
    }
    std::hint::black_box(hasher.finish());
    Ok(start.elapsed())
}

/// Returns the lines of how many files are valid, are not UTF-8, hold a
/// place that the grammar refuses, declare another encoding and hit a cap,
/// and of how many imports and definitions their facts hold.
fn counts(answers: &[Facts]) -> String {
    let (mut valid, mut not_utf8, mut invalid, mut encoded) = (0, 0, 0, 0);
    let (mut capped, mut imports, mut definitions) = (0, 0, 0);
    for answer in answers {
        match answer.header.parse {
            ParseStatus::Valid => valid += 1,
            ParseStatus::NotUtf8 { .. } => not_utf8 += 1,
            ParseStatus::Invalid(_) => invalid += 1,
            ParseStatus::Encoded { .. } => encoded += 1,
        }
        capped += usize::from(!answer.header.caps.is_empty());
        imports += answer.imports.len();
        definitions += answer.definitions.len();
    }
    line("valid", valid)
        + &line("not-utf8", not_utf8)
        + &line("invalid", invalid)
        + &line("encoded", encoded)
        + &line("capped", capped)
        + &line("imports", imports)
        + &line("definitions", definitions)
}

/// Returns a line for each distinct message of the places that the grammar
/// refuses, with how many places say it, the most said first.
fn messages(answers: &[Facts]) -> String {
    let mut said: BTreeMap<&str, usize> = BTreeMap::new();
    for answer in answers {
        if let ParseStatus::Invalid(places) = &answer.header.parse {
            for place in places {
                *said.entry(place.message.as_str()).or_default() += 1;
            }
        }
    }
    let mut ranked: Vec<_> = said.into_iter().collect();
    ranked.sort_by(|(one, many), (other, more)| more.cmp(many).then(one.cmp(other)));
    ranked
        .into_iter()
        .fold(String::new(), |mut text, (message, many)| {
            let _ = writeln!(text, "message\t{many}\t{message}");
            text
        })
}

/// Returns a line for each place that the grammar refuses and for each cap,
/// with its file and its line, and one for each file that is not UTF-8 or
/// that declares another encoding.
fn listed(paths: &[PathBuf], answers: &[Facts]) -> String {
    let mut text = String::new();
    for (path, answer) in paths.iter().zip(answers) {
        match &answer.header.parse {
            ParseStatus::Valid => {}
            ParseStatus::NotUtf8 { offset } => {
                let _ = writeln!(text, "fault\t{}\tbyte {offset}\tnot-utf8", path.display());
            }
            ParseStatus::Encoded { encoding } => {
                let _ = writeln!(text, "fault\t{}\t{encoding}\tencoded", path.display());
            }
            ParseStatus::Invalid(places) => {
                for place in places {
                    let _ = writeln!(
                        text,
                        "fault\t{}:{}\t{}",
                        path.display(),
                        place.line,
                        place.message
                    );
                }
            }
        }
        for cap in &answer.header.caps {
            match cap {
                Cap::Depth { bound, line } => {
                    let _ = writeln!(
                        text,
                        "fault\t{}:{line}\tnested deeper than {bound}",
                        path.display()
                    );
                }
            }
        }
    }
    text
}
