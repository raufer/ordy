// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `TEST-016` knows of the tests in a file: each test's name, its line,
//! how many oracles it holds and the skips it stands under; and each `mod`
//! that the file declares in another file. The facts come from ast-grep, the
//! tree's one reader of syntax, run with the rules of [`RULES`] over a copy
//! of the base's and of the change's text of each file.
//!
//! - **A test** is a Rust function under an attribute `#[test]` or
//!   `#[<path>::test]`, with or without arguments, which may span lines. Its
//!   name is the `mod`s around it and its own name, joined with `::`.
//! - **An oracle** is what a test asserts with: an `assert!`, `assert_eq!`,
//!   `assert_ne!` or `assert_matches!` (or its `debug_` form), named alone or
//!   by its path, in its body; `#[should_panic]`; and its `expected`, when
//!   that is not the empty text.
//! - **A skip** is an attribute `#[ignore]`, `#[cfg_attr(…, ignore)]` or
//!   `#[cfg(…)]` other than `#[cfg(test)]`, on the test or on a `mod` that
//!   holds it, or as an inner attribute (`#![…]`) of the test, of such a
//!   `mod` or of the file. A test is skipped by each skip whose item holds
//!   it, and each is known by its text: a test under a skip whose text the
//!   base does not hold is skipped by the change, and one that loses a skip
//!   is not.
//! - **A declared `mod`** is `mod <name>;`: the tests of the file it names
//!   are compiled only while it stands and under no skip. Its file is
//!   `<name>.rs` or `<name>/mod.rs`, beside the declaring file when that is
//!   `mod.rs`, `lib.rs` or `main.rs`, else in the folder of the declaring
//!   file's own name, or beside it when that folder holds neither; and the
//!   file that its `#[path]` names, from the declaring file's folder.
//! - **An attribute** is read by its syntax, not its text: its own name, or a
//!   name among the arguments of `cfg_attr`, and `expected` among the
//!   arguments of `should_panic`. So each is read on one line or several,
//!   with a reason or not, and under `cfg_attr` with any number of arguments;
//!   and a name inside a string, a comment or a longer word is none.
//!
//! **What a reader of syntax does not see,** and `TEST-016` therefore does
//! not hold: an assertion made weaker while their count stays; a `return`
//! before the assertions; an assertion written among another macro's
//! arguments, which are not parsed; a test or a `mod` that a macro writes; a
//! doc test; a `cfg` whose condition is made false elsewhere, as by a
//! feature; a test target that a manifest stops naming; and a `mod` declared
//! inside a `mod` that has a body, whose file lies deeper.

use std::collections::BTreeMap;

use serde_json::Value;

/// The rules that ast-grep runs to read the facts, each `<language>-<fact>`.
/// `rust-file` matches once in every Rust file with text, so that a file with
/// no answer is known to have been passed over.
pub const RULES: &str = r#"id: rust-file
language: Rust
rule:
  kind: source_file
---
id: rust-test
language: Rust
rule:
  kind: function_item
  has:
    field: name
    pattern: $NAME
  follows:
    stopBy:
      not:
        any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
    kind: attribute_item
    regex: ^#\[([A-Za-z0-9_]+::)*test(\((?s:.*)\))?\]$
---
id: rust-scope
language: Rust
rule:
  kind: mod_item
  has:
    field: body
    kind: declaration_list
  all:
    - has:
        field: name
        pattern: $NAME
---
id: rust-declared
language: Rust
rule:
  kind: mod_item
  not:
    has: { field: body, kind: declaration_list }
  has:
    field: name
    pattern: $NAME
---
id: rust-path
language: Rust
rule:
  kind: attribute_item
  has:
    kind: attribute
    all:
      - has: { kind: identifier, regex: ^path$ }
      - has: { field: value, pattern: $VALUE }
  precedes:
    stopBy:
      not:
        any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
    kind: mod_item
    pattern: $ITEM
---
id: rust-skip
language: Rust
rule:
  kind: attribute_item
  has:
    kind: attribute
    any:
      - has: { kind: identifier, regex: ^ignore$ }
      - all:
          - has: { kind: identifier, regex: ^cfg_attr$ }
          - has: { field: arguments, has: { kind: identifier, regex: ^ignore$ } }
      - all:
          - has: { kind: identifier, regex: ^cfg$ }
          - has: { field: arguments, kind: token_tree }
  not:
    regex: ^#\[cfg\(test\)\]$
  precedes:
    stopBy:
      not:
        any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
    any: [{ kind: function_item }, { kind: mod_item }]
    pattern: $ITEM
---
id: rust-skip-inner
language: Rust
rule:
  kind: inner_attribute_item
  has:
    kind: attribute
    any:
      - has: { kind: identifier, regex: ^ignore$ }
      - all:
          - has: { kind: identifier, regex: ^cfg$ }
          - has: { field: arguments, kind: token_tree }
  not:
    regex: ^#!\[cfg\(test\)\]$
  inside:
    stopBy:
      any: [{ kind: function_item }, { kind: mod_item }, { kind: source_file }]
    any: [{ kind: function_item }, { kind: mod_item }, { kind: source_file }]
    pattern: $ITEM
---
id: rust-oracle
language: Rust
rule:
  any:
    - kind: macro_invocation
      has:
        field: macro
        regex: ^([A-Za-z0-9_]+::)*(debug_)?assert(_eq|_ne|_matches)?$
    - kind: function_item
      follows:
        stopBy:
          not:
            any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
        kind: attribute_item
        has:
          kind: attribute
          any:
            - has: { kind: identifier, regex: ^should_panic$ }
            - all:
                - has: { kind: identifier, regex: ^cfg_attr$ }
                - has: { field: arguments, has: { kind: identifier, regex: ^should_panic$ } }
---
id: rust-expected
language: Rust
rule:
  kind: function_item
  follows:
    stopBy:
      not:
        any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
    kind: attribute_item
    has:
      kind: attribute
      any:
        - all:
            - has: { kind: identifier, regex: ^should_panic$ }
            - has:
                field: arguments
                regex: 'expected\s*=\s*r?#*"[^"]'
                has: { kind: identifier, regex: ^expected$ }
        - all:
            - has: { kind: identifier, regex: ^cfg_attr$ }
            - has:
                field: arguments
                has:
                  kind: token_tree
                  regex: 'expected\s*=\s*r?#*"[^"]'
                  follows: { kind: identifier, regex: ^should_panic$ }
                  has: { kind: identifier, regex: ^expected$ }
"#;

/// Holds what one test promises.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Test {
    /// Its name in its file: the `mod`s around it and its own name, joined
    /// with `::`.
    pub name: String,
    /// The line of its `fn`, counted from 1.
    pub line: u32,
    /// How many oracles it holds.
    pub oracles: usize,
    /// The text of each skip it stands under, sorted, each once.
    pub skips: Vec<String>,
}

/// Holds one `mod <name>;` of a file: a `mod` that lives in another file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declared {
    /// Its name.
    pub name: String,
    /// Its line, counted from 1.
    pub line: u32,
    /// Whether a `mod` with a body holds it.
    pub nested: bool,
    /// What its `#[path]` names, when it has one.
    pub path: Option<String>,
    /// The text of each skip it stands under, sorted, each once.
    pub skips: Vec<String>,
}

/// Holds the facts of one file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// Its tests, in the order of their lines.
    pub tests: Vec<Test>,
    /// The `mod`s it declares in other files, in the order of their lines.
    pub declared: Vec<Declared>,
}

/// One match of a rule.
#[derive(Clone, Debug)]
struct Match {
    rule: String,
    start: u64,
    end: u64,
    line: u32,
    name: String,
    text: String,
    item: Option<(u64, u64)>,
    value: Option<String>,
}

impl Match {
    fn holds(&self, start: u64, end: u64) -> bool {
        self.start <= start && end <= self.end
    }

    fn is(&self, fact: &str) -> bool {
        self.rule
            .split_once('-')
            .is_some_and(|(_, own)| own == fact)
    }
}

/// Returns the facts of each file that `ast-grep scan --json=stream` answered
/// for, by the file as ast-grep printed it. A file that is not here was not
/// read: none of its text matched `rust-file`.
#[must_use]
pub fn read(stdout: &str) -> BTreeMap<String, Facts> {
    let mut files: BTreeMap<String, Vec<Match>> = BTreeMap::new();
    for found in stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        if let Some((file, found)) = matched(&found) {
            files.entry(file).or_default().push(found);
        }
    }
    files
        .into_iter()
        .filter(|(_, matches)| matches.iter().any(|found| found.is("file")))
        .map(|(file, matches)| (file, of_file(&matches)))
        .collect()
}

/// Reads one match, with the file it is in.
fn matched(found: &Value) -> Option<(String, Match)> {
    let at = |path: &[&str]| path.iter().try_fold(found, |value, key| value.get(key));
    let text = |path: &[&str]| at(path).and_then(Value::as_str).map(str::to_owned);
    let number = |path: &[&str]| at(path).and_then(Value::as_u64);
    let variable = |name: &str, key: &str| {
        number(&["metaVariables", "single", name, "range", "byteOffset", key])
    };
    let line = number(&["range", "start", "line"])?;
    Some((
        text(&["file"])?,
        Match {
            rule: text(&["ruleId"])?,
            start: number(&["range", "byteOffset", "start"])?,
            end: number(&["range", "byteOffset", "end"])?,
            // ast-grep counts lines from 0.
            line: u32::try_from(line + 1).unwrap_or(u32::MAX),
            name: text(&["metaVariables", "single", "NAME", "text"]).unwrap_or_default(),
            text: text(&["text"]).unwrap_or_default(),
            item: variable("ITEM", "start").zip(variable("ITEM", "end")),
            value: text(&["metaVariables", "single", "VALUE", "text"]),
        },
    ))
}

/// The facts of one file, from its matches.
fn of_file(matches: &[Match]) -> Facts {
    let skips = |start: u64, end: u64| {
        let mut found: Vec<String> = matches
            .iter()
            .filter(|skip| skip.is("skip") || skip.is("skip-inner"))
            .filter(|skip| {
                skip.item
                    .is_some_and(|(from, to)| from <= start && end <= to)
            })
            .map(|skip| skip.text.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect();
        found.sort();
        found.dedup();
        found
    };
    let scopes = |inner: &Match| {
        let mut found: Vec<&Match> = matches
            .iter()
            .filter(|scope| scope.is("scope") && scope.holds(inner.start, inner.end))
            .collect();
        found.sort_by_key(|scope| scope.start);
        found
    };
    let mut tests: Vec<Test> = matches
        .iter()
        .filter(|found| found.is("test"))
        .map(|test| {
            let mut names: Vec<&str> = scopes(test)
                .iter()
                .map(|scope| scope.name.as_str())
                .collect();
            names.push(&test.name);
            Test {
                name: names.join("::"),
                line: test.line,
                oracles: matches
                    .iter()
                    .filter(|oracle| oracle.is("oracle") || oracle.is("expected"))
                    .filter(|oracle| test.holds(oracle.start, oracle.end))
                    .count(),
                skips: skips(test.start, test.end),
            }
        })
        .collect();
    tests.sort_by_key(|test| test.line);
    let mut declared: Vec<Declared> = matches
        .iter()
        .filter(|found| found.is("declared"))
        .map(|found| Declared {
            name: found.name.clone(),
            line: found.line,
            nested: !scopes(found).is_empty(),
            path: matches
                .iter()
                .filter(|path| path.is("path") && path.item == Some((found.start, found.end)))
                .find_map(|path| path.value.as_deref())
                .map(|value| value.trim_matches('"').to_owned()),
            skips: skips(found.start, found.end),
        })
        .collect();
    declared.sort_by_key(|found| found.line);
    Facts { tests, declared }
}
