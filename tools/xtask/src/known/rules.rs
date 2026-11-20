// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that ast-grep runs to read the facts of [`crate::known::facts`],
//! which says what each fact is.

/// The rules, each `<language>-<fact>`.
///
/// - `rust-file` matches the root of every Rust file with text, whether or
///   not the file parses, so that a file with no answer is known to have
///   been passed over.
/// - `rust-test` matches a function under a `test` attribute whose every
///   ancestor is the file or a `mod` with a body: the compiler's harness
///   collects no other.
/// - `rust-scope` matches a `mod` with a body, which names the tests in it;
///   `rust-declared` a `mod` without one; `rust-deep` such a `mod` that does
///   not stand in the file itself; `rust-path` its `#[path]`.
/// - `rust-skip` matches a skip with what it stands on: whatever follows it
///   and its fellow attributes, an item or a statement. `rust-skip-inner`
///   matches an inner one with the function, the `mod` or the file around it.
/// - `rust-oracle` and `rust-expected` match what a test asserts with.
pub const RULES: &str = r#"id: rust-file
language: Rust
rule:
  any: [{ kind: source_file }, { kind: ERROR }]
  not:
    inside:
      stopBy: end
      any: [{ kind: source_file }, { kind: ERROR }]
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
    regex: ^#\[(::)?([A-Za-z0-9_]+::)*test(\((?s:.*)\))?\]$
  not:
    inside:
      stopBy: end
      not:
        any: [{ kind: source_file }, { kind: ERROR }, { kind: mod_item }, { kind: declaration_list }]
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
id: rust-deep
language: Rust
rule:
  kind: mod_item
  not:
    has: { field: body, kind: declaration_list }
  inside:
    stopBy: end
    not:
      any: [{ kind: source_file }, { kind: ERROR }]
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
          - has: { field: arguments, has: { kind: identifier, regex: ^(ignore|cfg)$ } }
      - all:
          - has: { kind: identifier, regex: ^cfg$ }
          - has: { field: arguments, kind: token_tree }
  not:
    regex: ^#\[cfg\(test\)\]$
  precedes:
    stopBy:
      not:
        any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
    not:
      any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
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
          - has: { kind: identifier, regex: ^cfg_attr$ }
          - has: { field: arguments, has: { kind: identifier, regex: ^(ignore|cfg)$ } }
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
        regex: ^(::)?([A-Za-z0-9_]+::)*(debug_)?assert(_eq|_ne|_matches)?$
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
