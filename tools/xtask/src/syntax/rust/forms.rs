// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that ast-grep runs over Rust for the form of the source
//! itself: where a file spells `unsafe` or lowers its refusal, where it
//! silences a lint, where it brings code into a crate, where it names a
//! file of the tree, and the lines of its docs. Each is named
//! `rust-<fact>`, as every rule of [`crate::syntax::rust`] is, and is named
//! from there.

/// Matches each place where a file spells `unsafe`: a block, an `extern`
/// block with or without the word, and the keyword as a part of a function's
/// or a function type's modifiers, of an `impl`, a trait, a `mod`, a field,
/// an attribute, or the tokens that a macro is given or defines. A string, a
/// comment and a name that only holds the word are none.
pub const UNSAFE: &str = r"id: rust-unsafe
language: Rust
rule:
  any:
    - kind: unsafe_block
    - kind: foreign_mod_item
    - any:
        - kind: function_modifiers
        - kind: impl_item
        - kind: trait_item
        - kind: mod_item
        - kind: field_declaration
        - kind: attribute
        - kind: token_tree
        - kind: ERROR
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
          follows: { kind: identifier, regex: ^(r#)?(allow|expect|warn)$ }
          has: { kind: identifier, regex: ^(r#)?unsafe_code$ }
      - has:
          kind: token_tree
          matches: lowers
          follows: { kind: identifier, regex: ^(r#)?cfg_attr$ }
rule:
  kind: attribute
  any:
    - all:
        - has: { kind: identifier, regex: ^(r#)?(allow|expect|warn)$ }
        - has:
            field: arguments
            has: { kind: identifier, regex: ^(r#)?unsafe_code$ }
    - all:
        - has: { kind: identifier, regex: ^(r#)?cfg_attr$ }
        - has: { field: arguments, matches: lowers }
";

/// Matches an attribute that silences a lint in another form than an
/// `expect` with its reason, wherever it stands, inner or outer: an `allow`;
/// an `expect` that names no reason (`reasoned`: after `reason =`, a string
/// with a letter or a digit, of any script, in what is left of it once its
/// escapes are taken out, the string being the one that the parser reads,
/// plain or raw, to its own end); and a `cfg_attr` one of
/// whose attributes is either, to any depth (`silences`, which reads the
/// arguments of a `cfg_attr` after its first comma). The first argument of a
/// `cfg_attr` is its condition, whatever it is written as: it is never read
/// as an attribute, and is not weighed.
pub const SILENCED: &str = r"id: rust-silenced
language: Rust
utils:
  reasoned:
    kind: token_tree
    has:
      any: [{ kind: string_literal }, { kind: raw_string_literal }]
      has: { kind: string_content, regex: '[\p{Alphabetic}\p{N}]' }
      follows:
        regex: ^=$
        follows: { kind: identifier, regex: ^(r#)?reason$ }
  silences:
    kind: token_tree
    any:
      - has:
          kind: identifier
          regex: ^(r#)?allow$
          follows: { stopBy: end, regex: '^,$' }
      - has:
          kind: identifier
          regex: ^(r#)?expect$
          follows: { stopBy: end, regex: '^,$' }
          precedes:
            kind: token_tree
            not: { matches: reasoned }
      - has:
          kind: token_tree
          matches: silences
          follows:
            kind: identifier
            regex: ^(r#)?cfg_attr$
            follows: { stopBy: end, regex: '^,$' }
rule:
  kind: attribute
  any:
    - has: { kind: identifier, regex: ^(r#)?allow$ }
    - all:
        - has: { kind: identifier, regex: ^(r#)?expect$ }
        - not:
            has: { field: arguments, matches: reasoned }
    - all:
        - has: { kind: identifier, regex: ^(r#)?cfg_attr$ }
        - has: { field: arguments, matches: silences }
";

/// Matches what keeps code from Clippy: a `cfg` or a `cfg_attr` whose
/// condition names `clippy`, at any depth, and a call of `cfg!` that names
/// it, by whatever path the macro is named. A lint of Clippy's that an
/// attribute names, `clippy::…`, is none.
pub const HIDDEN: &str = r"id: rust-hidden
language: Rust
rule:
  any:
    - kind: attribute
      all:
        - has: { kind: identifier, regex: ^(r#)?(cfg|cfg_attr)$ }
        - has:
            field: arguments
            has:
              stopBy: end
              kind: identifier
              regex: ^(r#)?clippy$
              not:
                precedes: { regex: '^::$' }
    - kind: macro_invocation
      all:
        - has: { field: macro, regex: '^(.*::\s*)?(r#)?cfg$' }
        - has:
            kind: token_tree
            has: { stopBy: end, kind: identifier, regex: ^(r#)?clippy$ }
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
        regex: ^(r#)?rustfmt\s*::\s*(r#)?skip\b
    - all:
        - has: { kind: identifier, regex: ^(r#)?cfg_attr$ }
        - has:
            field: arguments
            regex: \brustfmt\s*::\s*(r#)?skip\b
";

/// The macros that a rule of the reader follows by their own names, as the
/// alternatives of a regular expression: the three that bring a file in,
/// the two that give a variable of the build, and the one that writes one
/// text of several. The rule that matches their calls ([`CALLED`]) and the
/// rule that refuses another name for one of them ([`RENAMED`]) are both
/// written from this one list, so that no macro is followed under a name
/// that a `use` may change unseen.
macro_rules! followed {
    () => {
        "include|include_str|include_bytes|env|option_env|concat"
    };
}

/// The macros that a rule of the reader follows by their own names, as the
/// rules are written from them: the alternatives of a regular expression.
pub const FOLLOWED: &str = followed!();

/// Matches a call of `include!`, the macro that brings another file's text
/// into the crate as code: a macro named by any path whose last name is
/// `include`, raw or not. Under another name the call is not followed: a
/// `use` that gives the macro one is refused where it stands ([`RENAMED`]).
///
/// A call is matched where it stands as an expression or an item, and
/// where it stands among the tokens that another macro is given or
/// defines, as [`CALLED`] matches its six: such tokens hold no call, so
/// there the match is the macro's name alone, with `!` and its brackets
/// after it, whatever comment stands between them. `$VALUE` is what the
/// macro is given, with its brackets, in both.
///
/// Among such tokens nothing says what the macro that holds them does with
/// them: `stringify!(include!("x.inc"))` includes nothing, and is matched
/// as a call all the same, which errs to the safe side.
///
/// A call that a macro's expansion writes is not matched: one that a
/// macro of another crate or a procedural macro produces, and one whose
/// name the tokens of a `macro_rules!` leave to a fragment.
pub const INCLUDE: &str = r"id: rust-include
language: Rust
rule:
  any:
    - kind: macro_invocation
      all:
        - has: { field: macro, regex: '^(.*::\s*)?(r#)?include$' }
        - has: { kind: token_tree, pattern: $VALUE }
    - kind: identifier
      regex: '^(r#)?include$'
      inside: { kind: token_tree }
      precedes:
        stopBy: { not: { any: [{ kind: line_comment }, { kind: block_comment }] } }
        regex: '^!$'
        precedes:
          stopBy: { not: { any: [{ kind: line_comment }, { kind: block_comment }] } }
          kind: token_tree
          pattern: $VALUE
";

/// Matches a call of one of the six macros by which a file names a path as
/// its crate is built ([`FOLLOWED`]): `include!`, `include_str!` and
/// `include_bytes!`, which read a file; `env!` and `option_env!`, which
/// give a variable of the build, the crate's own folder among them; and
/// `concat!`, which writes one text of the two. The macro is named by any
/// path whose last name is one of the six, raw or not.
///
/// A call is matched where it stands as an expression or an item, and
/// where it stands among the tokens that another macro is given or defines:
/// such tokens hold no call, so there the match is the macro's name alone,
/// with `!` and its brackets after it, whatever comment stands between
/// them. `$VALUE` is what the macro is given, with its brackets, in both;
/// `$NAME` is the macro's name as the call writes it, with its path, where
/// the match is a call, and where it is the name alone the match is the
/// name.
///
/// `$ITEM` is the statement that holds the call: the nearest of its
/// ancestors that stands directly in a block, in the list of an `impl`, a
/// `trait` or a `mod`, or in the file. For a call that is the last
/// expression of a block, it is the statement around that block.
///
/// A call that a macro's expansion writes is not matched. A call under
/// another name that a `use` gives the macro is not matched either, and
/// that `use` is refused where it stands ([`RENAMED`]).
pub const CALLED: &str = concat!(
    r"id: rust-called
language: Rust
rule:
  all:
    - any:
        - kind: macro_invocation
          all:
            - has:
                field: macro
                pattern: $NAME
                regex: '^(.*::\s*)?(r#)?(",
    followed!(),
    r")$'
            - has: { kind: token_tree, pattern: $VALUE }
        - kind: identifier
          regex: '^(r#)?(",
    followed!(),
    r")$'
          inside: { kind: token_tree }
          precedes:
            stopBy: { not: { any: [{ kind: line_comment }, { kind: block_comment }] } }
            regex: '^!$'
            precedes:
              stopBy: { not: { any: [{ kind: line_comment }, { kind: block_comment }] } }
              kind: token_tree
              pattern: $VALUE
    - any:
        - inside:
            stopBy: end
            pattern: $ITEM
            inside:
              any:
                - kind: source_file
                - kind: declaration_list
                - kind: block
        - not:
            inside:
              stopBy: end
              inside:
                any:
                  - kind: source_file
                  - kind: declaration_list
                  - kind: block
"
);

/// Matches a call of the method `join` on a value that holds a call of
/// `env!`, `option_env!` or `concat!`, as a path is built from the crate's
/// folder: `$ITEM` is the value that it is called on, and `$VALUE` what it
/// is given, with its brackets. A `join` among the tokens that a macro is
/// given is not matched, since such tokens hold no call of a method; and
/// neither is `join` called as a function, by its path.
pub const JOINED: &str = r"id: rust-joined
language: Rust
rule:
  kind: call_expression
  all:
    - has:
        field: function
        kind: field_expression
        all:
          - has: { field: field, regex: '^(r#)?join$' }
          - has:
              field: value
              pattern: $ITEM
              has:
                stopBy: end
                kind: macro_invocation
                has: { field: macro, regex: '^(.*::\s*)?(r#)?((option_)?env|concat)$' }
    - has: { field: arguments, pattern: $VALUE }
";

/// Matches the part of a `use` that gives another name to the standard
/// attribute `test` or to a macro that a rule of the reader follows by its
/// own name ([`FOLLOWED`]): `<path> as <name>`, where the path's last name
/// is one of them and its first is `core` or `std`, whether the path is
/// written whole or its first names stand before the braces around the
/// part. A path of the crate's own is none.
pub const RENAMED: &str = concat!(
    r"id: rust-renamed
language: Rust
utils:
  standard:
    regex: '^(::\s*)?(r#)?(core|std)\b'
rule:
  kind: use_as_clause
  inside: { stopBy: end, kind: use_declaration }
  any:
    - has:
        field: path
        kind: scoped_identifier
        matches: standard
        has: { field: name, regex: '^(r#)?(",
    followed!(),
    r"|test)$' }
      not:
        inside: { stopBy: end, kind: scoped_use_list }
    - has:
        field: path
        any:
          - kind: identifier
            regex: '^(r#)?(",
    followed!(),
    r"|test)$'
          - kind: scoped_identifier
            has: { field: name, regex: '^(r#)?(",
    followed!(),
    r"|test)$' }
      inside:
        stopBy: end
        kind: scoped_use_list
        has: { field: path, matches: standard }
        not:
          inside: { stopBy: end, kind: scoped_use_list }
"
);

/// Matches a `path` attribute, alone or given by a `cfg_attr`: the
/// attribute that says which file a `mod` is read from. `$VALUE` is what it
/// names, when it stands alone.
pub const PATHED: &str = r"id: rust-pathed
language: Rust
rule:
  kind: attribute
  any:
    - all:
        - has: { kind: identifier, regex: ^(r#)?path$ }
        - has: { field: value, pattern: $VALUE }
    - all:
        - has: { kind: identifier, regex: ^(r#)?cfg_attr$ }
        - has:
            field: arguments
            has: { stopBy: end, kind: identifier, regex: ^(r#)?path$, precedes: { regex: '^=$' } }
";

/// Matches each line of a doc: `///` and `//!`, and no line of four
/// slashes. `$ITEM` is the line of the same doc before it, when there is
/// one: the nearest `///` line before a `///` line, or `//!` line before a
/// `//!` line, with nothing between the two but comments and attributes
/// (`between`, which also knows an attribute as the tokens that a macro is
/// given); and, for the first `//!` line in the body of an item, the last
/// `///` line above that item, since an item's doc is its outer lines and
/// then its inner ones.
pub const DOCLINE: &str = r"id: rust-docline
language: Rust
utils:
  between:
    any:
      - kind: attribute_item
      - kind: inner_attribute_item
      - kind: line_comment
      - kind: block_comment
      - regex: '^[#!]$'
      - kind: token_tree
        regex: '^\['
  outer:
    kind: line_comment
    regex: ^///([^/]|$)
  inner:
    kind: line_comment
    regex: ^//!
rule:
  any:
    - matches: outer
      follows:
        stopBy: { not: { matches: between } }
        matches: outer
        pattern: $ITEM
    - matches: inner
      follows:
        stopBy: { not: { matches: between } }
        matches: inner
        pattern: $ITEM
    - matches: inner
      inside:
        any:
          - kind: declaration_list
          - kind: block
        inside:
          any:
            - kind: mod_item
            - kind: function_item
            - kind: impl_item
            - kind: trait_item
            - kind: foreign_mod_item
          follows:
            stopBy: { not: { matches: between } }
            matches: outer
            pattern: $ITEM
    - matches: outer
    - matches: inner
";
