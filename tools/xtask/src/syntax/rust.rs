// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that ast-grep runs over Rust, each in its one home.
//!
//! A rule is named `rust-<fact>`. A part that reads Rust gives ast-grep the
//! rules it needs, joined by [`crate::syntax::set`], and reads each match by
//! its rule; what a fact means for a lint is that lint's to say.

/// Matches the root of a Rust file with text, whether or not the file
/// parses, so that a file with no answer is known to have been passed over.
pub const FILE: &str = r"id: rust-file
language: Rust
rule:
  any: [{ kind: source_file }, { kind: ERROR }]
  not:
    inside:
      stopBy: end
      any: [{ kind: source_file }, { kind: ERROR }]
";

/// Matches a function under an attribute that makes a test, and whose every
/// ancestor is the file or a `mod` with a body: the compiler's harness
/// collects no other. `$NAME` is its name.
///
/// An attribute makes a test when its path ends in `test`, read by its nodes
/// and so whatever its white space or its arguments, or when it is a
/// `cfg_attr` one of whose attributes makes a test, and so on down
/// (`gives-test`, which reads the arguments of a `cfg_attr`): a `test` that
/// stands after the condition and ends its path, or a `cfg_attr` whose own
/// arguments give one. The condition of a `cfg_attr` never makes a test.
pub const TEST: &str = r"id: rust-test
language: Rust
utils:
  gives-test:
    kind: token_tree
    any:
      - has:
          kind: identifier
          regex: ^test$
          follows: { stopBy: end, kind: identifier }
          not:
            precedes:
              regex: ^::$
      - has:
          kind: token_tree
          matches: gives-test
          follows: { kind: identifier, regex: ^cfg_attr$ }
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
    has:
      kind: attribute
      any:
        - has: { kind: identifier, regex: ^test$ }
        - has: { kind: scoped_identifier, has: { field: name, regex: ^test$ } }
        - all:
            - has: { kind: identifier, regex: ^cfg_attr$ }
            - has: { field: arguments, matches: gives-test }
  not:
    inside:
      stopBy: end
      not:
        any: [{ kind: source_file }, { kind: ERROR }, { kind: mod_item }, { kind: declaration_list }]
";

/// Matches a `mod` with a body, which names what stands in it. `$NAME` is
/// its name.
pub const SCOPE: &str = r"id: rust-scope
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
";

/// Matches a `mod` without a body: one that lives in another file. `$NAME`
/// is its name.
pub const DECLARED: &str = r"id: rust-declared
language: Rust
rule:
  kind: mod_item
  not:
    has: { field: body, kind: declaration_list }
  has:
    field: name
    pattern: $NAME
";

/// Matches a `mod` without a body that does not stand in the file itself.
pub const DEEP: &str = r"id: rust-deep
language: Rust
rule:
  kind: mod_item
  not:
    has: { field: body, kind: declaration_list }
  inside:
    stopBy: end
    not:
      any: [{ kind: source_file }, { kind: ERROR }]
";

/// Matches a `#[path]` attribute with the `mod` it stands on: `$VALUE` is
/// what it names, `$ITEM` the `mod`.
pub const PATH: &str = r"id: rust-path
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
";

/// Matches an attribute `ignore`, `cfg` other than `cfg(test)`, or `cfg_attr`
/// that holds either, with what it stands on: `$ITEM` is whatever follows it
/// and its fellow attributes, an item or a statement.
pub const SKIP: &str = r"id: rust-skip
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
";

/// Matches the same attributes written as inner ones, with what they stand
/// in: `$ITEM` is the function, the `mod` or the file around them.
pub const SKIP_INNER: &str = r"id: rust-skip-inner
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
";

/// Matches what a test asserts with: a macro whose name opens with `assert`
/// or with `debug_assert`, the standard library's and any other, named alone
/// or by its path; a call of a function whose name opens with `assert`,
/// named alone, by its path or as a method, with or without its types; and
/// a function under `should_panic`.
pub const ORACLE: &str = r"id: rust-oracle
language: Rust
rule:
  any:
    - kind: macro_invocation
      has:
        field: macro
        regex: ^(::)?([A-Za-z0-9_]+::)*(debug_)?assert[A-Za-z0-9_]*$
    - kind: call_expression
      has:
        field: function
        any:
          - kind: identifier
            regex: ^assert
          - kind: scoped_identifier
            has: { field: name, regex: ^assert }
          - kind: field_expression
            has: { field: field, regex: ^assert }
          - kind: generic_function
            has:
              field: function
              any:
                - kind: identifier
                  regex: ^assert
                - kind: scoped_identifier
                  has: { field: name, regex: ^assert }
                - kind: field_expression
                  has: { field: field, regex: ^assert }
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
";

/// Matches a function whose `should_panic` states an `expected` text that is
/// not empty.
pub const EXPECTED: &str = r#"id: rust-expected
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

/// Matches each `///` line that stands above a function, with the function
/// it documents: `$ITEM` is the function, past any attribute or comment
/// between the two.
pub const DOC: &str = r"id: rust-doc
language: Rust
rule:
  kind: line_comment
  regex: ^///([^/]|$)
  precedes:
    stopBy:
      not:
        any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
    kind: function_item
    pattern: $ITEM
";

/// Matches each place where a file spells `unsafe`: a block, the modifiers
/// of a function or of a function's type, an `impl`, a trait, an `extern`
/// block with or without the word, an attribute that opens with it, and the
/// word among the tokens that a macro is given or defines. A string, a
/// comment and a name that only holds the word are none.
pub const UNSAFE: &str = r"id: rust-unsafe
language: Rust
rule:
  any:
    - kind: unsafe_block
    - kind: foreign_mod_item
    - kind: function_modifiers
      regex: \bunsafe\b
    - kind: impl_item
      regex: ^unsafe\b
    - kind: trait_item
      regex: ^(pub(\([^)]*\))?\s+)?unsafe\b
    - kind: attribute
      regex: ^unsafe\b
    - kind: token_tree
      has: { regex: ^unsafe$ }
";

/// Matches an attribute that lowers the level of the compiler's lint
/// `unsafe_code`, inner or outer: `allow`, `expect` or `warn` of it, alone
/// or among other lints, and a `cfg_attr` one of whose attributes is one, to
/// any depth (`lowers`, which reads the arguments of a `cfg_attr`).
pub const LIFTED: &str = r"id: rust-lifted
language: Rust
utils:
  lowers:
    kind: token_tree
    any:
      - has:
          kind: token_tree
          follows: { kind: identifier, regex: ^(allow|expect|warn)$ }
          has: { kind: identifier, regex: ^unsafe_code$ }
      - has:
          kind: token_tree
          matches: lowers
          follows: { kind: identifier, regex: ^cfg_attr$ }
rule:
  kind: attribute
  any:
    - all:
        - has: { kind: identifier, regex: ^(allow|expect|warn)$ }
        - has:
            field: arguments
            has: { kind: identifier, regex: ^unsafe_code$ }
    - all:
        - has: { kind: identifier, regex: ^cfg_attr$ }
        - has: { field: arguments, matches: lowers }
";

/// Matches an attribute that silences a lint in a form that Clippy does not
/// refuse: an inner `allow`; and a `cfg_attr`, inner or outer, one of whose
/// attributes is an `allow`, or an `expect` that names no `reason`, to any
/// depth (`silences`, which reads the arguments of a `cfg_attr`). The
/// condition of a `cfg_attr` is not weighed.
pub const SILENCED: &str = r"id: rust-silenced
language: Rust
utils:
  silences:
    kind: token_tree
    any:
      - has: { kind: identifier, regex: ^allow$ }
      - has:
          kind: identifier
          regex: ^expect$
          precedes:
            kind: token_tree
            not:
              has: { kind: identifier, regex: ^reason$ }
      - has:
          kind: token_tree
          matches: silences
          follows: { kind: identifier, regex: ^cfg_attr$ }
rule:
  kind: attribute
  any:
    - all:
        - has: { kind: identifier, regex: ^allow$ }
        - inside: { kind: inner_attribute_item }
    - all:
        - has: { kind: identifier, regex: ^cfg_attr$ }
        - has: { field: arguments, matches: silences }
";

/// Matches an attribute by which a file tells rustfmt to pass over an item,
/// a module or a file: `rustfmt::skip`, with or without what it names, alone
/// or given by a `cfg_attr`.
pub const UNFORMATTED: &str = r"id: rust-unformatted
language: Rust
rule:
  kind: attribute
  any:
    - has:
        kind: scoped_identifier
        regex: ^rustfmt\s*::\s*skip\b
    - all:
        - has: { kind: identifier, regex: ^cfg_attr$ }
        - has:
            field: arguments
            regex: \brustfmt\s*::\s*skip\b
";
