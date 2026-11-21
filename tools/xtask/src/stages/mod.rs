// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stages that `verify` runs over this repository, and what they share:
//! starting a tool, and telling a tool's findings from its failure.
//!
//! Each stage reads its tool's own report into findings. A tool that exits
//! non-zero and reports nothing that reads as a finding has failed.

pub mod cargo_lints;
pub mod cargo_messages;
pub mod clippy;
pub mod dependencies;
pub mod doc;
pub mod doctest;
pub mod format;
pub mod graph;
pub mod guides;
pub mod nextest;
pub mod python;
pub mod reuse;
pub mod source;

use std::path::Path;

use crate::affected;
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::junit::{self, Failed};
use crate::stage::{Decision, Stage};
use crate::stages::graph::Graph;
use crate::system::{Invocation, Output, RunError, System};

/// How to install cargo, which every cargo command needs.
pub const CARGO_INSTALL: &str =
    "Install the Rust toolchain with `rustup`, and put `cargo` on `PATH`.";

/// Returns every stage of `verify`, in the order their notes are shown: the
/// lints, which are the format, the compiler's, Clippy's and cargo's own
/// lints, the documentation, the licences, the known findings with the
/// trailers of [`crate::known`], the map, the dependencies' policy and the
/// upstream ledger; then the tests and the doc tests; then the stages of
/// the Python member, its own lints before its tests. `graph` is what the
/// doc tests read of the workspace. After the upstream ledger come each
/// crate's inheritance of the workspace's lints and the sizes of
/// [`crate::rules`].
/// The tracked files of [`crate::rules::tracked`] follow the sizes, and the
/// hubs of [`guides`] follow those.
/// The rule files of the semantic tier and their cases, as far as no model is
/// asked ([`crate::semantic::rules::whole`]), follow the hubs.
/// The changelog's data, of [`crate::changelog`], follows them, and the lints
/// that read the source's syntax ([`source`]) follow it; the workflows' own
/// lint, of [`crate::ci::zizmor`], follows those.
///
/// No stage compiles the crates that depend on a changed one: they are CI's,
/// so that `verify` after a one-line edit stays within seconds.
#[must_use]
pub fn standard(graph: &Graph) -> Vec<Box<dyn Stage>> {
    vec![
        Box::new(format::Format),
        Box::new(clippy::Clippy),
        Box::new(doc::Doc),
        Box::new(reuse::Reuse),
        Box::new(crate::known::Known::new(&crate::known::list::PRODUCERS)),
        Box::new(crate::map::Map),
        Box::new(dependencies::deny::Deny),
        Box::new(crate::upstream::Upstream),
        Box::new(crate::rules::inherit::Inheritance),
        crate::known::listed::listed(
            Box::new(crate::rules::size::Sizes),
            &crate::known::list::PRODUCERS,
        ),
        Box::new(crate::rules::tracked::Tracked::default()),
        Box::new(guides::Guides),
        Box::new(crate::semantic::rules::whole::SemanticFiles),
        Box::new(crate::changelog::stage::Changelog),
        Box::new(source::Source),
        Box::new(crate::ci::zizmor::Zizmor),
        Box::new(nextest::Nextest),
        Box::new(doctest::Doctest::new(graph)),
        Box::new(python::format::Format::default()),
        Box::new(python::lint::Lint::default()),
        Box::new(python::types::Types::default()),
        Box::new(python::boundaries::Boundaries::default()),
        Box::new(python::pytest::Pytest::default()),
    ]
}

/// Holds a tool's name as a person installs it, and how to install it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    /// The tool's name.
    pub name: String,
    /// What to do when it is missing, as an instruction.
    pub install: String,
}

impl Tool {
    /// Returns a tool with its name and how to install it.
    #[must_use]
    pub fn new(name: &str, install: &str) -> Self {
        Self {
            name: name.to_owned(),
            install: install.to_owned(),
        }
    }

    /// Runs `invocation` as this tool. A program that cannot start is the
    /// failure of that program, which is cargo when this tool is a cargo
    /// command.
    ///
    /// # Errors
    ///
    /// Returns an [`Outcome`] that holds the failure when it cannot start.
    pub fn launch(&self, system: &dyn System, invocation: &Invocation) -> Result<Output, Outcome> {
        system.run(invocation).map_err(|error| {
            let program = invocation.name();
            let message = match error {
                RunError::NotFound => format!("The program `{program}` was not found on `PATH`."),
                RunError::Refused(why) => format!("The program `{program}` could not start: {why}"),
            };
            let install = if program == "cargo" && self.name != "cargo" {
                CARGO_INSTALL
            } else {
                &self.install
            };
            Outcome::failed(ToolFailure::new(&program, &message, install))
        })
    }

    /// Returns the failed cases of the `JUnit` report at `report`. No report
    /// is no case: the tool stopped before it wrote one, and its exit decides.
    ///
    /// # Errors
    ///
    /// Returns this tool's failure when the report is there and cannot be read.
    pub fn cases(&self, system: &dyn System, report: &Path) -> Result<Vec<Failed>, ToolFailure> {
        let Ok(xml) = system.read(report) else {
            return Ok(Vec::new());
        };
        junit::failed(&xml).map_err(|why| {
            ToolFailure::new(
                &self.name,
                &format!("The report `{}` cannot be read: {why}", report.display()),
                &format!(
                    "Read `{}` by hand, and run `cargo xtask verify` again.",
                    report.display()
                ),
            )
        })
    }

    /// Returns the outcome of a run: its findings when it reported any, clean
    /// when it exited 0, and else this tool's failure. A cargo command that
    /// cargo does not have is a tool that is not installed.
    #[must_use]
    pub fn judge(
        &self,
        invocation: &Invocation,
        output: &Output,
        findings: Vec<Finding>,
    ) -> Outcome {
        if !findings.is_empty() || output.succeeded() {
            return Outcome::found(findings);
        }
        if output.stderr.contains("error: no such command") {
            let message = format!(
                "`{}` is not a command that cargo has, so `{}` is not installed.",
                invocation.short(),
                self.name
            );
            return Outcome::failed(ToolFailure::new(&self.name, &message, &self.install));
        }
        let code = output
            .code
            .map_or_else(|| "a signal".to_owned(), |code| format!("code {code}"));
        let message = format!(
            "`{}` ended with {code} and reported no finding. It printed: {}",
            invocation.short(),
            output.last_words()
        );
        let fix = format!(
            "Run `{}` alone to read the whole of its output, and correct what stops it.",
            invocation.shown()
        );
        Outcome::failed(ToolFailure::new(&self.name, &message, &fix))
    }
}

/// Returns an invocation of cargo at the repository's root.
#[must_use]
pub fn cargo(context: &Context, args: &[&str]) -> Invocation {
    Invocation::new(&context.cargo, args, &context.root)
}

/// Returns an invocation of cargo with `command`, then the arguments that
/// choose the crates the change affects (`whole` for the workspace), then
/// `rest`.
#[must_use]
pub fn cargo_for(context: &Context, command: &[&str], whole: &str, rest: &[&str]) -> Invocation {
    let chosen = affected::packages(&affected::scope(context), whole);
    let mut args: Vec<&str> = command.to_vec();
    args.extend(chosen.iter().map(String::as_str));
    args.extend_from_slice(rest);
    cargo(context, &args)
}

/// Returns whether the change affects a crate of the Rust workspace, the
/// decision of every stage that runs cargo.
#[must_use]
pub fn rust_decision(context: &Context) -> Decision {
    match affected::scope(context) {
        affected::Scope::Nothing => Decision::Skip(no_crate(context)),
        affected::Scope::Workspace | affected::Scope::Crates(_) => Decision::Run,
    }
}

/// Returns why a stage that runs cargo does not run for a change that
/// affects no crate.
#[must_use]
pub fn no_crate(context: &Context) -> String {
    context
        .change
        .untouched("no Rust crate and no file of the workspace's build")
}

/// Returns a finding at `path`'s first line, for a fact about a whole file.
#[must_use]
pub fn at_file(lint: &str, path: &str, message: &str, fix: &str) -> Finding {
    Finding::new(lint, path, 1, message, fix)
}

/// Returns the names in backticks, joined as a list in prose: `a`, `a and b`,
/// `a, b and c`; "nothing" for none.
#[must_use]
pub fn quoted(names: &[impl AsRef<str>]) -> String {
    let names: Vec<String> = names
        .iter()
        .map(|name| format!("`{}`", name.as_ref()))
        .collect();
    joined(&names)
}

/// Returns the items joined as a list in prose: `a`, `a and b`, `a, b and c`;
/// "nothing" for none.
#[must_use]
pub fn joined(items: &[String]) -> String {
    match items.split_last() {
        None => "nothing".to_owned(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::quoted;

    /// Names are joined as a list in prose.
    ///
    /// Scenario: no name, one name, two names and three names are each put in backticks and joined.
    ///
    /// Expected behavior:
    /// - no name gives `nothing`;
    /// - `a` alone gives `` `a` ``;
    /// - `a` and `b` give `` `a` and `b` ``;
    /// - `a`, `b` and `c` give `` `a`, `b` and `c` ``.
    #[test]
    fn names_are_joined_as_a_list_in_prose() {
        assert_eq!(quoted(&[] as &[&str]), "nothing");
        assert_eq!(quoted(&["a"]), "`a`");
        assert_eq!(quoted(&["a", "b"]), "`a` and `b`");
        assert_eq!(quoted(&["a", "b", "c"]), "`a`, `b` and `c`");
    }
}
