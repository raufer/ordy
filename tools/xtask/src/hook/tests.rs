// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command line of `cargo xtask hook`: each event it names, and each
//! line it refuses.

use super::{Ask, Host, Kind, parse};

/// The words of a command line, cut at blanks.
fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_owned).collect()
}

/// The command line names one of four events and the one harness.
///
/// Scenario: each event with `--host claude`; then seven lines that are
/// refused: no event; no host, without the flag and with it; a host of
/// another name; an event of another name; and one more word, before the
/// host and after it.
///
/// Expected behavior:
/// - each of the four events is read, for Claude Code;
/// - each of the other seven lines is refused, in a sentence that names
///   what is wrong, with the hook's usage as its fix, whole.
#[test]
fn the_command_line_names_an_event_and_a_harness() {
    for (word, kind) in [
        ("stop", Kind::Stop),
        ("shell", Kind::Shell),
        ("edit", Kind::Edit),
        ("start", Kind::Start),
    ] {
        assert_eq!(
            parse(&words(&format!("{word} --host claude"))),
            Ok(Ask {
                kind,
                host: Host::Claude
            })
        );
    }
    let usage = "Run `cargo xtask hook stop|shell|edit|start --host claude`, with the harness's input on standard input.";
    let refused = |line: &str| {
        let failure = parse(&words(line)).expect_err("the line is refused");
        assert_eq!(failure.fix, usage, "{line}");
        failure.message
    };
    assert_eq!(refused(""), "`hook` is given no event.");
    assert_eq!(refused("stop"), "`hook` is given no `--host`.");
    assert_eq!(refused("stop --host"), "`hook` is given no `--host`.");
    assert_eq!(
        refused("stop --host codex"),
        "`--host codex` names no harness."
    );
    assert_eq!(
        refused("merge --host claude"),
        "`hook merge` names no event."
    );
    assert_eq!(
        refused("stop --fast --host claude"),
        "`hook` takes no argument `--fast`."
    );
    assert_eq!(
        refused("stop --host claude now"),
        "`hook` takes no argument `--host`."
    );
}
