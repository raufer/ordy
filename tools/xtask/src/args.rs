// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the command line: `verify [--fast | --tests] [--all] [--base REF] [--format F]`,
//! `gen [--check] [--format F]`, `doctor [--format F]` and
//! `semantic [--calibrate] [--base REF] [--format F]`, where `F` is
//! `text`, `json` or `github`; `hook …`, which [`crate::hook::parse`] reads;
//! `plan`, `listed`, `verdict`, `drift` and `scanned`, which the workflows
//! ask and `crate::ci` reads; `release`, a maintainer's, which
//! [`crate::changelog::release::command::parse`] reads; `explain
//! LINT-ID`, which prints a lint's row of the table
//! (`crate::lints::explain`); and `land [--check] NUMBER`, which
//! [`crate::land::parse`] reads.

use crate::changed::Base;
use crate::changelog::release;
use crate::ci::Ask;
use crate::finding::ToolFailure;
use crate::r#gen::command::Mode;
use crate::hook;
use crate::render::Format;
use crate::semantic::Asking;
use crate::stage::Scope;

/// Names what the command line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Judge the change.
    Verify {
        /// Which stages to run.
        scope: Scope,
        /// How to render the findings.
        format: Format,
        /// What the change is measured against.
        base: Base,
        /// Whether every stage runs over the whole workspace, the change
        /// still measured against `base` for the stages that judge it so.
        all: bool,
    },
    /// Write every generated file, or, with `--check`, find each stale one.
    Gen {
        /// Whether to write or to check.
        mode: Mode,
        /// How to render the findings.
        format: Format,
    },
    /// Check the pinned tools.
    Doctor {
        /// How to render the findings.
        format: Format,
    },
    /// Answer a hook of a coding harness.
    Hook(hook::Ask),
    /// Answer a workflow: `plan`, `listed`, `verdict`, `drift` or `scanned`.
    Ci(Ask),
    /// Ask a model the questions that no lint can answer.
    Semantic {
        /// Whether the change is asked about, or each rule's cases.
        asking: Asking,
        /// What the change is measured against.
        base: Base,
        /// How to render the findings.
        format: Format,
    },
    /// Prepare a release.
    Release(release::command::Ask),
    /// Print a lint's row of the table.
    Explain {
        /// The word that the command line gives as the lint's id.
        id: String,
    },
    /// Judge a pull request, and land it.
    Land(crate::land::Ask),
}

/// The instruction that every refused command line gets.
const USAGE: &str = "Run `cargo xtask verify [--fast | --tests] [--all] [--base REF] [--format text|json|github]`, `cargo xtask gen [--check] [--format text|json|github]`, `cargo xtask doctor [--format text|json|github]`, `cargo xtask hook stop|shell|edit|start --host claude` or `cargo xtask semantic [--calibrate] [--base REF] [--format text|json|github]`. The workflows run `cargo xtask plan`, `cargo xtask listed`, `cargo xtask verdict`, `cargo xtask drift` and `cargo xtask scanned`, and a maintainer `cargo xtask release`. `cargo xtask land [--check] NUMBER` judges a pull request and lands it. `cargo xtask explain LINT-ID` prints what a lint holds, where its rule is stated and how its findings are mended.";

/// The commands that the workflows ask, which `crate::ci` reads.
const ASKED: [&str; 5] = ["plan", "listed", "verdict", "drift", "scanned"];

/// Reads the arguments that follow `cargo xtask`.
///
/// # Errors
///
/// Returns a [`ToolFailure`] of `xtask` that names the word it cannot read.
pub fn parse(args: &[String]) -> Result<Command, ToolFailure> {
    let Some((command, rest)) = args.split_first() else {
        return Err(refused("The command line names no command.", USAGE));
    };
    if let Some(read) = elsewhere(command, rest) {
        return read;
    }
    let mut scope = None;
    let mut format = Format::Text;
    let mut base = Base::Default;
    let mut mode = Mode::Write;
    let mut all = false;
    let mut asking = Asking::Change;
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--fast" | "--tests" if command == "verify" => {
                let asked = if word == "--fast" {
                    Scope::Lints
                } else {
                    Scope::Tests
                };
                if scope.is_some_and(|already| already != asked) {
                    return Err(refused("`--fast` and `--tests` exclude each other.", USAGE));
                }
                scope = Some(asked);
            }
            "--check" if command == "gen" => mode = Mode::Check,
            "--all" if command == "verify" => all = true,
            "--calibrate" if command == "semantic" => asking = Asking::Cases,
            "--base" if command == "verify" || command == "semantic" => {
                base = match words.next() {
                    Some(name) if !name.starts_with('-') => Base::Given(name.clone()),
                    Some(_) | None => return Err(refused("`--base` is given no commit.", USAGE)),
                };
            }
            "--format" => {
                format = match words.next().map(String::as_str) {
                    Some("text") => Format::Text,
                    Some("json") => Format::Json,
                    Some("github") => Format::Github,
                    Some(other) => {
                        return Err(refused(
                            &format!("`--format {other}` names no format."),
                            USAGE,
                        ));
                    }
                    None => return Err(refused("`--format` is given no format.", USAGE)),
                };
            }
            other => {
                return Err(refused(
                    &format!("`{command}` takes no argument `{other}`."),
                    USAGE,
                ));
            }
        }
    }
    match command.as_str() {
        "verify" => Ok(Command::Verify {
            scope: scope.unwrap_or(Scope::All),
            format,
            base,
            all,
        }),
        "gen" => Ok(Command::Gen { mode, format }),
        "doctor" => Ok(Command::Doctor { format }),
        "semantic" => Ok(Command::Semantic {
            asking,
            base,
            format,
        }),
        other => Err(refused(
            &format!("`{other}` names no command of `cargo xtask`."),
            USAGE,
        )),
    }
}

/// Reads the words after a command that another part reads, or `explain`;
/// `None` for a command of this file's own options.
fn elsewhere(command: &str, rest: &[String]) -> Option<Result<Command, ToolFailure>> {
    match command {
        "hook" => Some(hook::parse(rest).map(Command::Hook)),
        word if ASKED.contains(&word) => Some(crate::ci::parse(command, rest).map(Command::Ci)),
        "release" => Some(release::command::parse(rest).map(Command::Release)),
        "explain" => Some(explain(rest)),
        "land" => Some(crate::land::parse(rest).map(Command::Land)),
        _ => None,
    }
}

/// Reads the words after `explain`: one word, the lint's id.
fn explain(rest: &[String]) -> Result<Command, ToolFailure> {
    match rest {
        [id] if !id.starts_with('-') => Ok(Command::Explain { id: id.clone() }),
        [] => Err(refused("`explain` is given no lint id.", USAGE)),
        [word] => Err(refused(
            &format!("`explain` takes no argument `{word}`."),
            USAGE,
        )),
        [_, more, ..] => Err(refused(
            &format!("`explain` takes one lint id, and `{more}` follows it."),
            USAGE,
        )),
    }
}

/// Returns the failure of `xtask` for a command line that it refuses: what
/// is wrong with it, and `usage`, the instruction that the refused command
/// gets.
pub(crate) fn refused(message: &str, usage: &str) -> ToolFailure {
    ToolFailure::new("xtask", message, usage)
}

#[cfg(test)]
mod tests {
    use super::{Command, parse};
    use crate::changed::Base;
    use crate::r#gen::command::Mode;
    use crate::render::Format;
    use crate::semantic::Asking;
    use crate::stage::Scope;

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    /// `verify` alone asks for every stage, in the text format.
    ///
    /// Scenario: the command line `verify` is read.
    ///
    /// Expected behavior:
    /// - it reads as `verify` with every stage as its scope, the text format, the default base, and `--all` not asked.
    #[test]
    fn verify_alone_runs_every_stage_in_text() {
        assert_eq!(
            parse(&words("verify")),
            Ok(Command::Verify {
                scope: Scope::All,
                format: Format::Text,
                base: Base::Default,
                all: false,
            })
        );
    }

    /// The flags choose the scope and the format.
    ///
    /// Scenario: three command lines are read: `verify --fast --format json`, `verify --tests --base origin/main --format github`, and `doctor`.
    ///
    /// Expected behavior:
    /// - the first reads as `verify` with the lints as its scope, the JSON format, the default base, and `--all` not asked;
    /// - the second reads as `verify` with the tests as its scope, the GitHub format, the base `origin/main`, and `--all` not asked;
    /// - the third reads as `doctor` in the text format.
    #[test]
    fn the_flags_choose_the_scope_and_the_format() {
        assert_eq!(
            parse(&words("verify --fast --format json")),
            Ok(Command::Verify {
                scope: Scope::Lints,
                format: Format::Json,
                base: Base::Default,
                all: false,
            })
        );
        assert_eq!(
            parse(&words("verify --tests --base origin/main --format github")),
            Ok(Command::Verify {
                scope: Scope::Tests,
                format: Format::Github,
                base: Base::Given("origin/main".to_owned()),
                all: false,
            })
        );
        assert_eq!(
            parse(&words("doctor")),
            Ok(Command::Doctor {
                format: Format::Text
            })
        );
    }

    /// `gen` is read as the mode that writes, and `gen --check` as the mode that checks.
    ///
    /// Scenario: the command lines `gen` and `gen --check --format json` are read.
    ///
    /// Expected behavior:
    /// - `gen` reads as `gen` in the mode that writes, in the text format;
    /// - `gen --check --format json` reads as `gen` in the mode that checks, in the JSON format.
    #[test]
    fn gen_is_read_as_the_mode_that_writes_and_gen_check_as_the_mode_that_checks() {
        assert_eq!(
            parse(&words("gen")),
            Ok(Command::Gen {
                mode: Mode::Write,
                format: Format::Text
            })
        );
        assert_eq!(
            parse(&words("gen --check --format json")),
            Ok(Command::Gen {
                mode: Mode::Check,
                format: Format::Json
            })
        );
    }

    /// `--all` is read for `verify` alone, and keeps the base.
    ///
    /// Scenario: `verify --all --base main`, then `--all` given to `gen` and
    /// to `doctor`.
    ///
    /// Expected behavior:
    /// - `verify` is asked for every stage over the whole workspace, against
    ///   `main`;
    /// - `gen` and `doctor` refuse the word.
    #[test]
    fn all_runs_every_stage_and_keeps_the_base() {
        assert_eq!(
            parse(&words("verify --all --base main")),
            Ok(Command::Verify {
                scope: Scope::All,
                format: Format::Text,
                base: Base::Given("main".to_owned()),
                all: true,
            })
        );
        assert!(parse(&words("gen --all")).is_err());
        assert!(parse(&words("doctor --all")).is_err());
    }

    /// `semantic` reads its base, its format and `--calibrate`, and no other command takes that word.
    ///
    /// Scenario: four command lines are read: `semantic`, `semantic --base
    /// origin/main --format json`, `semantic --calibrate`, and `verify
    /// --calibrate`.
    ///
    /// Expected behavior:
    /// - `semantic` alone asks about the change, against the default base,
    ///   in the text format;
    /// - the second asks about the change against `origin/main`, in JSON;
    /// - `--calibrate` asks about the cases;
    /// - `verify` refuses `--calibrate`.
    #[test]
    fn semantic_reads_its_base_its_format_and_calibrate() {
        assert_eq!(
            parse(&words("semantic")),
            Ok(Command::Semantic {
                asking: Asking::Change,
                base: Base::Default,
                format: Format::Text,
            })
        );
        assert_eq!(
            parse(&words("semantic --base origin/main --format json")),
            Ok(Command::Semantic {
                asking: Asking::Change,
                base: Base::Given("origin/main".to_owned()),
                format: Format::Json,
            })
        );
        assert_eq!(
            parse(&words("semantic --calibrate")),
            Ok(Command::Semantic {
                asking: Asking::Cases,
                base: Base::Default,
                format: Format::Text,
            })
        );
        assert!(parse(&words("verify --calibrate")).is_err());
    }

    /// A command line that cannot be read is refused with the usage.
    ///
    /// Scenario: thirteen command lines are read: `verify --fast --tests`; a flag given to a command that does not take it (`doctor --fast`, `doctor --check`, `verify --check`, `gen --fast`, `gen --base main`, `doctor --base main`); a flag with no value after it (`verify --format`, `verify --base`, `verify --base --fast`); a format that is none (`verify --format yaml`); a command that is none (`frob`); and no word at all.
    ///
    /// Expected behavior:
    /// - `verify --fast --tests` is refused with the message `` `--fast` and `--tests` exclude each other. ``;
    /// - a flag given to a command that does not take it is refused by the command and the flag, as in `` `doctor` takes no argument `--fast`. ``;
    /// - `--format` with nothing after it is refused with `` `--format` is given no format. ``, and `--base` with nothing or with another flag after it with `` `--base` is given no commit. ``;
    /// - `verify --format yaml` is refused with `` `--format yaml` names no format. ``, `frob` with `` `frob` names no command of `cargo xtask`. ``, and no word at all with `The command line names no command.`;
    /// - the fix of each of the thirteen is the usage, whole: the commands of its first sentence, each with its options, the sentence that names the commands that the workflows run, `plan`, `listed`, `verdict`, `drift` and `scanned`, and the maintainer's, `release`, the sentence on `land`, and the sentence on `explain`.
    #[test]
    fn a_line_that_cannot_be_read_is_refused_with_the_usage() {
        let usage = "Run `cargo xtask verify [--fast | --tests] [--all] [--base REF] [--format text|json|github]`, `cargo xtask gen [--check] [--format text|json|github]`, `cargo xtask doctor [--format text|json|github]`, `cargo xtask hook stop|shell|edit|start --host claude` or `cargo xtask semantic [--calibrate] [--base REF] [--format text|json|github]`. The workflows run `cargo xtask plan`, `cargo xtask listed`, `cargo xtask verdict`, `cargo xtask drift` and `cargo xtask scanned`, and a maintainer `cargo xtask release`. `cargo xtask land [--check] NUMBER` judges a pull request and lands it. `cargo xtask explain LINT-ID` prints what a lint holds, where its rule is stated and how its findings are mended.";
        let refusal =
            |line: &str| parse(&words(line)).map_err(|refused| (refused.message, refused.fix));
        let with = |message: &str| Err((message.to_owned(), usage.to_owned()));

        let refused = parse(&words("verify --fast --tests")).expect_err("they exclude each other");
        assert_eq!(
            refused.message,
            "`--fast` and `--tests` exclude each other."
        );
        assert_eq!(refused.fix, usage);

        assert_eq!(
            refusal("doctor --fast"),
            with("`doctor` takes no argument `--fast`.")
        );
        assert_eq!(
            refusal("doctor --check"),
            with("`doctor` takes no argument `--check`.")
        );
        assert_eq!(
            refusal("verify --check"),
            with("`verify` takes no argument `--check`.")
        );
        assert_eq!(
            refusal("gen --fast"),
            with("`gen` takes no argument `--fast`.")
        );
        assert_eq!(
            refusal("gen --base main"),
            with("`gen` takes no argument `--base`.")
        );
        assert_eq!(
            refusal("verify --format"),
            with("`--format` is given no format.")
        );
        assert_eq!(
            refusal("verify --base"),
            with("`--base` is given no commit.")
        );
        assert_eq!(
            refusal("verify --base --fast"),
            with("`--base` is given no commit.")
        );
        assert_eq!(
            refusal("doctor --base main"),
            with("`doctor` takes no argument `--base`.")
        );
        assert_eq!(
            refusal("verify --format yaml"),
            with("`--format yaml` names no format.")
        );
        assert_eq!(
            refusal("frob"),
            with("`frob` names no command of `cargo xtask`.")
        );
        assert_eq!(refusal(""), with("The command line names no command."));
    }

    /// `explain` takes one word, the lint's id, and nothing else.
    ///
    /// Scenario: four command lines are read: `explain MAP-001`; `explain` alone; `explain --fast`; and `explain MAP-001 MAP-002`.
    ///
    /// Expected behavior:
    /// - the first reads as `explain` with the word as its id, whatever the word is;
    /// - `explain` alone is refused with `` `explain` is given no lint id. ``;
    /// - a flag is refused with `` `explain` takes no argument `--fast`. ``;
    /// - a second word is refused with a message that names it;
    /// - the fix of each refusal opens with the usage's first words and closes with the sentence on `explain`.
    #[test]
    fn explain_takes_one_word_the_lint_s_id_and_nothing_else() {
        assert_eq!(
            parse(&words("explain MAP-001")),
            Ok(Command::Explain {
                id: "MAP-001".to_owned()
            })
        );
        for (line, message) in [
            ("explain", "`explain` is given no lint id."),
            ("explain --fast", "`explain` takes no argument `--fast`."),
            (
                "explain MAP-001 MAP-002",
                "`explain` takes one lint id, and `MAP-002` follows it.",
            ),
        ] {
            let refused = parse(&words(line)).expect_err("the line cannot be read");
            assert_eq!(refused.message, message, "{line}");
            assert!(
                refused.fix.starts_with("Run `cargo xtask verify "),
                "{line}"
            );
            assert!(
                refused.fix.ends_with("`cargo xtask explain LINT-ID` prints what a lint holds, where its rule is stated and how its findings are mended."),
                "{line}"
            );
        }
    }
}
