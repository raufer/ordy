// SPDX-License-Identifier: MIT OR Apache-2.0
//! Texts that are not well formed, in the shapes that make a parser recover
//! deeper than their tokens say: an open field of an f-string that takes
//! the rest of the file for a string, a bracket closed by another kind, a
//! `lambda` whose parameters swallow a closing bracket, and lines inside a
//! bracket that the parser reads as blocks. Each is read at every size
//! without the process ending, and past the bound each is a cap.
//!
//! Each shape states the most repetitions of it that are read with no cap,
//! which the count's rule gives: the bound is 4,096 units, and a text that
//! is not well formed is weighed from the start of its statement to the end
//! of the file with nothing taken as closed, 4 for each opening bracket, 1
//! for each quote, 1 for each operator, dot and colon, 1 for `if`, 3 for
//! `lambda`, and 2 for each distinct indentation that a line is written
//! with.

use ordy_parse_ruff::extract;

/// One shape: its name, the most repetitions of it that are read with no
/// cap, and the text of so many repetitions.
type Shape = (&'static str, usize, fn(usize) -> String);

/// Returns whether the text of `repetitions` of `shape` hits a cap, read
/// from a thread whose stack is 1 MiB, and nothing where the thread did
/// not start or did not answer.
fn capped(shape: fn(usize) -> String, repetitions: usize) -> Option<bool> {
    let text = shape(repetitions);
    let reading = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || !extract(text.as_bytes()).header.caps.is_empty());
    reading.ok().and_then(|reading| reading.join().ok())
}

/// Asserts that each of `shapes` is a cap at 10,000 repetitions, is read
/// with no cap at none and at the most that it states, and is a cap at one
/// more, the process ending at none of them.
fn assert_capped_and_never_ended(shapes: &[Shape]) {
    for (name, most, shape) in shapes {
        assert_eq!(capped(*shape, 10_000), Some(true), "{name} at 10,000");
        assert_eq!(capped(*shape, 0), Some(false), "{name} at none");
        assert_eq!(capped(*shape, *most), Some(false), "{name} at {most}");
        assert_eq!(capped(*shape, most + 1), Some(true), "{name} past {most}");
    }
}

/// Returns a line of `open` repeated, then `0`, then `close` repeated.
fn nested(open: &str, close: &str, repetitions: usize) -> String {
    format!(
        "{}0{}\n",
        open.repeat(repetitions),
        close.repeat(repetitions)
    )
}

/// Returns `repetitions` lines of `line`, each one space deeper than the
/// one before it and each written after `before`.
fn deeper(before: &str, line: &str, repetitions: usize) -> String {
    let mut text = String::new();
    for level in 0..repetitions {
        text.push_str(before);
        text.push_str(&" ".repeat(level + 1));
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// Returns `repetitions` lines of `for x in a,:` after `first`, each one
/// space deeper than the one before it, with a closing parenthesis on a
/// line of its own after every tenth.
fn strayed(first: &str, repetitions: usize) -> String {
    let mut text = String::from(first);
    for level in 0..repetitions {
        text.push_str(&" ".repeat(level + 1));
        text.push_str("for x in a,:\n");
        if level % 10 == 9 {
            text.push_str(")\n");
        }
    }
    text
}

/// An open field of an f-string, whose rest the parser reads as code, never ends the process.
///
/// Scenario: the first eleven members are texts whose first line opens a field of a triple-quoted string and closes the string with the field still open, so that a lexer takes the rest of the file for a string and the parser reads it as code; the second line nests. The first lines are `x = f'''{a'''`, the same with `t`, with `"""`, with `!r` after the name, and with a comment after it, each before parentheses; then the first of them before square brackets, minus signs, `lambda:`, `a +`, `.b`, and nested `if` blocks. The first line weighs 10, its six quotes and its brace. A bracket weighs 4, and so does `lambda:`, so 1,021 of either are read (10 + 4 × 1,021 = 4,094); a minus sign, a plus sign and a dot weigh 1, so 4,086 are read; the `if a:` under the first line weighs 2 and each deeper one 4, its indentation among them, so 1,021 are read (12 + 4 × 1,021 = 4,096). The twelfth member leaves a field open on one line, `x = f"{a"`, and writes on the next `}`, parentheses and `"`, which a lexer takes for the rest of the string and the parser reads as code: its three quotes and its brace weigh 7, so 1,022 parentheses are read (7 + 4 × 1,022 = 4,095). Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is a cap, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is a cap;
/// - the process ends at none of them.
#[test]
fn an_open_field_of_an_f_string_never_ends_the_process() {
    let shapes: [Shape; 12] = [
        ("f''' before parentheses", 1_021, |n| {
            format!("x = f'''{{a'''\n{}", nested("(", ")", n))
        }),
        ("t''' before parentheses", 1_021, |n| {
            format!("x = t'''{{a'''\n{}", nested("(", ")", n))
        }),
        ("f\"\"\" before parentheses", 1_021, |n| {
            format!("x = f\"\"\"{{a\"\"\"\n{}", nested("(", ")", n))
        }),
        ("!r before parentheses", 1_021, |n| {
            format!("x = f'''{{a!r'''\n{}", nested("(", ")", n))
        }),
        ("a comment before parentheses", 1_021, |n| {
            format!("x = f'''{{a''' # c\n{}", nested("(", ")", n))
        }),
        ("square brackets", 1_021, |n| {
            format!("x = f'''{{a'''\n{}", nested("[", "]", n))
        }),
        ("minus signs", 4_086, |n| {
            format!("x = f'''{{a'''\n{}a\n", "-".repeat(n))
        }),
        ("lambda", 1_021, |n| {
            format!("x = f'''{{a'''\n{}0\n", "lambda:".repeat(n))
        }),
        ("plus", 4_086, |n| {
            format!("x = f'''{{a'''\n{}a\n", "a +".repeat(n))
        }),
        ("attributes", 4_086, |n| {
            format!("x = f'''{{a'''\na{}\n", ".b".repeat(n))
        }),
        ("blocks", 1_021, |n| {
            format!("x = f'''{{a'''\nif a:\n{}", deeper("", "if a:", n))
        }),
        ("a field left open on one line", 1_022, |n| {
            format!("x = f\"{{a\"\n}}{}\"\n", "(".repeat(n))
        }),
    ];

    assert_capped_and_never_ended(&shapes);
}

/// A bracket closed by another kind, which the parser skips, and one that holds what is no token, never end the process.
///
/// Scenario: the members are seven texts. In six, each opening bracket is followed by a closing bracket of another kind, which closes nothing: `x = ` before `[),` repeated; before `{),`; before `f(],`; before `[},`; before `[)` with no comma; and a line `[)` repeated. In the seventh, `x = ` before `($),` repeated, each bracket holds `$`, which is no token of Python, so that nothing after the first is taken as closed. Each opening bracket weighs 4, so 1,024 are read (4 × 1,024 = 4,096). Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is a cap, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is a cap;
/// - the process ends at none of them.
#[test]
fn a_bracket_closed_by_another_kind_never_ends_the_process() {
    let shapes: [Shape; 7] = [
        ("[),", 1_024, |n| format!("x = {}\n", "[),".repeat(n))),
        ("{),", 1_024, |n| format!("x = {}\n", "{),".repeat(n))),
        ("f(],", 1_024, |n| format!("x = {}\n", "f(],".repeat(n))),
        ("[},", 1_024, |n| format!("x = {}\n", "[},".repeat(n))),
        ("[)", 1_024, |n| format!("x = {}\n", "[)".repeat(n))),
        ("a line of [)", 1_024, |n| "[)\n".repeat(n)),
        ("($),", 1_024, |n| format!("x = {}\n", "($),".repeat(n))),
    ];

    assert_capped_and_never_ended(&shapes);
}

/// Lines inside a bracket that nothing closes, which the parser reads as blocks, never end the process.
///
/// Scenario: the members are three texts that open with `x = f(`, which nothing closes, and then hold lines of `for x in a,:`, each a block deeper than the one before in the parser's reading: by one space more; by a form feed before its spaces; and by a backslash and a line end before its spaces. The parenthesis weighs 4; a line weighs 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096); a line after a backslash weighs 5, since what stands before the backslash and what stands after it are each an indentation, so 818 are read (4 + 5 × 818 = 4,094). Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is a cap, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is a cap;
/// - the process ends at none of them.
#[test]
fn lines_inside_a_bracket_that_nothing_closes_never_end_the_process() {
    let shapes: [Shape; 3] = [
        ("a space deeper", 1_364, |n| {
            format!("x = f(\n{}", deeper("", "for x in a,:", n))
        }),
        ("a form feed before the spaces", 1_364, |n| {
            format!("x = f(\n{}", deeper("\x0c", "for x in a,:", n))
        }),
        ("a backslash before the spaces", 818, |n| {
            format!("x = f(\n{}", deeper("\\\n", "for x in a,:", n))
        }),
    ];

    assert_capped_and_never_ended(&shapes);
}

/// Lines inside a bracket that a parenthesis closes late, or that a stray one stands among, never end the process.
///
/// Scenario: the members are three texts of lines of `for x in a,:`, each one space deeper than the one before. The first opens with `x = f(` and closes the parenthesis after the last line: it is well formed, each line counts 2 for its indentation beside the 4 of the parenthesis, so 2,046 are read (4 + 2 × 2,046 = 4,096). The second opens with `x = f(` and holds a closing parenthesis on a line of its own after every tenth line: the first closes the call, the second closes nothing and starts a statement that is not well formed, after which each line weighs 3, so 1,385 are read (3 × 1,365 = 4,095 after the first twenty). The third opens with `x = f[`, which no parenthesis closes: the bracket weighs 4 and each line 3, so 1,364 are read (4 + 3 × 1,364 = 4,096). Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is a cap, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is a cap;
/// - the process ends at none of them.
#[test]
fn lines_among_parentheses_that_close_late_or_close_nothing_never_end_the_process() {
    let shapes: [Shape; 3] = [
        ("the bracket closed at the end", 2_046, |n| {
            format!("x = f(\n{})\n", deeper("", "for x in a,:", n))
        }),
        ("a parenthesis after every tenth line", 1_385, |n| {
            strayed("x = f(\n", n)
        }),
        ("a parenthesis among a square bracket's lines", 1_364, |n| {
            strayed("x = f[\n", n)
        }),
    ];

    assert_capped_and_never_ended(&shapes);
}

/// A `lambda` whose parameters swallow a closing bracket, and a statement before a statement, never end the process.
///
/// Scenario: the members are six texts in which the parser keeps a level open that the tokens seem to close: `(lambda ) :` repeated on one line, where each closing parenthesis stands among a lambda's parameters; the same with a line end after each; `[lambda ] :` repeated; `lambda` alone on a line and `: (` on the next, repeated; `lambda` alone on a line and `:` on the next, repeated, where each line end stands among a lambda's parameters; and `async` repeated before `def f(): pass`. A bracket, a `lambda` and a colon weigh 8 together, so 512 of each of the first four are read (8 × 512 = 4,096); a `lambda` and a colon weigh 4, so 1,024 of the fifth are read; the last is well formed, each `async` counts 2 beside the 4 of the parenthesis, so 2,046 are read (4 + 2 × 2,046 = 4,096). Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is a cap, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is a cap;
/// - the process ends at none of them.
#[test]
fn a_lambda_whose_parameters_swallow_a_closing_bracket_never_ends_the_process() {
    let shapes: [Shape; 6] = [
        ("(lambda ) :", 512, |n| {
            format!("x = {}0\n", "(lambda ) : ".repeat(n))
        }),
        ("(lambda ) and a line end", 512, |n| {
            format!("{}0\n", "(lambda )\n: ".repeat(n))
        }),
        ("[lambda ] :", 512, |n| {
            format!("x = {}0\n", "[lambda ] : ".repeat(n))
        }),
        ("lambda and a line end", 512, |n| {
            format!("{}0\n", "lambda\n: (".repeat(n))
        }),
        ("lambda, a line end and a colon", 1_024, |n| {
            format!("{}0\n", "lambda\n: ".repeat(n))
        }),
        ("async", 2_046, |n| {
            format!("{}def f(): pass\n", "async ".repeat(n))
        }),
    ];

    assert_capped_and_never_ended(&shapes);
}
