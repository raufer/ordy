// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the facts of a file as the base holds it and as the change holds
//! it, so that nothing a change puts in the tree makes the reader pass over
//! a test.
//!
//! ast-grep never reads a file of the tree. It reads a copy of each text,
//! kept under cargo's target directory, in which the words that tell
//! ast-grep to disregard its matches are spelt otherwise, at the same length:
//! no comment of a file hides a test, and every line and byte stays where it
//! was. It is given a configuration of the tool's own, so it reads none of
//! the project's; the copies follow `--`, so no name reads as an option; and
//! they go in batches, so a change of any size fits a command line.
//!
//! Every copy given must be answered: `rust-file` matches once in a file
//! with text. A copy with no answer was passed over, as one too large for
//! ast-grep is, and that is ast-grep's failure, never "no tests".

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::known::branch::{self, LINE};
use crate::known::facts::{self, Facts};
use crate::stages::Tool;
use crate::system::{Invocation, System};

/// The folder under the target directory that holds the copies and the
/// configuration.
pub const FOLDER: &str = "xtask/known";

/// The words in a comment that tell ast-grep to disregard its matches.
const DISREGARD: &str = "ast-grep-ignore";

/// The same words, spelt so that ast-grep does not know them.
const DEFUSED: &str = "ast-grep-ign0re";

/// Returns `text` as ast-grep is given it: the words that tell it to
/// disregard its matches spelt otherwise, at the same length.
#[must_use]
pub fn defused(text: &str) -> String {
    text.replace(DISREGARD, DEFUSED)
}

/// Names which text of a file a copy holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// The text at the base.
    Base,
    /// The text of the change.
    Head,
}

impl Side {
    const fn folder(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Head => "head",
        }
    }

    const fn shown(self) -> &'static str {
        match self {
            Self::Base => "the base",
            Self::Head => "the change",
        }
    }
}

/// Holds one text to read: which side it is, its path from the root, and
/// the text itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    /// Which text of the file it is.
    pub side: Side,
    /// The file's path, from the repository's root.
    pub path: String,
    /// The text.
    pub text: String,
}

/// Reads files at the base of a change, and as the change holds them.
pub struct Reader<'a> {
    context: &'a Context,
    system: &'a dyn System,
    from: &'a str,
    /// The facts of every file read at the base so far, by its path.
    pub base: BTreeMap<String, Facts>,
}

impl<'a> Reader<'a> {
    /// Returns a reader of the change measured from `from`.
    #[must_use]
    pub fn new(context: &'a Context, system: &'a dyn System, from: &'a str) -> Self {
        Self {
            context,
            system,
            from,
            base: BTreeMap::new(),
        }
    }

    /// Reads each of `paths` that the base holds, at the base, and each of
    /// those that is not in `deleted`, as the change holds it. Returns the
    /// facts of the change's side, by path; the base's are in `self.base`.
    ///
    /// # Errors
    ///
    /// Returns the failure of git, of a file that cannot be read or written,
    /// or of ast-grep.
    pub fn changed(
        &mut self,
        paths: &[&str],
        deleted: &[&str],
    ) -> Result<BTreeMap<String, Facts>, Outcome> {
        let at_base = self.texts_at_base(paths)?;
        let mut texts = Vec::new();
        for (path, _) in at_base
            .iter()
            .filter(|(path, _)| !deleted.contains(&path.as_str()))
        {
            let text = self
                .system
                .read(&self.context.root.join(path))
                .map_err(|why| {
                    Outcome::failed(ToolFailure::new(
                        "xtask",
                        &format!("The changed file `{path}` cannot be read: {why}"),
                        "Make the file readable as text, and run `cargo xtask verify` again.",
                    ))
                })?;
            texts.push(Text {
                side: Side::Head,
                path: path.clone(),
                text,
            });
        }
        texts.extend(at_base.into_iter().map(|(path, text)| Text {
            side: Side::Base,
            path,
            text,
        }));
        let mut head = BTreeMap::new();
        for (text, facts) in self.scan(&texts)? {
            match text.side {
                Side::Base => self.base.insert(text.path, facts),
                Side::Head => head.insert(text.path, facts),
            };
        }
        Ok(head)
    }

    /// Reads at the base each of `paths` that it holds and that is not read
    /// yet, and returns those of `paths` that the base holds, in their order.
    ///
    /// # Errors
    ///
    /// Returns the failure of git, of a copy that cannot be written, or of
    /// ast-grep.
    pub fn at_base(&mut self, paths: &[String]) -> Result<Vec<String>, Outcome> {
        let unread: Vec<&str> = paths
            .iter()
            .filter(|path| !self.base.contains_key(*path))
            .map(String::as_str)
            .collect();
        let texts: Vec<Text> = self
            .texts_at_base(&unread)?
            .into_iter()
            .map(|(path, text)| Text {
                side: Side::Base,
                path,
                text,
            })
            .collect();
        for (text, facts) in self.scan(&texts)? {
            self.base.insert(text.path, facts);
        }
        Ok(paths
            .iter()
            .filter(|path| self.base.contains_key(*path))
            .cloned()
            .collect())
    }

    fn texts_at_base(&self, paths: &[&str]) -> Result<Vec<(String, String)>, Outcome> {
        branch::at_base(self.system, &self.context.root, self.from, paths).map_err(Outcome::failed)
    }

    /// Where the copy of a text is kept.
    fn copy(&self, text: &Text) -> PathBuf {
        self.context
            .target
            .join(FOLDER)
            .join(text.side.folder())
            .join(&text.path)
    }

    /// Writes a copy of each text and returns the facts that ast-grep gives
    /// of each, in the order given.
    fn scan(&self, texts: &[Text]) -> Result<Vec<(Text, Facts)>, Outcome> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let folder = self.context.target.join(FOLDER);
        let written = |path: &PathBuf, text: &str| {
            self.system.write(path, text).map_err(|why| {
                Outcome::failed(ToolFailure::new(
                    "xtask",
                    &format!("`{}` cannot be written: {why}", path.display()),
                    &format!(
                        "Make `{}` writable, and run `cargo xtask verify` again.",
                        folder.display()
                    ),
                ))
            })
        };
        let config = folder.join("sgconfig.yml");
        written(&config, "ruleDirs: []\n")?;
        let mut copies = Vec::new();
        for text in texts {
            let copy = self.copy(text);
            written(&copy, &defused(&text.text))?;
            copies.push(copy.to_string_lossy().into_owned());
        }
        let mut answered = BTreeMap::new();
        let given: Vec<&str> = copies.iter().map(String::as_str).collect();
        for batch in branch::batches(&given, LINE) {
            answered.extend(self.ask(&config.to_string_lossy(), batch)?);
        }
        texts
            .iter()
            .zip(&copies)
            .map(|(text, copy)| match answered.remove(copy) {
                Some(facts) => Ok((text.clone(), facts)),
                None if text.text.trim().is_empty() => Ok((text.clone(), Facts::default())),
                None => Err(Outcome::failed(passed_over(text))),
            })
            .collect()
    }

    /// Runs ast-grep with the rules of the facts over one batch of copies.
    fn ask(&self, config: &str, copies: &[&str]) -> Result<BTreeMap<String, Facts>, Outcome> {
        let version = self.context.pin("ast-grep").unwrap_or("its pinned version");
        let tool = Tool::new(
            "ast-grep",
            &format!("Install it with `cargo install --locked ast-grep --version {version}`."),
        );
        let mut args = vec![
            "scan",
            "--config",
            config,
            "--inline-rules",
            facts::RULES,
            "--json=stream",
            "--",
        ];
        args.extend_from_slice(copies);
        let invocation = Invocation::new("ast-grep", &args, &self.context.root);
        let output = tool.launch(self.system, &invocation)?;
        let judged = tool.judge(&invocation, &output, Vec::new());
        if !judged.failures.is_empty() {
            return Err(judged);
        }
        Ok(facts::read(&output.stdout))
    }
}

/// The failure of ast-grep for a text that it gave no answer for.
fn passed_over(text: &Text) -> ToolFailure {
    ToolFailure::new(
        "ast-grep",
        &format!(
            "`ast-grep scan` gave no answer for `{}` as {} holds it, a file of {} bytes, so its tests cannot be read.",
            text.path,
            text.side.shown(),
            text.text.len()
        ),
        "Split the file if it is too large for ast-grep, which passes over one of more than some 200,000 lines; else run `ast-grep scan` over it alone to read what stops it.",
    )
}

#[cfg(test)]
mod tests {
    use super::defused;

    /// The words that tell ast-grep to disregard its matches are spelt
    /// otherwise in a copy, and nothing moves.
    ///
    /// Scenario: a text with the words in a line comment above a test, in a
    /// block comment after code, and in a string.
    ///
    /// Expected behavior:
    /// - the copy holds the words nowhere;
    /// - it holds as many bytes and as many lines, and every other byte is
    ///   as it was.
    #[test]
    fn the_words_that_make_ast_grep_disregard_are_spelt_otherwise_and_nothing_moves() {
        let marker = ["ast-grep", "ignore"].join("-");
        let text = format!(
            "// {marker}: rust-skip\n#[test]\nfn t() {{}} /* {marker} */\nconst S: &str = \"{marker}\";\n"
        );

        let copy = defused(&text);

        assert!(!copy.contains(&marker));
        assert_eq!(
            (copy.len(), copy.lines().count()),
            (text.len(), text.lines().count())
        );
        assert_eq!(copy.replace("ign0re", "ignore"), text);
    }
}
