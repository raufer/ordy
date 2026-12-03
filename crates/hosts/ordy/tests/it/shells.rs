// SPDX-License-Identifier: MIT OR Apache-2.0
//! The next actions of a question that names a file whose path a shell or a selector reads apart, run as written in `bash` and in `zsh`, from the top and from a folder below it (section 5 of `docs/spec/questions.md`).

use std::path::Path;
use std::process::{Command, Stdio};

use formats::{Outcome, Output};

use crate::profile::{Made, fresh, placed, ran};

/// The paths of the files that each import `pkg.hub`, each with what a shell or a selector reads apart in it: a space, a single quote, a dollar, braces, a letter outside ASCII, a part that opens with `-`, and a tilde.
const ODD: [&str; 7] = [
    "a b.py",
    "it's.py",
    "cost$x.py",
    "t{{ x }}.py",
    "café.py",
    "pkg/-dash.py",
    "~home.py",
];

/// Returns `path` as a selector names it: `//` and the path, in double quotes where it holds a space.
fn named(path: &str) -> String {
    if path.contains(' ') {
        format!("\"//{path}\"")
    } else {
        format!("//{path}")
    }
}

/// Returns the line that `shell` prints running `line` in `folder`, with the program's own folder first on the path and `HOME` at `home`, or `None` where the shell cannot be started or prints no line of the program.
fn in_shell(shell: &str, line: &str, folder: &Path, home: &Path) -> Option<Output> {
    let program = Path::new(env!("CARGO_BIN_EXE_ordy"));
    let mut path = program.parent()?.as_os_str().to_owned();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    let flags: &[&str] = if shell == "zsh" {
        &["-f", "-c"]
    } else {
        &["-c"]
    };
    let printed = Command::new(shell)
        .args(flags)
        .arg(line)
        .current_dir(folder)
        .env_clear()
        .env("PATH", path)
        .env("HOME", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    Output::read(&String::from_utf8_lossy(&printed.stdout)).ok()
}

/// Returns the shells that this machine runs: `bash`, and `zsh` where it is there.
fn shells() -> Vec<&'static str> {
    ["bash", "zsh"]
        .into_iter()
        .filter(|shell| {
            Command::new(shell)
                .args(["-c", "true"])
                .stdin(Stdio::null())
                .status()
                .is_ok_and(|status| status.success())
        })
        .collect()
}

/// Returns the commands of the next actions of `output` that ask a question.
fn offered(output: &Output) -> Vec<String> {
    output
        .next_actions()
        .iter()
        .map(|action| action.command.clone())
        .filter(|command| !command.starts_with("ordy describe"))
        .collect()
}

/// Each next action that names a file whose path a shell or a selector reads apart runs as written in `bash` and in `zsh`, from the top and from a folder below it, and answers with a result.
///
/// Scenario: in a repository that `git` made, `pkg/hub.py` imports `pkg.leaf`, and each file of [`ODD`] imports `pkg.hub`. The program is asked, with no shell, `why <file> --to //pkg/leaf.py` of each, the file named as a selector names it; each next action that asks a question is run as written by each shell that the machine has, `bash` always and `zsh` where it is there, at the top and in `pkg`.
///
/// Expected behavior:
/// - the repository is made, and `bash` runs;
/// - each question is answered with a chain of two hops, and offers two actions: another route, from the file, avoiding `//pkg/hub.py`, and what loads `//pkg/leaf.py`;
/// - each action, in each shell and from each folder, is answered with a result, the same line in each, and the other route's `from` is the file as a selector names it.
#[test]
fn each_next_action_naming_an_odd_path_runs_as_written_in_each_shell() {
    let (top, home) =
        fresh("shells").unwrap_or_else(|error| panic!("the room is not made: {error}"));
    let _made = Made(vec![top.clone(), home.clone()]);
    let files = [
        ("pyproject.toml", "[project]\nname = \"odd\"\n"),
        ("pkg/__init__.py", ""),
        ("pkg/hub.py", "import pkg.leaf\n"),
        ("pkg/leaf.py", ""),
    ];
    for (path, text) in files {
        placed(&top, path, text).unwrap();
    }
    for path in ODD {
        placed(&top, path, "import pkg.hub\n").unwrap();
    }
    let made = ran(
        "git",
        &["init", "--quiet"],
        &top,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let shells = shells();
    let mut wrong = Vec::new();

    for path in ODD {
        let words = ["why", &named(path), "--to", "//pkg/leaf.py"];
        let asked = ran(
            env!("CARGO_BIN_EXE_ordy"),
            &words,
            &top,
            &[("HOME", home.as_path())],
        )
        .unwrap();
        let actions = Output::read(&String::from_utf8_lossy(&asked.stdout))
            .map_or_else(|_| Vec::new(), |output| offered(&output));
        if actions.len() != 2 {
            wrong.push(format!("`{path}` offers {actions:?}"));
        }
        for action in &actions {
            let mut lines = Vec::new();
            for shell in &shells {
                for folder in [top.clone(), top.join("pkg")] {
                    let output = in_shell(shell, action, &folder, &home);
                    let answered = output
                        .as_ref()
                        .filter(|output| matches!(output.outcome(), Outcome::Result { .. }));
                    lines.push(answered.map(Output::line));
                }
            }
            let first = lines.first().cloned().flatten();
            let from = first.as_deref().is_some_and(|line| {
                !action.starts_with("ordy why")
                    || line.contains(&format!("\"from\":{}", json_text(&named(path))))
            });
            if first.is_none() || lines.iter().any(|line| *line != first) || !from {
                wrong.push(format!("`{action}`: {lines:?}"));
            }
        }
    }

    assert!(made.status.success());
    assert!(shells.contains(&"bash"), "{shells:?}");
    assert_eq!(wrong, Vec::<String>::new());
}

/// Returns `text` as a JSON string writes it: in double quotes, each double quote and backslash of it after a backslash.
fn json_text(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
