// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fake machine with a far side: it answers each scan of perch by the
//! text of the file that the scan's view holds, and reads back what the
//! tool wrote, so that a second run finds the answers that the first kept.
//! An `npm ci` that succeeds leaves perch in its folder, at the version
//! that the machine is told, as a real install does. Its tracked files are
//! the files that it holds, unless a test lists them. A machine that holds
//! no file of cases reads one with a case for each rule of its rule files,
//! so that a test of something else states only what it is about; a test
//! of the cases, or of a rule that has none, states its own file. A folder that the
//! tool removes is gone: nothing written in it before reads any longer.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use serde_json::json;
use xtask::system::{Invocation, Output, RunError, System};

use crate::fake::{Answer, Fake, Run, exits};

/// The endpoint that the stand-in machine names.
pub(crate) const ENDPOINT: &str = "https://far.example/systemone";

/// The file that the stand-in change edits.
pub(crate) const PATH: &str = "crates/a/src/lib.rs";

/// Where the stand-in rule is read from.
pub(crate) const RULES: &str = "/r/.perch/rules/tests.yaml";

/// A rule of tests over the Rust files of `crates/`, with a floor of 70,
/// that gates.
pub(crate) const RULE: &str = "- name: TEST-005.outcomes\n  where: \"crates/**/*.rs\"\n  each: test\n  min: 70\n  gate: true\n  ensure: >-\n    Every outcome that the list names is asserted.\n";

/// The file as the change leaves it: one test, `planted`, on line 4.
pub(crate) const HEAD: &str = "// The head.\n\n#[test]\nfn planted() {}\n";

/// The file as the base holds it: the same test, on line 4.
pub(crate) const BASE: &str = "// The base.\n\n#[test]\nfn planted() {}\n";

/// The finding of `planted` when it fires at 86% under [`RULE`].
pub(crate) const FINDING: &str = "[TEST-005.outcomes] crates/a/src/lib.rs:4: The model is 86% sure that `planted` breaks the rule, whose floor is 70%: Every outcome that the list names is asserted. — fix: Change `planted` so that the rule holds. Where the model is wrong, write `// perch: ignore[TEST-005.outcomes] -- <why>` on a line of its own directly above it, with nothing between the two but comment lines and attributes.";

/// The fake machine, with a far side.
pub(crate) struct Far {
    pub(crate) fake: Fake,
    /// Every file that the tool wrote, in order: the record of a run.
    written: Mutex<Vec<(PathBuf, String)>>,
    /// Each folder that the tool removed, with how many files had been
    /// written by then.
    removed: Mutex<Vec<(PathBuf, usize)>>,
    /// For each text sought in a scanned file, the answers given in turn,
    /// the last one from then on, and how many were given.
    scans: Vec<(String, Vec<Answer>, Mutex<usize>)>,
    /// The version of perch that an install leaves.
    version: String,
    /// The folders in which `npm ci` succeeded.
    installs: Mutex<Vec<PathBuf>>,
    /// Whether the machine refuses to remove a folder.
    keeps: bool,
}

/// The file of the labelled cases.
pub(crate) const CASES: &str = "/r/.perch/rules/cases.toml";

/// Where an install holds perch's own description, from its folder.
const INSTALLED: &str = "node_modules/@lakeday/perch/package.json";

/// The folder that every install lies under.
pub(crate) const INSTALLS: &str = "/r/target/xtask/semantic/perch";

/// One unit of a report: its name, its line and its probability.
pub(crate) type Unit<'a> = (&'a str, u32, f64);

/// One rule of a report: its id, how many units perch read under it, and
/// the units that perch lists.
pub(crate) type Read<'a> = (&'a str, u32, &'a [Unit<'a>]);

/// What perch prints for a scan of `path`: for each rule, how many units
/// it read, and the name, the line and the probability of each unit it
/// lists; in the form of the recorded report.
pub(crate) fn report(path: &str, rules: &[Read<'_>]) -> String {
    let coverage: Vec<_> = rules
        .iter()
        .map(|(rule, read, units)| {
            json!({"name": rule, "from": "perch.yaml", "units": read, "broken": units.len()})
        })
        .collect();
    let broken: Vec<_> = rules
        .iter()
        .flat_map(|(rule, _, units)| {
            units.iter().map(move |(unit, line, sure)| {
                json!({"rule": rule, "path": path, "name": unit, "line": line, "broken": sure})
            })
        })
        .collect();
    json!({
        "run": {"status": "complete", "failed": [], "incomplete": [], "coverage": coverage, "broken": broken},
        "usage": {"jev-1.14.0": {"requests": broken.len(), "cost": 0.000_025}},
    })
    .to_string()
}

/// The answer of a scan that read `planted` under the stand-in rule, with
/// the probability `sure`.
pub(crate) fn planted(sure: f64) -> Answer {
    exits(
        0,
        &report(PATH, &[("TEST-005.outcomes", 1, &[("planted", 4, sure)])]),
    )
}

impl Far {
    /// The machine `fake`, with git's plumbing answering as git does.
    pub(crate) fn on(fake: Fake) -> Self {
        let fake = fake
            .answering(
                "git write-tree",
                exits(0, "4b825dc642cb6eb9a060e54bf8d69288fbee4904\n"),
            )
            .answering(
                "git commit-tree",
                exits(0, "1111111111111111111111111111111111111111\n"),
            );
        Self {
            fake,
            written: Mutex::new(Vec::new()),
            removed: Mutex::new(Vec::new()),
            scans: Vec::new(),
            version: "0.5.2".to_owned(),
            installs: Mutex::new(Vec::new()),
            keeps: false,
        }
    }

    /// The same machine, which refuses to remove any folder.
    pub(crate) fn keeping_folders(mut self) -> Self {
        self.keeps = true;
        self
    }

    /// The same machine, on which an install leaves perch at `version`.
    pub(crate) fn installing(mut self, version: &str) -> Self {
        version.clone_into(&mut self.version);
        self
    }

    /// The same machine without anything of the installs: what the tool
    /// wrote under their folder, and what npm left there. The answers that
    /// a run kept stay.
    pub(crate) fn uninstalled(self) -> Self {
        if let (Ok(written), Ok(mut removed)) = (self.written.lock(), self.removed.lock()) {
            removed.push((PathBuf::from(INSTALLS), written.len()));
        }
        if let Ok(mut installs) = self.installs.lock() {
            installs.clear();
        }
        self
    }

    /// The folders in which `npm ci` succeeded, in order.
    pub(crate) fn installs(&self) -> Vec<PathBuf> {
        self.installs
            .lock()
            .map_or_else(|_| Vec::new(), |installs| installs.clone())
    }

    /// The clean machine in git, whose change edits [`PATH`] to `head`
    /// under the rule file `rules`, and whose base holds [`BASE`] there.
    pub(crate) fn changed(rules: &str, head: &str) -> Self {
        Self::on(
            Fake::clean()
                .with_var("PERCH_BASE_URL", ENDPOINT)
                .in_git(&format!("M\0{PATH}\0"), "")
                .with_file(RULES, rules)
                .with_file(&format!("/r/{PATH}"), head)
                .answering("git ls-tree", exits(0, &format!("{PATH}\0")))
                .answering("git show", exits(0, BASE)),
        )
    }

    /// The same machine, answering `answer` to every scan of a file whose
    /// text holds `needle`.
    pub(crate) fn scanning(self, needle: &str, answer: Answer) -> Self {
        self.scanning_in_turn(needle, vec![answer])
    }

    /// The same machine, answering the scans of a file whose text holds
    /// `needle` with `answers` in turn, and with the last from then on.
    pub(crate) fn scanning_in_turn(mut self, needle: &str, answers: Vec<Answer>) -> Self {
        self.scans.push((needle.to_owned(), answers, Mutex::new(0)));
        self
    }

    /// The same machine with its fake changed by `change`, keeping what the
    /// tool wrote: the machine as a later run finds it.
    pub(crate) fn later(mut self, change: impl FnOnce(Fake) -> Fake) -> Self {
        self.fake = change(self.fake);
        self
    }

    /// The text last written to a file whose path ends with `suffix`.
    pub(crate) fn wrote(&self, suffix: &str) -> Option<String> {
        let written = self.written.lock().ok()?;
        let last = written
            .iter()
            .rev()
            .find(|(file, _)| file.ends_with(suffix));
        last.map(|(_, text)| text.clone())
    }

    /// Each text written to a file whose path ends with `suffix`, in the
    /// order they were written.
    pub(crate) fn wrote_each(&self, suffix: &str) -> Vec<String> {
        let written = self.written.lock();
        let texts = written.iter().flat_map(|written| written.iter());
        texts
            .filter(|(file, _)| file.ends_with(suffix))
            .map(|(_, text)| text.clone())
            .collect()
    }

    /// Every path that the tool wrote, in order.
    pub(crate) fn paths(&self) -> Vec<PathBuf> {
        self.written.lock().map_or_else(
            |_| Vec::new(),
            |written| written.iter().map(|(file, _)| file.clone()).collect(),
        )
    }

    /// The folders that the tool removed, in order.
    pub(crate) fn removed(&self) -> Vec<PathBuf> {
        self.removed.lock().map_or_else(
            |_| Vec::new(),
            |removed| removed.iter().map(|(folder, _)| folder.clone()).collect(),
        )
    }

    /// How many scans of perch were started.
    pub(crate) fn scans(&self) -> usize {
        self.fake.lines(" scan ").len()
    }

    /// What git answers to `invocation`: where it lists the tracked files
    /// and the machine was given none to list, every file that the machine
    /// holds under the root, so that a rule covers what a test edits.
    fn tracking(&self, invocation: &Invocation, output: Output) -> Output {
        let lists = invocation.shown().contains("git ls-files -z --cached");
        if !lists || !output.stdout.is_empty() {
            return output;
        }
        let held = self.fake.files.iter().filter_map(|(file, _)| {
            let path = file.strip_prefix("/r/").ok()?;
            Some(format!("{}\0", path.to_string_lossy()))
        });
        Output {
            stdout: held.collect(),
            ..output
        }
    }

    /// A file of cases for the machine's rule files, where it holds none:
    /// one text planted outside every rule's reach, and one case of it for
    /// each rule that reads.
    fn labelled(&self) -> String {
        use xtask::semantic::rules::{Each, parse};
        let planted =
            "[[planted]]\npath = \"planted/case.rs\"\ntext = '''\n#[test]\nfn case() {}\n'''\n";
        let files = self.fake.list(Path::new("/r/.perch/rules"));
        let rules = files
            .iter()
            .filter(|file| {
                file.extension()
                    .is_some_and(|extension| extension == "yaml")
            })
            .flat_map(|file| parse("", &self.fake.read(file).unwrap_or_default()).0);
        let cases = rules.map(|rule| {
            let unit = match rule.each {
                Each::File => "",
                Each::Method | Each::Test => "::case",
            };
            format!(
                "\n[[case]]\nrule = \"{}\"\ntarget = \"planted/case.rs{unit}\"\nexpect = \"quiet\"\nwhy = \"a stand-in case\"\n",
                rule.id
            )
        });
        std::iter::once(planted.to_owned()).chain(cases).collect()
    }

    /// The text of the file that a scan started by `invocation` is of, and
    /// the rules of its view.
    fn scanned(&self, invocation: &Invocation) -> Option<(String, String)> {
        let at = invocation.args.iter().position(|arg| arg == "scan")?;
        let path = invocation.args.get(at + 1)?;
        let text = self.read(&invocation.cwd.join(path)).ok()?;
        let rules = self
            .read(&invocation.cwd.join(".perch/rules/asked.yaml"))
            .ok()?;
        Some((text, rules))
    }
}

impl System for Far {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        let recorded = self
            .fake
            .run(invocation)
            .map(|output| self.tracking(invocation, output));
        let installed = invocation.shown().starts_with("npm ci")
            && recorded.as_ref().is_ok_and(Output::succeeded);
        if let (true, Ok(mut installs)) = (installed, self.installs.lock()) {
            installs.push(invocation.cwd.clone());
        }
        let Some((text, rules)) = self.scanned(invocation) else {
            return recorded;
        };
        let found = self
            .scans
            .iter()
            .find(|(needle, _, _)| text.contains(needle.as_str()));
        let answer = found.and_then(|(_, answers, given)| {
            let mut given = given.lock().ok()?;
            let turn = (*given).min(answers.len().saturating_sub(1));
            *given += 1;
            answers.get(turn).cloned()
        });
        match answer {
            Some(Answer::Exits(code, stdout, stderr)) => Ok(Output {
                code: Some(code),
                stdout,
                stderr,
            }),
            Some(Answer::Missing) => Err(RunError::NotFound),
            // A scan that no test answers reads one unit under each rule of
            // its view, and lists none: every answer is quiet.
            None => {
                let shown: serde_json::Value = serde_json::from_str(&rules).unwrap_or_default();
                let named = shown.as_array().into_iter().flatten();
                let quiet: Vec<Read<'_>> = named
                    .filter_map(|rule| rule.get("name")?.as_str())
                    .map(|rule| (rule, 1, &[][..]))
                    .collect();
                Ok(Output {
                    code: Some(0),
                    stdout: report("", &quiet),
                    stderr: String::new(),
                })
            }
        }
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        let installs = self.installs.lock().map_err(|_| "poisoned".to_owned())?;
        if installs.iter().any(|folder| folder.join(INSTALLED) == path) {
            return Ok(json!({"name": "@lakeday/perch", "version": self.version}).to_string());
        }
        let written = self.written.lock().map_err(|_| "poisoned".to_owned())?;
        let removed = self.removed.lock().map_err(|_| "poisoned".to_owned())?;
        match written.iter().rposition(|(file, _)| file == path) {
            Some(at)
                if removed
                    .iter()
                    .any(|(folder, by)| path.starts_with(folder) && *by > at) =>
            {
                Err("No such file or directory".to_owned())
            }
            Some(at) => Ok(written
                .get(at)
                .map_or_else(String::new, |(_, text)| text.clone())),
            None if path == Path::new(CASES) => {
                (self.fake.read(path)).or_else(|_| Ok(self.labelled()))
            }
            None => self.fake.read(path),
        }
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        self.fake.remove(path)
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        self.fake.write(path, text)?;
        if let Ok(mut written) = self.written.lock() {
            written.push((path.to_path_buf(), text.to_owned()));
        }
        Ok(())
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        self.fake.list(directory)
    }

    fn is_link(&self, path: &Path) -> bool {
        self.fake.is_link(path)
    }

    fn remove_folder(&self, path: &Path) -> Result<(), String> {
        if self.keeps {
            return Err("Directory not empty".to_owned());
        }
        let written = self.written.lock().map_err(|_| "poisoned".to_owned())?;
        let mut removed = self.removed.lock().map_err(|_| "poisoned".to_owned())?;
        removed.push((path.to_path_buf(), written.len()));
        Ok(())
    }

    fn var(&self, name: &str) -> Option<String> {
        self.fake.var(name)
    }

    fn now(&self) -> Instant {
        self.fake.now()
    }
}

/// Runs `cargo xtask <line>` on `far`.
pub(crate) fn ran(line: &str, far: &Far) -> Run {
    let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = xtask::run(&args, far, &mut out, &mut err);
    let lines = |bytes: Vec<u8>| {
        String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::to_owned)
            .collect()
    };
    Run {
        exit,
        out: lines(out),
        err: lines(err),
    }
}

/// The notes of a run, without `note: ` before each.
pub(crate) fn notes(run: &Run) -> Vec<&str> {
    run.err
        .iter()
        .filter_map(|line| line.strip_prefix("note: "))
        .collect()
}
