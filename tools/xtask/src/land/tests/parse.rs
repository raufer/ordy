// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command line of `land`.

use crate::args::{Command, parse as tool};
use crate::land::{Ask, Mode, parse};

/// Returns the words of `line`, as the shell passes them.
fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_owned).collect()
}

/// `land` reads one number, and `--check` before it or after it.
///
/// Scenario: the words `83`, `--check 83` and `83 --check` are read after
/// `land`, and the tool's command line `land --check 83` is read whole.
///
/// Expected behavior:
/// - `83` asks to land pull request 83;
/// - `--check 83` and `83 --check` each ask to check it;
/// - the tool reads `land --check 83` as the command `land` with that ask.
#[test]
fn land_reads_one_number_and_check_before_it_or_after_it() {
    let check = Ask {
        number: 83,
        mode: Mode::Check,
    };

    assert_eq!(
        parse(&words("83")),
        Ok(Ask {
            number: 83,
            mode: Mode::Land
        })
    );
    assert_eq!(parse(&words("--check 83")), Ok(check));
    assert_eq!(parse(&words("83 --check")), Ok(check));
    assert_eq!(tool(&words("land --check 83")), Ok(Command::Land(check)));
}

/// A command line of `land` that cannot be read is refused with its usage.
///
/// Scenario: ten lists of words are read after `land`: none; `x`; `0`;
/// `+83`; a number past the largest; `83 84`; `--fast 83`; `-1`;
/// `--check --check 83`; and `--check` alone.
///
/// Expected behavior:
/// - none, and `--check` alone, are refused with `` `land` is given no pull
///   request. ``;
/// - `x`, `0`, `+83` and the number past the largest are each refused as no
///   pull request's number, naming the word;
/// - `83 84` is refused naming both numbers;
/// - `--fast 83` and `-1` are refused as an argument that `land` does not
///   take;
/// - `--check --check 83` is refused as `--check` given twice;
/// - the fix of each is the usage of `land`, whole.
#[test]
fn a_command_line_of_land_that_cannot_be_read_is_refused_with_its_usage() {
    let usage = "Run `cargo xtask land --check <number>` to judge a pull request, or `cargo xtask land <number>` to judge it and land it.";
    let past = "18446744073709551616";
    let cases = [
        ("", "`land` is given no pull request.".to_owned()),
        ("--check", "`land` is given no pull request.".to_owned()),
        ("x", "`x` is no pull request's number.".to_owned()),
        ("0", "`0` is no pull request's number.".to_owned()),
        ("+83", "`+83` is no pull request's number.".to_owned()),
        (past, format!("`{past}` is no pull request's number.")),
        (
            "83 84",
            "`land` takes one pull request, and `84` follows `83`.".to_owned(),
        ),
        ("--fast 83", "`land` takes no argument `--fast`.".to_owned()),
        ("-1", "`land` takes no argument `-1`.".to_owned()),
        ("--check --check 83", "`--check` is given twice.".to_owned()),
    ];

    for (line, message) in cases {
        let refused = parse(&words(line)).expect_err("the words cannot be read");

        assert_eq!(refused.message, message, "{line}");
        assert_eq!(refused.fix, usage, "{line}");
    }
}
