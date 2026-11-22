// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that ast-grep runs over Rust, each in its one home.
//!
//! A rule is named `rust-<fact>`. A part that reads Rust gives ast-grep the
//! rules it needs, joined by [`crate::syntax::set`], and reads each match by
//! its rule; what a fact means for a lint is that lint's to say.
//!
//! The rules of the source's own form, where a file spells `unsafe`,
//! silences a lint, brings code in, names a file of the tree or holds a
//! doc, are in [`forms`], and are named from here.

pub mod forms;

pub use forms::{
    CALLED, DOCLINE, FOLLOWED, HIDDEN, INCLUDE, JOINED, LIFTED, PATHED, RENAMED, SILENCED,
    UNFORMATTED, UNSAFE,
};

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
/// ends its path, or a `cfg_attr` whose own arguments give one. What a
/// `cfg_attr` gives is every argument after its first comma: its first
/// argument is the condition, whatever it is written as, a name, a call or
/// the literal `true`, and never makes a test.
///
/// The attribute is followed by its own name alone: a `use` that gives the
/// standard `test` another name is refused where it stands ([`RENAMED`]).
pub const TEST: &str = r"id: rust-test
language: Rust
utils:
  gives-test:
    kind: token_tree
    any:
      - has:
          kind: identifier
          regex: ^(r#)?test$
          follows: { stopBy: end, regex: '^,$' }
          not:
            precedes:
              regex: ^::$
      - has:
          kind: token_tree
          matches: gives-test
          follows:
            kind: identifier
            regex: ^(r#)?cfg_attr$
            follows: { stopBy: end, regex: '^,$' }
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
        - has: { kind: identifier, regex: ^(r#)?test$ }
        - has: { kind: scoped_identifier, has: { field: name, regex: ^(r#)?test$ } }
        - all:
            - has: { kind: identifier, regex: ^(r#)?cfg_attr$ }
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
      - has: { kind: identifier, regex: ^(r#)?path$ }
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
      - has: { kind: identifier, regex: ^(r#)?ignore$ }
      - all:
          - has: { kind: identifier, regex: ^(r#)?cfg_attr$ }
          - has: { field: arguments, has: { kind: identifier, regex: ^(r#)?(ignore|cfg)$ } }
      - all:
          - has: { kind: identifier, regex: ^(r#)?cfg$ }
          - has: { field: arguments, kind: token_tree }
  not:
    regex: ^#\[(r#)?cfg\((r#)?test\)\]$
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
      - has: { kind: identifier, regex: ^(r#)?ignore$ }
      - all:
          - has: { kind: identifier, regex: ^(r#)?cfg_attr$ }
          - has: { field: arguments, has: { kind: identifier, regex: ^(r#)?(ignore|cfg)$ } }
      - all:
          - has: { kind: identifier, regex: ^(r#)?cfg$ }
          - has: { field: arguments, kind: token_tree }
  not:
    regex: ^#!\[(r#)?cfg\((r#)?test\)\]$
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
        regex: ^(::)?((r#)?[A-Za-z0-9_]+::)*(r#)?(debug_)?assert[A-Za-z0-9_]*$
    - kind: call_expression
      has:
        field: function
        any:
          - kind: identifier
            regex: ^(r#)?assert
          - kind: scoped_identifier
            has: { field: name, regex: ^(r#)?assert }
          - kind: field_expression
            has: { field: field, regex: ^(r#)?assert }
          - kind: generic_function
            has:
              field: function
              any:
                - kind: identifier
                  regex: ^(r#)?assert
                - kind: scoped_identifier
                  has: { field: name, regex: ^(r#)?assert }
                - kind: field_expression
                  has: { field: field, regex: ^(r#)?assert }
    - kind: function_item
      follows:
        stopBy:
          not:
            any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }]
        kind: attribute_item
        has:
          kind: attribute
          any:
            - has: { kind: identifier, regex: ^(r#)?should_panic$ }
            - all:
                - has: { kind: identifier, regex: ^(r#)?cfg_attr$ }
                - has: { field: arguments, has: { kind: identifier, regex: ^(r#)?should_panic$ } }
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
            - has: { kind: identifier, regex: ^(r#)?should_panic$ }
            - has:
                field: arguments
                regex: 'expected\s*=\s*r?#*"[^"]'
                has: { kind: identifier, regex: ^(r#)?expected$ }
        - all:
            - has: { kind: identifier, regex: ^(r#)?cfg_attr$ }
            - has:
                field: arguments
                has:
                  kind: token_tree
                  regex: 'expected\s*=\s*r?#*"[^"]'
                  follows: { kind: identifier, regex: ^(r#)?should_panic$ }
                  has: { kind: identifier, regex: ^(r#)?expected$ }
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

/// Matches each item of a crate's root that is not navigation: a part of a
/// `lib.rs` or a `mod.rs` that stands directly in the file and is neither
/// doc text, a comment, a `mod` line, a re-export nor an inner `doc`
/// attribute.
///
/// A root is a file named `lib.rs` or `mod.rs`, which `files` states, and
/// each library's own source of another name, which [`root`] adds to that
/// line; a file of any other name is never matched. What is matched is a kind of
/// the grammar's items, each a part of a file of its own: a function, a
/// struct, an enum, a union, an `impl`, a trait, a `const`, a `static`, a
/// type, a macro and the call of one, a statement, an `extern` crate or
/// block; a `mod` with a body, a test module among them; a `use` with no
/// visibility, or with `pub(self)`, which is none; and an inner attribute
/// whose path is not `doc`. An outer attribute and a doc comment stand
/// beside the item they belong to, and are never matched themselves.
pub const ROOT: &str = r"id: rust-root
language: Rust
files: ['**/lib.rs', '**/mod.rs']
rule:
  inside: { kind: source_file }
  any:
    - kind: function_item
    - kind: function_signature_item
    - kind: struct_item
    - kind: enum_item
    - kind: union_item
    - kind: impl_item
    - kind: trait_item
    - kind: const_item
    - kind: static_item
    - kind: type_item
    - kind: associated_type
    - kind: macro_definition
    - kind: macro_invocation
    - kind: expression_statement
    - kind: let_declaration
    - kind: foreign_mod_item
    - kind: extern_crate_declaration
    - kind: mod_item
      has: { field: body, kind: declaration_list }
    - kind: use_declaration
      not:
        has:
          kind: visibility_modifier
          not: { regex: '^pub\s*\(\s*(r#)?self\s*\)$' }
    - kind: inner_attribute_item
      not:
        has:
          kind: attribute
          has: { kind: identifier, regex: '^(r#)?doc$' }
";

/// The globs of [`ROOT`]'s `files`, which name every root by its name.
const NAMED: &str = "files: ['**/lib.rs', '**/mod.rs']";

/// Returns [`ROOT`] with each of `sources` among its `files`, after the two
/// names of a root: each a library's own source of another name, from the
/// root of the tree, matched as the end of a copy's path, since ast-grep
/// reads a copy's path from the folder it runs in and the copies lie under
/// the target directory, each at its path from the root. Each path is
/// matched as it is spelt: a character that a glob reads, and the quote
/// that closes the text, are each written as itself. With no source it is
/// [`ROOT`].
#[must_use]
pub fn root(sources: &[String]) -> String {
    let mut files = NAMED.trim_end_matches(']').to_owned();
    for source in sources {
        files.push_str(", '**/");
        for character in source.chars() {
            match character {
                '*' | '?' | '[' | ']' | '{' | '}' => {
                    files.push('[');
                    files.push(character);
                    files.push(']');
                }
                '\'' => files.push_str("''"),
                other => files.push(other),
            }
        }
        files.push('\'');
    }
    files.push(']');
    ROOT.replacen(NAMED, &files, 1)
}
