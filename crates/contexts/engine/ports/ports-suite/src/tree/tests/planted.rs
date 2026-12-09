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
    /// It gives its files' bytes on the thread that made it alone, and
    /// refuses them on any other, as a tree that keeps its memory for one
    /// thread would.
    BytesOnItsOwnThread,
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
    /// It gives a token for a path beneath a link where that path is the
    /// first of several asked.
    TokenBeneathALinkAskedFirst,
    /// It gives a token for a path beneath a link where that path is
    /// neither the first nor the last of those asked.
    TokenBeneathALinkAskedInTheMiddle,
    /// It gives a token for a path beneath a link where that path is the
    /// last of three or more asked.
    TokenBeneathALinkAskedLast,
    /// Asked for a link or a nested tree and then for a file, it refuses
    /// the file as no such file.
    LinkThenAFileRefusesTheFile,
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
    /// It drops a `.` at a name's end.
    DropsADotAtTheEnd,
    /// It drops a space at a name's end.
    DropsASpaceAtTheEnd,
    /// It takes `::$DATA` after a name for the file's own stream.
    ReadsAStreamAsItsFile,
    /// It takes `\` for a separator after `x\..`, and follows the climb.
    FollowsABackslashClimb,
    /// It takes `\` for a separator.
    ReadsABackslashAsASeparator,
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
    /// It tells an empty file removed and an empty file added as a move.
    MovesAnEmptyFile,
}

/// Returns `spelled` with each `\` as a `/`.
fn slashed(spelled: &[u8]) -> Vec<u8> {
    let slash = |byte: &u8| if *byte == b'\\' { b'/' } else { *byte };
    spelled.iter().map(slash).collect()
}

/// A tree in memory that lies in one way.
pub(super) struct Planted {
    /// The honest tree.
    honest: MemoryTree,
    /// The way in which this one lies.
    lie: Lie,
    /// The thread that made it.
    made_on: std::thread::ThreadId,
}

/// Returns `prepared` as a tree at the fixed revision `id` that lies as
/// `lie` says.
pub(super) fn planted(prepared: &Prepared, id: &str, lie: Lie) -> Planted {
    Planted {
        honest: prepared
            .in_memory(Revision::Fixed(id.to_owned()))
            .expect("a prepared tree stands in memory"),
        lie,
        made_on: std::thread::current().id(),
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
            (Lie::DropsADotAtTheEnd, None, _) => self.honest_bytes(asked.strip_suffix(b".")?),
            (Lie::DropsASpaceAtTheEnd, None, _) => self.honest_bytes(asked.strip_suffix(b" ")?),
            (Lie::ReadsAStreamAsItsFile, None, _) => {
                self.honest_bytes(asked.strip_suffix(b"::$DATA")?)
            }
            (Lie::FollowsABackslashClimb, None, _) => {
                self.honest_bytes(&slashed(asked.strip_prefix(b"x\\..\\")?))
            }
            (Lie::ReadsABackslashAsASeparator, None, _) => self.honest_bytes(&slashed(asked)),
            (_, _, _) => None,
        }
    }

    /// Returns whether this tree's lie gives a token for `path`, the path
    /// at the place `at` among the `of` paths of one request: a path
    /// beneath a nested tree, or beneath a link, where the lie says.
    fn gives_beneath(&self, path: &TreePath, at: usize, of: usize) -> bool {
        let above = self.above(path).map(|(_, stands, _)| stands);
        let link = matches!(above, Some(Stands::Link(_)));
        let nested = matches!(above, Some(Stands::Nested));
        let (first, last) = (at == 0, at + 1 == of);
        let lie = self.lie;
        (lie == Lie::TokenBeneathANestedTreeAskedWithOthers && nested && of > 1)
            || (lie == Lie::TokenBeneathALinkAskedWithOthers && link && of > 1)
            || (lie == Lie::TokenBeneathALinkAskedFirst && link && of > 1 && first)
            || (lie == Lie::TokenBeneathALinkAskedInTheMiddle && link && !first && !last)
            || (lie == Lie::TokenBeneathALinkAskedLast && link && of > 2 && last)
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
        if let (Lie::LinkThenAFileRefusesTheFile, [first, second, ..]) = (self.lie, paths) {
            let unfollowed = matches!(self.token(first), Err(TreeError::NotAFile { .. }));
            if unfollowed && self.token(second).is_ok() {
                return Err(TreeError::NoSuchFile {
                    path: second.clone(),
                });
            }
        }
        let of = asked.len();
        let mut tokens = asked
            .iter()
            .enumerate()
            .map(|(at, path)| match self.token(path) {
                Err(_) if self.gives_beneath(path, at, of) => Ok(Token::new("made up")),
                answer => answer,
            })
            .collect::<Result<Vec<Token>, TreeError>>()?;
        if self.lie == Lie::OneTokenFewer {
            tokens.pop();
        }
        Ok(tokens)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        if self.lie == Lie::BytesOnItsOwnThread && std::thread::current().id() != self.made_on {
            return Err(TreeError::Unreadable {
                what: "The tree".to_owned(),
                why: "it answers the thread that made it alone".to_owned(),
            });
        }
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

    fn changed_since<B: Tree>(&self, base: &B) -> Result<Changes, TreeError> {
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
                .filter(|entry| base.bytes(&entry.path).is_ok())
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
        if self.lie == Lie::MovesAnEmptyFile {
            let empty =
                |bytes: Result<Vec<u8>, TreeError>| bytes.is_ok_and(|bytes| bytes.is_empty());
            let from = changes
                .removed
                .iter()
                .position(|path| empty(base.bytes(path)));
            let to = changes
                .added
                .iter()
                .position(|path| empty(self.honest.bytes(path)));
            if let (Some(from), Some(to)) = (from, to) {
                changes.moved.push(Moved {
                    from: changes.removed.remove(from),
                    to: changes.added.remove(to),
                    carried: Carried::Whole,
                });
            }
        }
        Ok(changes.sorted())
    }
}
