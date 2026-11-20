// SPDX-License-Identifier: MIT OR Apache-2.0
//! The member's boundaries: import-linter over the contracts of the
//! member's `pyproject.toml`, read back from the report it prints.
//!
//! An import that a contract forbids is a finding at the line of the import,
//! a module that an exhaustive contract gives no layer is a finding at the
//! module's first line, and a file that does not parse, which stops
//! import-linter before any contract, is a finding at the line it names. A
//! report that reads as none of these, from a run that ends with a failure,
//! is import-linter's failure, never a pass.
//!
//! import-linter folds its lines at the width of the terminal, 80 columns
//! when there is none, which would cut a long module's name in two. It is
//! started with [`COLUMNS`] set, so that each line of its report is whole.

use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::stage::{Decision, Kind, Stage};
use crate::stages::python::{
    MEMBER, PROJECT, Said, decision, from_root, judged, others, starter, uv_run, without_member,
};
use crate::system::System;

/// The stage's name, and the id of its findings.
pub const NAME: &str = "import-linter";

/// The folder of the member that holds its package, from the member's
/// folder: where import-linter finds the package, and where a module's file
/// lies.
const SOURCE: &str = "src";

/// How the report opens the modules that an exhaustive contract gives no
/// layer.
const UNLISTED: &str = "The following modules are not listed as layers:";

/// What ends the heading of a forbidden import, after the two modules.
const FORBIDDEN: &str = " is not allowed to import ";

/// How the report opens the file that does not parse.
const UNPARSED: &str = "Syntax error in ";

/// The variable that sets the width import-linter folds its lines at, and
/// the width it is given: wider than any line of a report.
pub const COLUMNS: (&str, &str) = ("COLUMNS", "10000");

/// The member's boundaries.
#[derive(Debug, Default)]
pub struct Boundaries {
    /// What the stage adds to its note, once it has run.
    said: Said,
}

impl Stage for Boundaries {
    fn name(&self) -> &'static str {
        NAME
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        decision(context)
    }

    fn detail(&self, _context: &Context) -> Option<String> {
        self.said.said()
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        if let Some(outcome) = without_member(context, system, &self.said) {
            return outcome;
        }
        let invocation = uv_run(
            context,
            &["lint-imports", PROJECT, "--no-cache", "--no-logo"],
        )
        .with_env("PYTHONPATH", SOURCE)
        .with_env(COLUMNS.0, COLUMNS.1);
        match starter(context).launch(system, &invocation) {
            Ok(output) => {
                let mut findings: Vec<Finding> = broken(&output.stdout)
                    .iter()
                    .map(|broken| finding(broken, context, system))
                    .collect();
                findings.extend(unparsed(&output.stdout, context));
                findings.extend(others(context, system, NAME));
                judged(NAME, &invocation, &output, findings)
            }
            Err(failed) => failed,
        }
    }
}

/// Holds one thing that breaks a contract, as the report says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Broken {
    /// An import that the contract forbids.
    Import {
        /// The contract's name.
        contract: String,
        /// What the contract forbids, such as `a is not allowed to import b`.
        rule: String,
        /// The module that imports.
        from: String,
        /// The module it imports.
        to: String,
        /// The line of the import, counted from 1.
        line: u32,
    },
    /// A module that an exhaustive contract gives no layer.
    Unlisted {
        /// The contract's name.
        contract: String,
        /// The module.
        module: String,
    },
}

/// Returns what breaks each contract of import-linter's report. A broken
/// contract is a name over a line of dashes; under it, a heading `a is not
/// allowed to import b:` opens the chains of imports from `a` to `b`, each
/// chain's first link written `- x -> y (l.7)`, and a heading that says
/// which modules are not listed as layers opens them, each written
/// `- module`.
#[must_use]
pub fn broken(stdout: &str) -> Vec<Broken> {
    let lines: Vec<&str> = stdout.lines().collect();
    let mut found = Vec::new();
    let mut contract = String::new();
    let mut rule: Option<String> = None;
    let mut unlisted = false;
    for (index, text) in lines.iter().enumerate() {
        let line = text.trim();
        let underlined = lines
            .get(index + 1)
            .is_some_and(|next| !next.is_empty() && next.chars().all(|c| c == '-'));
        if underlined && !line.is_empty() && !line.starts_with('-') {
            line.clone_into(&mut contract);
            (rule, unlisted) = (None, false);
        } else if line == UNLISTED {
            (rule, unlisted) = (None, true);
        } else if let Some(heading) = line.strip_suffix(':')
            && heading.contains(FORBIDDEN)
        {
            (rule, unlisted) = (Some(heading.to_owned()), false);
        } else if let Some(item) = line.strip_prefix('-').map(str::trim)
            && !item.is_empty()
            && !item.starts_with('-')
        {
            if unlisted {
                found.push(Broken::Unlisted {
                    contract: contract.clone(),
                    module: item.to_owned(),
                });
            } else if let (Some(rule), Some((from, to, line))) = (&rule, link(item)) {
                found.push(Broken::Import {
                    contract: contract.clone(),
                    rule: rule.clone(),
                    from,
                    to,
                    line,
                });
            }
        }
    }
    found
}

/// Returns one finding for each file that the report says does not parse:
/// `Syntax error in path, line 27: text`. import-linter read no contract
/// then.
#[must_use]
pub fn unparsed(stdout: &str, context: &Context) -> Vec<Finding> {
    stdout
        .lines()
        .filter_map(|line| {
            let (path, rest) = line.trim().strip_prefix(UNPARSED)?.split_once(", line ")?;
            let (row, text) = rest.split_once(": ").unwrap_or((rest, ""));
            Some(Finding::new(
                NAME,
                &from_root(path.trim(), context),
                row.trim().parse().ok()?,
                &format!(
                    "The file does not parse, so import-linter read no contract. It stopped at: `{}`",
                    text.trim()
                ),
                "Correct the code at that line; the stages `ruff` and `pyright` say what is wrong with it",
            ))
        })
        .collect()
}

/// Reads one link of a chain, `x -> y (l.7)` or `x -> y (l.7, l.9)`: the two
/// modules and the first line.
fn link(item: &str) -> Option<(String, String, u32)> {
    let (from, rest) = item.split_once(" -> ")?;
    let (to, lines) = rest.split_once(" (l.")?;
    let digits: String = lines.chars().take_while(char::is_ascii_digit).collect();
    Some((
        from.trim().to_owned(),
        to.trim().to_owned(),
        digits.parse().ok()?,
    ))
}

/// Returns the finding for one thing that breaks a contract, at the file of
/// the module concerned.
fn finding(broken: &Broken, context: &Context, system: &dyn System) -> Finding {
    match broken {
        Broken::Import {
            contract,
            rule,
            from,
            to,
            line,
        } => Finding::new(
            NAME,
            &file(from, context, system),
            *line,
            &format!("`{from}` imports `{to}`, and the contract `{contract}` says that {rule}"),
            &format!(
                "Remove the import, or move what both modules need into a module below both; the contracts are in `{MEMBER}/{PROJECT}`"
            ),
        ),
        Broken::Unlisted { contract, module } => Finding::new(
            NAME,
            &file(module, context, system),
            1,
            &format!("The module `{module}` has no layer in the contract `{contract}`"),
            &format!(
                "Give it its place in `layers` of that contract in `{MEMBER}/{PROJECT}`, above every module it imports"
            ),
        ),
    }
}

/// Returns the file of `module`, from the root: the module's own file when
/// it is there, else the `__init__.py` of its package.
fn file(module: &str, context: &Context, system: &dyn System) -> String {
    let inner = module.replace('.', "/");
    let own = format!("{MEMBER}/{SOURCE}/{inner}.py");
    if system.read(&context.root.join(&own)).is_ok() {
        own
    } else {
        format!("{MEMBER}/{SOURCE}/{inner}/__init__.py")
    }
}
