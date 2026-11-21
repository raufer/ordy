// SPDX-License-Identifier: MIT OR Apache-2.0
//! rustdoc's rule of a fence, held to what rustdoc itself answered: each
//! row below was asked of rustdoc 1.100.0 in a scratch crate, as a fence
//! above a line of Rust, and states whether rustdoc listed the block as a
//! test and whether it then ignored it.

use super::{compiled, read};

/// The rows whose answer differs from rustdoc's: `(words, rust)` each.
fn wrong(rows: &[(&str, bool)]) -> Vec<String> {
    rows.iter()
        .filter(|(stated, rust)| read(stated).rust != *rust)
        .map(|(stated, _)| (*stated).to_owned())
        .collect()
}

/// A block is Rust until a word says otherwise, and the words are read in
/// their order.
///
/// Scenario: the words of 53 fences, bare words alone: none; `rust`
/// and `custom`; each word that marks a test, alone, before a word of
/// another language and after one; `rust` before and after such a word; a
/// word that opens with `edition`, and `rust` with an edition after it; an
/// error code, alone and beside `compile_fail`, `no_run` and `rust`; words
/// parted by a space and by a tab; and words that open with a mark that a
/// bare word may open with.
///
/// Expected behavior:
/// - each fence is Rust, or is none, as rustdoc listed it: no row differs.
#[test]
fn a_block_is_rust_until_a_word_says_otherwise_in_the_order_of_the_words() {
    let rows = [
        ("", true),
        ("rust", true),
        ("text", false),
        ("Rust", false),
        ("custom", false),
        ("rust,custom", false),
        ("custom,rust", false),
        ("text,custom,rust", false),
        ("should_panic", true),
        ("no_run", true),
        ("compile_fail", true),
        ("test_harness", true),
        ("standalone_crate", true),
        ("should_panic,text", true),
        ("text,should_panic", false),
        ("no_run,text", true),
        ("text,no_run", false),
        ("compile_fail,text", true),
        ("text,compile_fail", false),
        ("test_harness,text", true),
        ("text,test_harness", false),
        ("standalone_crate,text", true),
        ("text,standalone_crate", false),
        ("text,rust", true),
        ("rust,text", true),
        ("sh,rust", true),
        ("should_panic,text,rust", true),
        ("text,rust,should_panic", false),
        ("edition2021", true),
        ("editionfoo", true),
        ("text,edition2021", false),
        ("edition2018,text,rust", true),
        ("rust2018", true),
        ("rust2015", true),
        ("rustfuture", true),
        ("rust2019", false),
        ("rust2024,text", false),
        ("E0133", false),
        ("compile_fail,E0133", true),
        ("E0133,compile_fail", false),
        ("no_run,E0133", true),
        ("rust,E0133x", true),
        ("a b", false),
        ("should_panic text", true),
        ("no_run\ttext", true),
        ("rust,", true),
        ("-x", false),
        (":x", false),
        ("_x", false),
        ("1x", false),
        ("a!b", false),
        ("a.b", false),
        ("rust!", false),
    ];

    assert_eq!(wrong(&rows), Vec::<String>::new());
}

/// A block of Rust is ignored on every target by `ignore` alone, or by an
/// `ignore-` that names nothing, and is compiled otherwise.
///
/// Scenario: the words of 14 fences that rustdoc lists as tests, each
/// `(words, ignored)`: `ignore` alone, beside `rust`, before a word of
/// another language and before a comment; `ignore-` with no name; an
/// `ignore-<target>` alone, beside `ignore` in both orders, and beside a
/// word of another language. Then two fences where a word of another
/// language stands before the `ignore`.
///
/// Expected behavior:
/// - each of the 14 is Rust, and ignored or not as rustdoc reported
///   it: an `ignore-<target>` overrides `ignore`;
/// - a block is compiled when it is Rust and not ignored on every target;
/// - the last two are no Rust, and so are not compiled.
#[test]
fn a_block_of_rust_is_ignored_everywhere_by_ignore_alone_or_by_an_ignore_that_names_nothing() {
    let rows = [
        ("ignore", true),
        ("rust,ignore", true),
        ("ignore,rust", true),
        ("ignore,text", true),
        ("text,ignore,rust", true),
        ("ignore(c)", true),
        ("ignore-", true),
        ("rust,ignore-", true),
        ("ignore-wasm32", false),
        ("ignore-x", false),
        ("ignore,ignore-wasm32", false),
        ("ignore-x,ignore", false),
        ("ignore-x,text", false),
        ("text,ignore-x,rust", false),
    ];

    for (stated, ignored) in rows {
        let block = read(stated);
        assert!(block.rust, "{stated}");
        assert_eq!(block.ignored, ignored, "{stated}");
        assert_eq!(compiled(stated), !ignored, "{stated}");
    }
    assert!(!compiled("text,ignore"));
    assert!(!compiled("text,ignore-x"));
}

/// A quoted word is a word, a comment in round brackets is passed over,
/// and what braces hold says nothing of the language.
///
/// Scenario: the words of 35 fences that rustdoc reads as well formed:
/// words in quotes, alone, beside a bare word and before braces or a
/// comment; comments, alone, twice, and around or after a word; braces
/// that hold a class, a pair with a bare or a quoted side, several of
/// either, or nothing; and braces before, after and against a bare word.
///
/// Expected behavior:
/// - each fence is Rust, or is none, as rustdoc listed it: no row differs.
///   A quoted `rust` marks the block as Rust and another quoted word as
///   another language's; a class named `text` or `custom` changes nothing;
///   a bare word that runs into an opening brace is dropped, so `text`
///   against braces leaves the block Rust.
#[test]
fn quotes_comments_and_braces_are_read_as_rustdoc_reads_them() {
    let rows = [
        ("\"rust\"", true),
        ("\"quoted\"", false),
        ("\"a\",rust", true),
        ("\"a\" b", false),
        ("\"\"", false),
        ("\"a\"{.x}", false),
        ("\"a\"(c)", false),
        ("rust(a comment)", true),
        ("(a comment)", true),
        ("(c)(d)", true),
        ("(c)rust(d)", true),
        ("rust(c)text", true),
        ("{.rust}", true),
        ("{.text}", true),
        ("{.custom}", true),
        ("{class=x}", true),
        ("{class=rust}", true),
        ("{a=b}", true),
        ("{a=\"b c\"}", true),
        ("{\"a\"=b}", true),
        ("{a=b c=d}", true),
        ("{a=b.c}", true),
        ("{.a.b}", true),
        ("{}", true),
        ("{ .rust }", true),
        ("{.a} {.b}", true),
        ("{.a}{.b}", true),
        ("{a=b}{.c}", true),
        ("{.a}(c)", true),
        ("rust {.x}", true),
        ("rust{.x}", true),
        ("{.a}rust", true),
        ("{.a},rust", true),
        ("{.x}text", false),
        ("text{.x}", true),
    ];

    assert_eq!(wrong(&rows), Vec::<String>::new());
}

/// Words that rustdoc reports as malformed make the block no Rust,
/// whatever words stand before the fault.
///
/// Scenario: the words of 26 fences: a quote, a comment and braces
/// that never close; a quoted word against a bare one; a class with no
/// name or with a quote against it; a pair with no `=`, no value, an empty
/// side or a bracket for a value; a brace that closes none; and a word
/// that opens with a dot, an `=` or a `!`, or holds an `=`.
///
/// Expected behavior:
/// - no fence is Rust, `rust,!` and `rust {` among them: rustdoc listed
///   none of them as a test.
#[test]
fn words_that_rustdoc_reports_as_malformed_make_the_block_no_rust() {
    let malformed = [
        "\"unclosed",
        "\"a\"b",
        "a\"b",
        "rust(unclosed",
        "(c",
        "{.rust",
        "{.",
        "{.}",
        "{.a b}",
        "{.a\"}",
        "{a",
        "{a}",
        "{a=}",
        "{a=b",
        "{a=\"\"}",
        "{\"\"=b}",
        "{a=\"b}",
        "{a=(}",
        "rust {",
        "} rust",
        "rust}",
        ".rust",
        "=x",
        "x=y",
        "!x",
        "rust,!",
    ];

    for stated in malformed {
        assert!(!read(stated).rust, "{stated}");
        assert!(!compiled(stated), "{stated}");
    }
}
