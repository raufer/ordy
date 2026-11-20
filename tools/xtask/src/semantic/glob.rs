// SPDX-License-Identifier: MIT OR Apache-2.0
//! The globs of a rule's `where` and `except`, as the tool reads them.
//!
//! A glob is matched against a path from the repository's root, part by part:
//! `**` stands for any number of parts, none among them; within a part `*`
//! stands for any run of characters and `?` for one. `{a,b}` stands for
//! each of its alternatives in turn, and holds no braces of its own.
//! Nothing else is a pattern: a glob that holds `[`, `!` or `\`, or braces
//! that do not pair, is one this reader does not read ([`reads`]), and its
//! rule is a finding, so that the tool never decides what a rule covers by
//! a form it would read otherwise than perch.

/// Returns whether this reader reads `glob`: it holds a part, its braces
/// pair and hold no braces, and it holds none of the characters of a form
/// that this reader does not match.
#[must_use]
pub fn reads(glob: &str) -> bool {
    let mut open = false;
    for character in glob.chars() {
        match (character, open) {
            ('{', false) => open = true,
            ('}', true) => open = false,
            ('{' | '}', _) => return false,
            (_, _) => {}
        }
    }
    !open && !glob.is_empty() && !glob.contains(['[', ']', '!', '\\']) && !glob.contains("***")
}

/// Returns whether `glob` matches `path`, a path from the repository's root
/// with `/` between its parts.
#[must_use]
pub fn matches(glob: &str, path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    alternatives(glob).iter().any(|glob| {
        let pattern: Vec<&str> = glob.split('/').collect();
        parts_match(&pattern, &parts)
    })
}

/// Returns `glob` once for each choice among the alternatives of its
/// braces: `a/{b,c}/*.{rs,py}` gives four globs with no brace.
fn alternatives(glob: &str) -> Vec<String> {
    let Some((before, rest)) = glob.split_once('{') else {
        return vec![glob.to_owned()];
    };
    let Some((choices, after)) = rest.split_once('}') else {
        return vec![glob.to_owned()];
    };
    let rest = alternatives(after);
    choices
        .split(',')
        .flat_map(|choice| {
            rest.iter()
                .map(move |after| format!("{before}{choice}{after}"))
        })
        .collect()
}

/// Whether the parts of a glob match the parts of a path, `**` standing for
/// any number of parts.
fn parts_match(pattern: &[&str], parts: &[&str]) -> bool {
    match pattern.split_first() {
        None => parts.is_empty(),
        Some((&"**", rest)) => {
            (0..=parts.len()).any(|skipped| parts_match(rest, parts.get(skipped..).unwrap_or(&[])))
        }
        Some((first, rest)) => parts.split_first().is_some_and(|(part, others)| {
            part_matches(first.as_bytes(), part.as_bytes()) && parts_match(rest, others)
        }),
    }
}

/// Whether one part of a glob matches one part of a path, byte for byte, `*`
/// standing for any run of bytes and `?` for one.
fn part_matches(pattern: &[u8], part: &[u8]) -> bool {
    match pattern.split_first() {
        None => part.is_empty(),
        Some((b'*', rest)) => {
            (0..=part.len()).any(|taken| part_matches(rest, part.get(taken..).unwrap_or(&[])))
        }
        Some((b'?', rest)) => part
            .split_first()
            .is_some_and(|(_, others)| part_matches(rest, others)),
        Some((byte, rest)) => part
            .split_first()
            .is_some_and(|(first, others)| first == byte && part_matches(rest, others)),
    }
}

#[cfg(test)]
mod tests {
    use super::{matches, reads};

    /// `**` stands for any number of parts, none among them.
    ///
    /// Scenario: the globs `crates/faces/**`, `**/*.rs` and `**` are matched
    /// against paths at several depths.
    ///
    /// Expected behavior:
    /// - `crates/faces/**` matches a file directly under the folder, and one
    ///   three folders below it;
    /// - it does not match a file of the folder beside it, `crates/formats`;
    /// - `**/*.rs` matches a Rust file at the root, and one four folders down;
    /// - `**/*.rs` does not match a Python file;
    /// - `**` matches a file at the root.
    #[test]
    fn two_stars_stand_for_any_number_of_parts() {
        assert!(matches("crates/faces/**", "crates/faces/AGENTS.md"));
        assert!(matches(
            "crates/faces/**",
            "crates/faces/cli/src/answer/run.rs"
        ));
        assert!(!matches("crates/faces/**", "crates/formats/src/lib.rs"));
        assert!(matches("**/*.rs", "build.rs"));
        assert!(matches("**/*.rs", "tools/xtask/src/semantic/glob.rs"));
        assert!(!matches("**/*.rs", "python/tests/test_version.py"));
        assert!(matches("**", "README.md"));
    }

    /// Within a part, `*` stands for any run of characters and `?` for one,
    /// and neither crosses a `/`.
    ///
    /// Scenario: the globs `python/tests/test_*.py`, `src/?.rs` and `src/*`
    /// are matched against paths in and below their folders.
    ///
    /// Expected behavior:
    /// - `python/tests/test_*.py` matches `python/tests/test_version.py`;
    /// - it does not match a test one folder down, nor `conftest.py` beside it;
    /// - `src/?.rs` matches `src/a.rs`, and not `src/ab.rs`;
    /// - `src/*` matches `src/lib.rs`, and not `src/map/mod.rs`;
    /// - a glob with no pattern matches its own path alone.
    #[test]
    fn one_star_and_a_question_mark_stay_within_a_part() {
        assert!(matches(
            "python/tests/test_*.py",
            "python/tests/test_version.py"
        ));
        assert!(!matches(
            "python/tests/test_*.py",
            "python/tests/deep/test_version.py"
        ));
        assert!(!matches(
            "python/tests/test_*.py",
            "python/tests/conftest.py"
        ));
        assert!(matches("src/?.rs", "src/a.rs"));
        assert!(!matches("src/?.rs", "src/ab.rs"));
        assert!(matches("src/*", "src/lib.rs"));
        assert!(!matches("src/*", "src/map/mod.rs"));
        assert!(matches("perch.yaml", "perch.yaml"));
        assert!(!matches("perch.yaml", "tools/perch.yaml"));
    }

    /// Braces stand for each of their alternatives in turn.
    ///
    /// Scenario: the globs `**/*.{rs,py}` and
    /// `crates/faces/**/{tests.rs,tests/**}` are matched against paths.
    ///
    /// Expected behavior:
    /// - `**/*.{rs,py}` matches a Rust file and a Python file, and not a
    ///   document;
    /// - the second matches `tests.rs` in a folder of the face, and a file
    ///   under a folder `tests` there;
    /// - it does not match another file of the face.
    #[test]
    fn braces_stand_for_each_of_their_alternatives_in_turn() {
        assert!(matches("**/*.{rs,py}", "tools/xtask/src/lib.rs"));
        assert!(matches("**/*.{rs,py}", "python/tests/test_version.py"));
        assert!(!matches("**/*.{rs,py}", "docs/spec/output.md"));
        let tests = "crates/faces/**/{tests.rs,tests/**}";
        assert!(matches(tests, "crates/faces/cli/src/answer/tests.rs"));
        assert!(matches(tests, "crates/faces/cli/tests/it/census.rs"));
        assert!(!matches(tests, "crates/faces/cli/src/answer/run.rs"));
    }

    /// A glob in a form that this reader does not match is not read.
    ///
    /// Scenario: the members are one glob for each form that this reader
    /// refuses: a set of characters, opened and closed, a negation, an
    /// escape, a run of three stars, a brace that is not closed, one that
    /// is not opened, braces inside braces, and the empty glob; beside
    /// them, three globs that it reads.
    ///
    /// Expected behavior:
    /// - each of the nine refused globs is not read;
    /// - `crates/**/*.rs`, `python/tests/test_?.py` and `**/*.{rs,py}` are
    ///   read.
    #[test]
    fn a_glob_in_another_form_is_not_read() {
        for glob in [
            "src/[ab.rs",
            "src/ab].rs",
            "!src/**",
            "src/\\*.rs",
            "src/***",
            "src/{a,b.rs",
            "src/a,b}.rs",
            "src/{a,{b,c}}.rs",
            "",
        ] {
            assert!(!reads(glob), "{glob}");
        }
        assert!(reads("crates/**/*.rs"));
        assert!(reads("python/tests/test_?.py"));
        assert!(reads("**/*.{rs,py}"));
    }
}
