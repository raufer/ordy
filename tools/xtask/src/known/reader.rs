// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the facts of a file as the base holds it and as the change holds
//! it, so that nothing a change puts in the tree makes the reader pass over
//! a test.
//!
//! The texts go to the tree's one reader of syntax ([`crate::syntax`]),
//! which reads a copy of each and owes an answer for each: the base's copies
//! under `base/` and the change's under `head/`, in this part's folder of
//! the target directory. A text with no answer is ast-grep's failure for
//! that file, never "no tests".
//!
//! What a skip and a `#[path]` say is read from the text as the tree spells
//! it, at the place where ast-grep found it in the copy.

use std::collections::BTreeMap;

use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::known::branch;
use crate::known::facts::{self, Facts};
use crate::syntax::scan::{self, Asked};
use crate::system::System;

/// The folder under the target directory that holds the copies and the
/// configuration.
pub const FOLDER: &str = "xtask/known";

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
///
/// A file that cannot be read on one side, or that ast-grep gives no answer
/// for, is a failure of its own, kept in `failures`: the file is left out of
/// what is read, and the others are read still, so that one such file does
/// not hide what the rest of the change does.
pub struct Reader<'a> {
    context: &'a Context,
    system: &'a dyn System,
    from: &'a str,
    /// The facts of every file read at the base so far, by its path.
    pub base: BTreeMap<String, Facts>,
    /// The failure of each file that could not be read.
    pub failures: Vec<ToolFailure>,
    /// The changed files that the base does not hold, which `added` reads.
    unheld: Vec<String>,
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
            failures: Vec::new(),
            unheld: Vec::new(),
        }
    }

    /// Reads each of `paths` that the base holds, at the base, and each of
    /// those that is not in `deleted`, as the change holds it. Returns the
    /// facts of the change's side, by path; the base's are in `self.base`. A
    /// file with a side that cannot be read is in neither.
    ///
    /// # Errors
    ///
    /// Returns the failure of git, of a copy that cannot be written, or of
    /// ast-grep.
    pub fn changed(
        &mut self,
        paths: &[&str],
        deleted: &[&str],
    ) -> Result<BTreeMap<String, Facts>, Outcome> {
        let at_base = self.texts_at_base(paths)?;
        let in_base = |path: &str| at_base.iter().any(|(held, _)| held == path);
        self.unheld = paths
            .iter()
            .filter(|path| !in_base(path) && !deleted.contains(path))
            .map(|path| (*path).to_owned())
            .collect();
        let kept: Vec<String> = at_base
            .iter()
            .filter(|(path, _)| !deleted.contains(&path.as_str()))
            .map(|(path, _)| path.clone())
            .collect();
        let mut texts = self.texts_of_change(&kept);
        let unread: Vec<&String> = kept
            .iter()
            .filter(|path| !texts.iter().any(|text| &text.path == *path))
            .collect();
        texts.extend(
            at_base
                .iter()
                .filter(|(path, _)| !unread.contains(&path))
                .map(|(path, text)| Text {
                    side: Side::Base,
                    path: path.clone(),
                    text: text.clone(),
                }),
        );
        let (mut base, mut head) = (BTreeMap::new(), BTreeMap::new());
        for (text, facts) in self.scan(&texts)? {
            match text.side {
                Side::Base => base.insert(text.path, facts),
                Side::Head => head.insert(text.path, facts),
            };
        }
        // A file is compared only when both of its sides were read.
        let whole = |path: &String| deleted.contains(&path.as_str()) || head.contains_key(path);
        base.retain(|path, _| whole(path));
        head.retain(|path, _| base.contains_key(path));
        self.base.extend(base);
        Ok(head)
    }

    /// Reads, as the change holds them, the changed files that the base does
    /// not hold, and returns their facts by path.
    ///
    /// # Errors
    ///
    /// Returns the failure of a copy that cannot be written, or of ast-grep.
    pub fn added(&mut self) -> Result<BTreeMap<String, Facts>, Outcome> {
        let unheld = std::mem::take(&mut self.unheld);
        let texts = self.texts_of_change(&unheld);
        Ok(self
            .scan(&texts)?
            .into_iter()
            .map(|(text, facts)| (text.path, facts))
            .collect())
    }

    /// Reads at the base each of `paths` that it holds and that is not read
    /// yet, and returns those of `paths` that were read there, in their order.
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

    /// Returns whether the change holds a file at `path`.
    #[must_use]
    pub fn exists(&self, path: &str) -> bool {
        let file = self.context.root.join(path);
        file.parent()
            .is_some_and(|folder| self.system.list(folder).contains(&file))
    }

    fn texts_at_base(&self, paths: &[&str]) -> Result<Vec<(String, String)>, Outcome> {
        branch::at_base(self.system, &self.context.root, self.from, paths).map_err(Outcome::failed)
    }

    /// The change's text of each of `paths`; one that cannot be read is a
    /// failure, and is left out.
    fn texts_of_change(&mut self, paths: &[String]) -> Vec<Text> {
        let mut texts = Vec::new();
        for path in paths {
            match self.system.read(&self.context.root.join(path)) {
                Ok(text) => texts.push(Text {
                    side: Side::Head,
                    path: path.clone(),
                    text,
                }),
                Err(why) => self.failures.push(ToolFailure::new(
                    "xtask",
                    &format!("The changed file `{path}` cannot be read: {why}"),
                    "Make the file readable as text, and run `cargo xtask verify` again.",
                )),
            }
        }
        texts
    }

    /// Hands each text to the reader of syntax and returns the facts of
    /// each that it answers for, in the order given. A text with no answer
    /// is a failure, and is left out.
    fn scan(&mut self, texts: &[Text]) -> Result<Vec<(Text, Facts)>, Outcome> {
        let rules = crate::syntax::set(&facts::RULES);
        let asked = Asked {
            folder: FOLDER,
            rules: &rules,
            wanted: "its tests",
        };
        let given: Vec<scan::Text> = texts
            .iter()
            .map(|text| scan::Text {
                copy: format!("{}/{}", text.side.folder(), text.path),
                shown: format!("`{}` as {} holds it", text.path, text.side.shown()),
                text: text.text.clone(),
            })
            .collect();
        let scanned = scan::scan(self.context, self.system, &asked, &given)?;
        self.failures.extend(scanned.failures);
        Ok(texts
            .iter()
            .zip(scanned.read)
            .filter_map(|(text, matches)| {
                let facts = facts::of_file(&matches?, &text.text);
                Some((text.clone(), facts))
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use crate::syntax::copy::defused;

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
