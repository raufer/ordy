// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree that lies: the in-memory form behind one lie at a time.

use ports::{
    Carried, Changes, Entry, MemoryTree, Moved, Revision, Stands, Token, Tree, TreeError, TreePath,
};

use crate::tree::prepared::{Prepared, reached};

/// Names the one way in which a planted tree lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lie {
    /// It lists its entries last path first.
    Unordered,
    /// It lists its entries folder by folder, each folder's names in
    /// order, as a walk of a disk that sorts within each folder does.
    FolderByFolder,
    /// It lists its entries in the order of their bytes read as signed.
    SortsBySignedBytes,
    /// It lists its entries in the order of their paths with each letter
    /// decomposed.
    SortsByTheDecomposedSpelling,
    /// It lists every entry but its last.
    DropsAnEntry,
    /// It lists each link as a file.
    LinkAsAFile,
    /// It lists each link with one byte more in its target.
    LinkToAnotherTarget,
    /// It gives a file's bytes with one byte more.
    OtherBytes,
    /// It gives one token fewer than the paths asked.
    OneTokenFewer,
    /// It gives every file the same token.
    OneToken,
    /// It gives a token of the file's path and its bytes, so that two
    /// files of the same bytes carry two tokens.
    TokenOfThePath,
    /// It gives a token of the tree's revision and the file's bytes, so
    /// that the same bytes carry another token in another tree.
    TokenOfTheRevision,
    /// It gives its tokens in the order of the paths, whatever order was
    /// asked.
    TokensInPathOrder,
    /// It gives one token for a path, however often the path was asked.
    TokensOncePerPath,
    /// It refuses for the last path asked that is no file, not the first.
    RefusesTheLastPath,
    /// Asked for several paths, it looks first for one that is not there,
    /// and refuses that one, though a link was asked before it.
    PresenceBeforeKind,
    /// Asked for several paths at once, it gives a token for a path
    /// beneath a nested tree.
    TokenBeneathANestedTreeAskedWithOthers,
    /// Asked for several paths at once, it gives a token for a path
    /// beneath a link.
    TokenBeneathALinkAskedWithOthers,
    /// It gives bytes, none, for `no/such/file.py`.
    BytesWhereNothingStands,
    /// It gives a token for `no/such/file.py`, where that path is asked
    /// alone.
    TokenWhereNothingStands,
    /// It gives bytes, none, for a folder.
    BytesForAFolder,
    /// It reads through a link to a folder, as a disk does, and gives the
    /// bytes of the file that stands there.
    ReadsThroughALink,
    /// It gives bytes for a path beneath a nested tree.
    ReadsBeneathANestedTree,
    /// It gives a file's bytes for any path beneath the file.
    ReadsBeneathAFile,
    /// It answers a path spelled in another case, as a disk that folds
    /// case does.
    FoldsCase,
    /// It answers a path spelled with a decomposed letter, as a disk that
    /// folds Unicode's two spellings does.
    FoldsMarks,
    /// It reads a name as a system does that takes `\` for a separator,
    /// follows a `..`, drops a `.` or a space at a name's end, and takes
    /// `::$DATA` for the file's own stream.
    ReadsNamesAsAnotherSystem,
    /// It reads through a link, and gives bytes for it.
    FollowsLinks,
    /// It gives a token for a link.
    TokenForALink,
    /// It gives bytes for a nested tree.
    BytesForANestedTree,
    /// It says that nothing changed.
    NoChange,
    /// It tells one change more than there is: `README.md`, changed.
    OneChangeMore,
    /// It tells a change since a tree of its own revision.
    ChangedSinceItself,
    /// It tells a file added with the bytes of one that stays as that
    /// file moved.
    CopyAsAMove,
}

/// A tree in memory that lies in one way.
pub(super) struct Planted {
    /// The honest tree.
    honest: MemoryTree,
    /// The way in which this one lies.
    lie: Lie,
}

/// Returns `prepared` as a tree at the fixed revision `id` that lies as
/// `lie` says.
pub(super) fn planted(prepared: &Prepared, id: &str, lie: Lie) -> Planted {
    Planted {
        honest: prepared
            .in_memory(Revision::Fixed(id.to_owned()))
            .expect("a prepared tree stands in memory"),
        lie,
    }
}

impl Planted {
    /// Returns what stands at the bytes `at` of the honest tree.
    fn stands(&self, at: &[u8]) -> Option<Stands> {
        let entries = self.honest.entries().ok()?;
        entries
            .into_iter()
            .find(|entry| entry.path.as_bytes() == at)
            .map(|entry| entry.stands)
    }

    /// Returns the bytes of the file at the bytes `at` of the honest tree.
    fn honest_bytes(&self, at: &[u8]) -> Option<Vec<u8>> {
        self.honest.bytes(&TreePath::new(at).ok()?).ok()
    }

    /// Returns what stands above `path`, at the first of its folders that
    /// holds something: the bytes of that place, what stands there, and
    /// the rest of the path beneath it.
    fn above(&self, path: &TreePath) -> Option<(Vec<u8>, Stands, Vec<u8>)> {
        let bytes = path.as_bytes();
        bytes
            .iter()
            .enumerate()
            .filter(|(_, byte)| **byte == b'/')
            .find_map(|(at, _)| {
                let (folder, rest) = (bytes.get(..at)?, bytes.get(at + 1..)?);
                Some((folder.to_vec(), self.stands(folder)?, rest.to_vec()))
            })
    }

    /// Returns the bytes that this tree's lie gives for `path`, which the
    /// honest tree refuses; nothing where its lie does not reach.
    fn lied(&self, path: &TreePath) -> Option<Vec<u8>> {
        let asked = path.as_bytes();
        let entries = self.honest.entries().ok()?;
        match (self.lie, self.stands(asked), self.above(path)) {
            (Lie::BytesWhereNothingStands, None, None) if asked == b"no/such/file.py" => {
                Some(Vec::new())
            }
            (Lie::BytesForAFolder, None, None) => entries
                .iter()
                .any(|entry| {
                    entry
                        .path
                        .as_bytes()
                        .strip_prefix(asked)
                        .is_some_and(|rest| rest.starts_with(b"/"))
                })
                .then(Vec::new),
            (Lie::FollowsLinks, Some(Stands::Link(_)), _) => Some(b"from outside".to_vec()),
            (Lie::BytesForANestedTree, Some(Stands::Nested), _) => Some(b"of a folder".to_vec()),
            (Lie::ReadsThroughALink, None, Some((link, Stands::Link(target), rest))) => {
                let folder = reached(&link, &target)?;
                self.honest_bytes(&[folder.as_slice(), b"/", rest.as_slice()].concat())
            }
            (Lie::ReadsBeneathANestedTree, None, Some((_, Stands::Nested, _))) => {
                Some(b"of the nested tree".to_vec())
            }
            (Lie::ReadsBeneathAFile, None, Some((file, Stands::File, _))) => {
                self.honest_bytes(&file)
            }
            (Lie::FoldsCase, None, _) => entries
                .iter()
                .find(|entry| entry.path.as_bytes().eq_ignore_ascii_case(asked))
                .and_then(|entry| self.honest.bytes(&entry.path).ok()),
            (Lie::FoldsMarks, None, _) => {
                let text = path.text()?.replace("e\u{301}", "\u{e9}");
                self.honest_bytes(text.as_bytes())
            }
            (Lie::ReadsNamesAsAnotherSystem, None, _) => {
                let text = path.text()?;
                let text = text.strip_suffix("::$DATA").unwrap_or(text);
                let mut parts: Vec<&str> = Vec::new();
                for part in text.trim_end_matches(['.', ' ']).split(['/', '\\']) {
                    if part == ".." {
                        parts.pop()?;
                    } else {
                        parts.push(part);
                    }
                }
                self.honest_bytes(parts.join("/").as_bytes())
            }
            (_, _, _) => None,
        }
    }

    /// Returns whether this tree's lie gives a token for `path` where it is
    /// asked with other paths: a path beneath a nested tree, or beneath a
    /// link, as the lie says.
    fn gives_beneath(&self, path: &TreePath) -> bool {
        matches!(
            (self.lie, self.above(path)),
            (
                Lie::TokenBeneathANestedTreeAskedWithOthers,
                Some((_, Stands::Nested, _))
            ) | (
                Lie::TokenBeneathALinkAskedWithOthers,
                Some((_, Stands::Link(_), _))
            )
        )
    }

    /// Returns the token that this tree gives for the one path `path`.
    fn token(&self, path: &TreePath) -> Result<Token, TreeError> {
        let honest = self
            .honest
            .tokens(std::slice::from_ref(path))
            .map(|tokens| -> Vec<u8> {
                tokens.iter().flat_map(Token::as_bytes).copied().collect()
            });
        let stands = self.stands(path.as_bytes());
        match (honest, self.lie) {
            (Ok(_), Lie::OneToken) => Ok(Token::new("one")),
            (Ok(bytes), Lie::TokenOfThePath) => {
                Ok(Token::new([path.as_bytes(), bytes.as_slice()].concat()))
            }
            (Ok(bytes), Lie::TokenOfTheRevision) => Ok(Token::new(
                [self.revision().to_string().as_bytes(), bytes.as_slice()].concat(),
            )),
            (Ok(bytes), _) => Ok(Token::new(bytes)),
            (Err(_), Lie::TokenWhereNothingStands) if path.as_bytes() == b"no/such/file.py" => {
                Ok(Token::new("made up"))
            }
            (Err(_), Lie::TokenForALink) if matches!(stands, Some(Stands::Link(_))) => {
                Ok(Token::new("made up"))
            }
            (Err(refusal), _) => Err(refusal),
        }
    }
}

impl Tree for Planted {
    fn revision(&self) -> Revision {
        self.honest.revision()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        let mut entries = self.honest.entries()?;
        if self.lie == Lie::Unordered {
            entries.reverse();
        }
        if self.lie == Lie::FolderByFolder {
            let parts = |entry: &Entry| -> Vec<Vec<u8>> {
                let parts = entry.path.as_bytes().split(|byte| *byte == b'/');
                parts.map(<[u8]>::to_vec).collect()
            };
            entries.sort_by_key(parts);
        }
        if self.lie == Lie::SortsBySignedBytes {
            let signed = |entry: &Entry| -> Vec<i8> {
                let bytes = entry.path.as_bytes().iter();
                bytes.map(|byte| byte.cast_signed()).collect()
            };
            entries.sort_by_key(signed);
        }
        if self.lie == Lie::SortsByTheDecomposedSpelling {
            let decomposed = |entry: &Entry| {
                String::from_utf8_lossy(entry.path.as_bytes()).replace('\u{e9}', "e\u{301}")
            };
            entries.sort_by_key(decomposed);
        }
        if self.lie == Lie::DropsAnEntry {
            entries.pop();
        }
        for entry in &mut entries {
            match (&mut entry.stands, self.lie) {
                (Stands::Link(_), Lie::LinkAsAFile) => entry.stands = Stands::File,
                (Stands::Link(target), Lie::LinkToAnotherTarget) => target.push(b'!'),
                (_, _) => {}
            }
        }
        Ok(entries)
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        let mut asked = paths.to_vec();
        if self.lie == Lie::TokensInPathOrder || self.lie == Lie::TokensOncePerPath {
            asked.sort();
        }
        if self.lie == Lie::TokensOncePerPath {
            asked.dedup();
        }
        if self.lie == Lie::RefusesTheLastPath {
            let last = paths.iter().rev().find_map(|path| self.token(path).err());
            if let Some(refusal) = last {
                return Err(refusal);
            }
        }
        if self.lie == Lie::TokenWhereNothingStands && paths.len() > 1 {
            return self.honest.tokens(paths);
        }
        if self.lie == Lie::PresenceBeforeKind {
            let absent = |path: &TreePath| {
                let refusal = self.token(path).err()?;
                matches!(refusal, TreeError::NoSuchFile { .. }).then_some(refusal)
            };
            if let Some(refusal) = paths.iter().find_map(absent) {
                return Err(refusal);
            }
        }
        let together = paths.len() > 1;
        let mut tokens = asked
            .iter()
            .map(|path| match self.token(path) {
                Err(_) if together && self.gives_beneath(path) => Ok(Token::new("made up")),
                answer => answer,
            })
            .collect::<Result<Vec<Token>, TreeError>>()?;
        if self.lie == Lie::OneTokenFewer {
            tokens.pop();
        }
        Ok(tokens)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        match self.honest.bytes(path) {
            Ok(mut bytes) => {
                if self.lie == Lie::OtherBytes {
                    bytes.push(b'!');
                }
                Ok(bytes)
            }
            Err(refusal) => self.lied(path).ok_or(refusal),
        }
    }

    fn changed_since(&self, base: &Self) -> Result<Changes, TreeError> {
        let mut changes = Changes::between(base, self)?;
        if self.lie == Lie::NoChange {
            return Ok(Changes::default());
        }
        let itself = self.lie == Lie::ChangedSinceItself && base.revision() == self.revision();
        if self.lie == Lie::OneChangeMore || itself {
            changes.changed.push(TreePath::new("README.md")?);
        }
        if self.lie == Lie::CopyAsAMove {
            let stays: Vec<(TreePath, Vec<u8>)> = self
                .honest
                .entries()?
                .into_iter()
                .filter(|entry| base.honest.bytes(&entry.path).is_ok())
                .filter_map(|entry| {
                    Some((entry.path.clone(), self.honest.bytes(&entry.path).ok()?))
                })
                .collect();
            let source = |added: &TreePath| {
                let bytes = self.honest.bytes(added).ok()?;
                let (from, _) = stays.iter().find(|(_, other)| *other == bytes)?;
                Some(from.clone())
            };
            let copies: Vec<Moved> = changes
                .added
                .iter()
                .filter_map(|added| {
                    Some(Moved {
                        from: source(added)?,
                        to: added.clone(),
                        carried: Carried::Whole,
                    })
                })
                .collect();
            changes
                .added
                .retain(|added| copies.iter().all(|copy| copy.to != *added));
            changes.moved.extend(copies);
        }
        Ok(changes.sorted())
    }
}
