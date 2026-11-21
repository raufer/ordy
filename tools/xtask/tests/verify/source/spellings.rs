// SPDX-License-Identifier: MIT OR Apache-2.0
//! The other spellings that the compiler and rustdoc take for what the
//! stage judges, over the sample `forms.rs` of `cases/source/forms.txt`,
//! from its line 181 on: a `cfg_attr` whose condition is a literal,
//! `include!` by another path or under another name, a name that leads
//! under cargo's own target directory, a doc whose lines are parted, the
//! fences that rustdoc reads by its own rule, and a doc test that brings
//! code in.

use xtask::stages::source::entry;
use xtask::stages::source::scenario::Language;
use xtask::stages::source::walk::Target;

use super::forms::{BARE, CONDITIONED, DOC_TEST, HIDDEN, LOWERED, at, between, found, sample};

/// The stage's own findings over the sample, read as the file
/// `crates/a/src/forms.rs` of a crate in `crates/a`, from the line `first`
/// to the line `last`, as `(line, message)`: `target` says whether cargo's
/// own target directory stands at the crate's root.
fn entered(target: Target, first: u32, last: u32) -> Vec<(u32, String)> {
    let (matches, source) = sample("forms.rs");
    entry::findings(
        "crates/a/src/forms.rs",
        "crates/a",
        target,
        &matches,
        source,
    )
    .into_iter()
    .filter(|finding| finding.lint == "source" && (first..=last).contains(&finding.line))
    .map(|finding| (finding.line, finding.message))
    .collect()
}

/// What the stage says of a name that leads to no file it reads.
fn brought(what: &str, from: &str) -> String {
    format!(
        "The {what} brings code into the crate from `{from}`, and the stage reads no such file: code enters a crate only from a file that ends in `.rs` inside the crate's folder and outside cargo's own target directory."
    )
}

/// What a `cfg_attr` gives is every argument after its first, whatever the
/// first is written as; a reason may be of any script; and `cfg!` is read
/// by whatever path it is named.
///
/// Scenario: ast-grep's matches over lines 181 to 202 of `forms.rs`: a
/// `cfg_attr` whose condition is the literal `true` and that gives
/// `allow`, an inner one that gives `allow` with a reason, and one whose
/// condition is `false` and that gives `expect` with no reason; one under
/// `true` that gives `expect` with its reason, and one that gives `expect`
/// of `unsafe_code` with its reason; an `expect` whose reason is written in
/// another script; and a call of `core::cfg!(clippy)`.
///
/// Expected behavior:
/// - `LINTS-002` at the three `cfg_attr`s that give `allow` or a bare
///   `expect`, at lines 181, 185 and 188;
/// - `UNSAFE-001` at line 194, for the `expect` that lowers `unsafe_code`
///   under a literal condition;
/// - `LINTS-002` at line 201: the condition names `clippy`, by a path;
/// - the `expect` with its reason under `true`, and the reason in another
///   script, are no finding.
#[test]
fn a_cfg_attr_gives_what_stands_after_its_first_argument_whatever_that_is() {
    assert_eq!(
        between(found("forms.rs", Language::Rust), 181, 202),
        [
            at("LINTS-002", 181, CONDITIONED),
            at("LINTS-002", 185, CONDITIONED),
            at("LINTS-002", 188, CONDITIONED),
            at("UNSAFE-001", 194, LOWERED),
            at("LINTS-002", 201, HIDDEN),
        ]
    );
}

/// A reason is a string with a letter or a digit left once its escapes
/// are taken out, and the string ends where the parser ends it.
///
/// Scenario: ast-grep's matches over lines 347 to 358 of `forms.rs`, six
/// `expect`s with what stands after `reason =`: a newline escape alone;
/// three escapes, a tab, a dash by its number and a letter by its number;
/// a reason that opens with an escaped quote and goes on in words; a raw
/// reason that opens with a quote and holds words; under a `cfg_attr`, a
/// newline escape alone; and an escaped backslash with a space.
///
/// Expected behavior:
/// - `LINTS-002` at lines 347, 349 and 357, as an `expect` that names no
///   reason: an escape is no word, whatever letter it is written with;
/// - `LINTS-002` at line 355, as a `cfg_attr` that gives such an `expect`;
/// - the two reasons that hold words are no finding, at lines 351 and 353:
///   an escaped quote ends no string, and a raw string is read to its own
///   end.
#[test]
fn a_reason_holds_a_word_once_its_escapes_are_taken_out_and_ends_where_its_string_ends() {
    assert_eq!(
        between(found("forms.rs", Language::Rust), 347, 358),
        [
            at("LINTS-002", 347, BARE),
            at("LINTS-002", 349, BARE),
            at("LINTS-002", 355, CONDITIONED),
            at("LINTS-002", 357, BARE),
        ]
    );
}

/// `include!` is judged by whatever path it is named, and a `use` that
/// gives the standard `include` or `test` another name is the stage's own
/// finding.
///
/// Scenario: ast-grep's matches over lines 204 to 210 of `forms.rs`, read
/// as a file of a crate with no target directory of cargo's: `include!` of
/// a file that ends in `.inc`, named as `core::prelude::v1::include!` and
/// as `other::include!`; `include!` of a Rust file beside it, with a comma
/// after the file; `use core::include as bring;`; a `use` of
/// `std::prelude::v1` whose braces give `test` another name and `include`
/// none; and a `use` that renames an `include` of the crate's own, and one
/// that renames a `test` of another crate.
///
/// Expected behavior:
/// - four `[source]` findings, exactly the lines below: both calls, each
///   by the file it names, and the two `use`s, each by the name it gives
///   another;
/// - the call with a comma after its file, the `use` of the crate's own
///   path and the `use` of another crate's are no finding.
#[test]
fn an_include_by_any_path_is_judged_and_a_use_that_renames_it_or_test_is_a_finding() {
    assert_eq!(
        entered(Target::Source, 204, 210),
        [
            (204, brought("`include!`", "forms.inc")),
            (205, brought("`include!`", "forms.inc")),
            (
                207,
                "The `use` gives the macro `include` another name, and the stage follows the macro by its own name alone: a call by the other name would bring code into the crate that no lint reads.".to_owned()
            ),
            (
                208,
                "The `use` gives the attribute `test` another name, and the stage follows the attribute by its own name alone: a test under the other name would be judged by no lint of tests.".to_owned()
            ),
        ]
    );
}

/// An `include!` among the tokens that another macro is given or defines
/// is judged as one that stands as a call, and `include_str!` there is
/// not.
///
/// Scenario: ast-grep's matches over lines 329 to 345 of `forms.rs`, read
/// as the file `crates/a/src/forms.rs`. Among the arguments of `vec!`
/// stand an `include!` of a file that ends in `.inc`, one of
/// `forms_part.rs`, one by a path whose argument a macro builds, and one
/// under its raw name; among those of `assert_eq!`, an `include!` of a
/// file that ends in `.txt`; among those of `assert!`, an `include_str!`.
/// The body of a `macro_rules!` holds an `include!` of a file that ends in
/// `.inc`, and a call whose name the rule leaves to a fragment.
///
/// Expected behavior:
/// - five `[source]` findings, exactly the lines below: at lines 330 and
///   331 the files of another ending, at line 334 the argument that is no
///   one plain string literal, at line 335 the call under its raw name,
///   and at line 340 the call in the macro's body;
/// - the `include!` of a file that ends in `.rs` inside the crate, the
///   `include_str!`, and the call whose name is a fragment, which a reader
///   of syntax does not see, are no finding.
#[test]
fn an_include_among_the_tokens_of_another_macro_is_judged_and_include_str_there_is_not() {
    assert_eq!(
        entered(Target::Source, 329, 345),
        [
            (330, brought("`include!`", "tokens.inc")),
            (331, brought("`include!`", "tokens.txt")),
            (
                334,
                "The `include!` brings code into the crate from what is no one plain string literal, and the stage reads no such file: code enters a crate only from a file that ends in `.rs` inside the crate's folder and outside cargo's own target directory.".to_owned()
            ),
            (335, brought("`include!`", "raw.inc")),
            (340, brought("`include!`", "written.inc")),
        ]
    );
}

/// A `use` that gives another name to a macro that the reader of what a
/// crate reads follows is the stage's own finding, and a comment between a
/// macro's `!` and its bracket hides no call of `include!`.
///
/// Scenario: ast-grep's matches over lines 360 to 369 of `forms.rs`, read
/// as the file `crates/a/src/forms.rs`: `use core::include_str as text;`;
/// one `use` of `std` that renames `concat`, `option_env` and `env` in its
/// braces; `use core::include_bytes as bytes;`; a `use` of the crate's own
/// `env` under another name; a `use` of `std` that renames `include_str`
/// by a path inside its braces; and `include!` of a file that ends in
/// `.inc` with a comment between its `!` and its bracket, among the
/// arguments of `vec!` and as a call, and with a comment between its name
/// and its `!` among the arguments of `vec!`.
///
/// Expected behavior:
/// - six `[source]` findings for the renamed macros, exactly the lines
///   below, each naming its macro: one at line 360, three at line 361 in
///   the order of the braces, one at line 362 and one at line 364;
/// - the `use` of the crate's own path is no finding;
/// - three `[source]` findings at lines 366, 367 and 368, for the file of
///   another ending that each `include!` brings in.
#[test]
fn a_use_that_renames_a_followed_macro_is_a_finding_and_a_comment_hides_no_include() {
    let renames = |name: &str| {
        format!(
            "The `use` gives the macro `{name}` another name, and the reader of what a crate reads follows the macro by its own name alone: under the other name a file that the crate reads would be taken for no file of the crate, and a change to it would run no test of the crate."
        )
    };

    assert_eq!(
        entered(Target::Source, 360, 369),
        [
            (360, renames("include_str")),
            (361, renames("concat")),
            (361, renames("option_env")),
            (361, renames("env")),
            (362, renames("include_bytes")),
            (364, renames("include_str")),
            (366, brought("`include!`", "commented.inc")),
            (367, brought("`include!`", "commented.inc")),
            (368, brought("`include!`", "early.inc")),
        ]
    );
}

/// A name that leads under cargo's own target directory is refused, since
/// the walk does not read there, and a folder named `target` anywhere else
/// is source.
///
/// Scenario: ast-grep's matches over lines 212 to 218 of `forms.rs`, read
/// as the file `crates/a/src/forms.rs`: a `path` that names
/// `../target/built.rs`, an `include!` of `../target/debug/built.rs`, and
/// a `path` that names `target/kept.rs`, a folder beside the file. The
/// lines are judged for a crate whose root holds cargo's own target
/// directory, then for one whose root holds none.
///
/// Expected behavior:
/// - with cargo's target directory at the crate's root, two `[source]`
///   findings, exactly the lines below: the two names that lead under it;
/// - the name that leads to a folder `target` below the root is no
///   finding;
/// - with no target directory of cargo's, none of the three is a finding:
///   a folder of that name without cargo's mark is source, and is read.
#[test]
fn a_name_that_leads_under_cargo_s_own_target_is_the_stage_s_own_finding() {
    assert_eq!(
        entered(Target::Cargo, 212, 218),
        [
            (212, brought("`path` attribute", "../target/built.rs")),
            (215, brought("`include!`", "../target/debug/built.rs")),
        ]
    );
    assert_eq!(entered(Target::Source, 212, 218), []);
}

/// A doc is every doc line of its item, whatever stands between two of
/// them; the lines of a body and of the item under them are two docs; and
/// the lines above a `mod` and at the head of its body are one.
///
/// Scenario: ast-grep's matches over lines 220 to 261 of `forms.rs`:
/// three docs whose fence holds the word, each with something between the
/// fence's opening and the word, a plain comment, an empty line and an
/// attribute; a `mod` whose own `//!` lines open a `text` fence that
/// never closes, directly above the `///` lines of its first item, whose
/// fence holds the word; and a `mod` whose `///` lines open a fence that
/// the one `//!` line of its body goes on with, holding the word.
///
/// Expected behavior:
/// - three `UNSAFE-001` findings at lines 224, 232 and 240: each parted
///   doc is one doc, and its fence a doc test;
/// - one at line 251: the item's doc is its own, so its fence is a doc
///   test, and the `text` fence of the module's doc does not reach it;
/// - one at line 260: the fence that the lines above the `mod` open holds
///   the line of its body.
#[test]
fn a_doc_is_every_doc_line_of_its_item_and_two_items_have_two_docs() {
    assert_eq!(
        between(found("forms.rs", Language::Rust), 220, 261),
        [
            at("UNSAFE-001", 224, DOC_TEST),
            at("UNSAFE-001", 232, DOC_TEST),
            at("UNSAFE-001", 240, DOC_TEST),
            at("UNSAFE-001", 251, DOC_TEST),
            at("UNSAFE-001", 260, DOC_TEST),
        ]
    );
}

/// A fence is a doc test by rustdoc's own reading of its words, and a doc
/// is read with the extensions that rustdoc turns on.
///
/// Scenario: ast-grep's matches over lines 263 to 287 of `forms.rs`: one
/// doc with four fences that hold the word, stating `{.rust}`,
/// `should_panic,text`, `rust,custom` and `text,should_panic`; and a doc
/// with a footnote whose text is followed by a line indented by four
/// spaces that holds the word.
///
/// Expected behavior:
/// - two `UNSAFE-001` findings, at lines 266 and 270: a class in braces
///   says nothing of the language, and a word that marks a test keeps the
///   block Rust when it stands before a word of another language;
/// - the fence that states `custom`, and the one whose word of another
///   language stands first, are no finding;
/// - the indented line is no finding: with footnotes read, it is the
///   note's own text and no block of code.
#[test]
fn a_fence_is_a_doc_test_by_rustdoc_s_reading_of_its_words() {
    assert_eq!(
        between(found("forms.rs", Language::Rust), 263, 287),
        [
            at("UNSAFE-001", 266, DOC_TEST),
            at("UNSAFE-001", 270, DOC_TEST),
        ]
    );
}

/// A doc test brings in no code: a call of `include!`, a `path` attribute
/// and a `use` that renames `include` are each the stage's own finding.
///
/// Scenario: ast-grep's matches over the doc at lines 289 to 302 of
/// `forms.rs`, one fence that rustdoc compiles, which holds: `include!` of
/// a file, by its own name, as `core::include!`, as the raw name with a
/// space before its `!`, and on a line that rustdoc hides; a `path`
/// attribute on a `mod`, alone and given by a `cfg_attr`; and `use
/// core::include as bring;`.
///
/// Expected behavior:
/// - seven `[source]` findings, exactly the lines below: the four calls,
///   the two attributes, and the `use`, each said of a doc test.
#[test]
fn a_doc_test_that_brings_code_in_is_the_stage_s_own_finding() {
    let call = "The `include!` brings code into this doc test from another file, and the stage reads no such file: a doc test brings in no code.";
    let attribute = "The `path` attribute brings code into this doc test from another file, and the stage reads no such file: a doc test brings in no code.";
    let renamed = "The `use` gives the macro `include` another name in this doc test, and the stage follows the macro by its own name alone: a doc test brings in no code.";

    assert_eq!(
        entered(Target::Source, 289, 302),
        [
            (292, call.to_owned()),
            (293, call.to_owned()),
            (294, call.to_owned()),
            (295, call.to_owned()),
            (296, attribute.to_owned()),
            (298, attribute.to_owned()),
            (300, renamed.to_owned()),
        ]
    );
}

/// What brings data, a name `path` that is assigned, and the same words in
/// a block that rustdoc does not compile are no finding.
///
/// Scenario: ast-grep's matches over the doc at lines 304 to 327 of
/// `forms.rs`. A fence that rustdoc compiles holds `include_str!` and
/// `include_bytes!`; a variable named `path` that is assigned, a field
/// named `path` in a literal and assigned; a variable named `include`
/// compared with `!=`; a `cfg_attr` whose condition holds the word `path`
/// in a string; and a `use` that renames an `include` of the crate's own.
/// A fence that states `text` holds `include!` and a `path` attribute,
/// and a fence that states `ignore` holds `include!`.
///
/// Expected behavior:
/// - no finding: text and bytes are no code, an assigned name is no
///   attribute, a path of the crate's own is not the standard macro, and
///   a block that rustdoc does not compile brings nothing in.
#[test]
fn data_an_assigned_name_and_a_block_that_rustdoc_does_not_compile_bring_no_code() {
    assert_eq!(entered(Target::Source, 304, 327), []);
}
