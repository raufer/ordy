// SPDX-License-Identifier: MIT OR Apache-2.0
//! The suite's own proof: a tree that lies in one way fails the check that
//! holds that way, and a tree that does not lie passes every check. The
//! tree that lies is the in-memory form behind one fault at a time.

use ports::{Changes, Entry, MemoryTree, Revision, Token, Tree, TreeError, TreePath};

use super::{Prepared, assert_follows_bytes, assert_holds, assert_refuses, assert_tells};

/// Names the one way in which a planted tree lies.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// It lists its entries last path first.
    Unordered,
    /// It gives every file the same token.
    OneToken,
    /// It gives a file's bytes with one byte more.
    OtherBytes,
    /// It reads through a link, and gives bytes for it.
    FollowsLinks,
    /// It says that nothing changed.
    NoChange,
    /// It gives a token of the tree's revision and the file's bytes, so
    /// that the same bytes carry another token in another tree.
    TokenOfTheRevision,
    /// It tells one change more than there is: `README.md`, changed.
    OneChangeMore,
    /// It tells a change since a tree of its own revision.
    ChangedSinceItself,
    /// It gives bytes, none, where nothing stands and for a folder.
    BytesForNothing,
    /// It gives a token where nothing stands and for a folder.
    TokenForNothing,
    /// It gives a token for a link.
    TokenForALink,
}

/// A tree in memory that lies in one way.
struct Planted {
    /// The honest tree.
    honest: MemoryTree,
    /// The way in which this one lies.
    fault: Fault,
}

impl Tree for Planted {
    fn revision(&self) -> Revision {
        self.honest.revision()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        let mut entries = self.honest.entries()?;
        if self.fault == Fault::Unordered {
            entries.reverse();
        }
        Ok(entries)
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        let tokens = match (self.fault, self.honest.tokens(paths)) {
            (Fault::TokenForNothing, Err(TreeError::NoSuchFile { .. }))
            | (Fault::TokenForALink, Err(TreeError::NotAFile { .. })) => {
                return Ok(paths.iter().map(|_| Token::new("made up")).collect());
            }
            (_, answer) => answer?,
        };
        Ok(match self.fault {
            Fault::OneToken => tokens.iter().map(|_| Token::new("one")).collect(),
            Fault::TokenOfTheRevision => tokens
                .iter()
                .map(|token| {
                    Token::new([self.revision().to_string().as_bytes(), token.as_bytes()].concat())
                })
                .collect(),
            Fault::Unordered
            | Fault::OtherBytes
            | Fault::FollowsLinks
            | Fault::NoChange
            | Fault::OneChangeMore
            | Fault::ChangedSinceItself
            | Fault::BytesForNothing
            | Fault::TokenForNothing
            | Fault::TokenForALink => tokens,
        })
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        match (self.fault, self.honest.bytes(path)) {
            (Fault::OtherBytes, Ok(mut bytes)) => {
                bytes.push(b'!');
                Ok(bytes)
            }
            (Fault::FollowsLinks, Err(TreeError::NotAFile { .. })) => Ok(b"from outside".to_vec()),
            (Fault::BytesForNothing, Err(TreeError::NoSuchFile { .. })) => Ok(Vec::new()),
            (_, answer) => answer,
        }
    }

    fn changed_since(&self, base: &Self) -> Result<Changes, TreeError> {
        let mut changes = Changes::between(base, self)?;
        let more = match self.fault {
            Fault::NoChange => return Ok(Changes::default()),
            Fault::OneChangeMore => true,
            Fault::ChangedSinceItself => base.revision() == self.revision(),
            Fault::Unordered
            | Fault::OneToken
            | Fault::OtherBytes
            | Fault::FollowsLinks
            | Fault::TokenOfTheRevision
            | Fault::BytesForNothing
            | Fault::TokenForNothing
            | Fault::TokenForALink => false,
        };
        if more {
            changes.changed.push(TreePath::new("README.md")?);
        }
        Ok(changes.sorted())
    }
}

/// Returns the suite's base with a link out of the tree, which is what the checks of what is not followed need.
fn prepared() -> Prepared {
    Prepared::base().link("escape", "../../outside.txt")
}

/// Returns `prepared` as a tree at the fixed revision `id` that lies as `fault` says.
fn planted(prepared: &Prepared, id: &str, fault: Fault) -> Planted {
    Planted {
        honest: prepared
            .in_memory(Revision::Fixed(id.to_owned()))
            .expect("a prepared tree stands in memory"),
        fault,
    }
}

/// A tree that lists its entries out of order fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree that lists its entries last path first, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that the entries stand in the order of their paths.
#[test]
#[should_panic(expected = "the entries stand in the order of their paths")]
fn a_tree_that_lists_its_entries_out_of_order_fails_the_check_of_what_it_holds() {
    let prepared = prepared();

    assert_holds(&planted(&prepared, "r1", Fault::Unordered), &prepared);
}

/// A tree that gives every file one token fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree whose every token is the same, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that two files' tokens are equal exactly where their bytes are.
#[test]
#[should_panic(expected = "are equal exactly where their bytes are")]
fn a_tree_that_gives_every_file_one_token_fails_the_check_of_what_it_holds() {
    let prepared = prepared();

    assert_holds(&planted(&prepared, "r1", Fault::OneToken), &prepared);
}

/// A tree that gives other bytes fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree that gives each file's bytes with one byte more, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics at the bytes of the first file, `README.md`.
#[test]
#[should_panic(expected = "the bytes of `README.md`")]
fn a_tree_that_gives_other_bytes_fails_the_check_of_what_it_holds() {
    let prepared = prepared();

    assert_holds(&planted(&prepared, "r1", Fault::OtherBytes), &prepared);
}

/// A tree that reads through a link fails the check of what it refuses.
///
/// Scenario: the suite's base with a link `escape` out of the tree, behind a tree that gives bytes for a link, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of `escape`.
#[test]
#[should_panic(expected = "the bytes of `escape`")]
fn a_tree_that_reads_through_a_link_fails_the_check_of_what_it_refuses() {
    let prepared = prepared();

    assert_refuses(&planted(&prepared, "r1", Fault::FollowsLinks), &prepared);
}

/// A tree that says that nothing changed fails the check of what it tells.
///
/// Scenario: the suite's base and head, each behind a tree that says that nothing changed, are held to the suite's plain answer.
///
/// Expected behavior:
/// - the check panics at what changed from the base to the head.
#[test]
#[should_panic(expected = "what changed from the base to the head")]
fn a_tree_that_says_that_nothing_changed_fails_the_check_of_what_it_tells() {
    let base = planted(&Prepared::base(), "r1", Fault::NoChange);
    let head = planted(&Prepared::head(), "r2", Fault::NoChange);
    let expected = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_tells(&base, &head, &expected);
}

/// A tree that gives bytes where nothing stands fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives no bytes, and no refusal, for a path that it does not hold and for a folder, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of `no/such/file.py`.
#[test]
#[should_panic(expected = "the bytes of `no/such/file.py`")]
fn a_tree_that_gives_bytes_where_nothing_stands_fails_the_check_of_what_it_refuses() {
    let prepared = prepared();

    assert_refuses(&planted(&prepared, "r1", Fault::BytesForNothing), &prepared);
}

/// A tree that gives a token where nothing stands fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives a token, and no refusal, for a path that it does not hold and for a folder, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the token of `no/such/file.py`.
#[test]
#[should_panic(expected = "the token of `no/such/file.py`")]
fn a_tree_that_gives_a_token_where_nothing_stands_fails_the_check_of_what_it_refuses() {
    let prepared = prepared();

    assert_refuses(&planted(&prepared, "r1", Fault::TokenForNothing), &prepared);
}

/// A tree that gives a token for a link fails the check of what it refuses.
///
/// Scenario: the suite's base with a link `escape` out of the tree, behind a tree that gives a token for a link, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the token of `escape`.
#[test]
#[should_panic(expected = "the token of `escape`")]
fn a_tree_that_gives_a_token_for_a_link_fails_the_check_of_what_it_refuses() {
    let prepared = prepared();

    assert_refuses(&planted(&prepared, "r1", Fault::TokenForALink), &prepared);
}

/// A tree that tells a change that the plain comparison does not find fails the check of what it tells.
///
/// Scenario: the suite's base and head, each behind a tree that tells `README.md` as changed beside the true changes, are held to an expected answer that holds the same untruth, so that only the plain comparison can find it.
///
/// Expected behavior:
/// - the check panics at what the plain comparison gives with no move.
#[test]
#[should_panic(expected = "with no move, what the plain comparison gives")]
fn a_tree_that_tells_a_change_that_the_plain_comparison_does_not_find_fails_the_check() {
    let base = planted(&Prepared::base(), "r1", Fault::OneChangeMore);
    let head = planted(&Prepared::head(), "r2", Fault::OneChangeMore);
    let mut expected = Prepared::plainly_changed().expect("the suite's paths are paths");
    expected
        .changed
        .push(TreePath::new("README.md").expect("the path is a path"));
    expected = expected.sorted();

    assert_tells(&base, &head, &expected);
}

/// A tree that changed since itself fails the check of what it tells.
///
/// Scenario: the suite's base and head, each behind a tree that tells a change only since a tree of its own revision, are held to the suite's plain answer.
///
/// Expected behavior:
/// - the check panics, saying that nothing changed from the head to itself.
#[test]
#[should_panic(expected = "nothing changed from the head to itself")]
fn a_tree_that_changed_since_itself_fails_the_check_of_what_it_tells() {
    let base = planted(&Prepared::base(), "r1", Fault::ChangedSinceItself);
    let head = planted(&Prepared::head(), "r2", Fault::ChangedSinceItself);
    let expected = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_tells(&base, &head, &expected);
}

/// Two trees that differ in no file fail the check that tokens follow bytes, since one of its two cases is not met.
///
/// Scenario: the suite's base, in memory with no fault, is held with itself to tokens that follow the bytes.
///
/// Expected behavior:
/// - the check panics, saying that 9 files kept their bytes and 0 did not.
#[test]
#[should_panic(expected = "9 files kept their bytes and 0 did not")]
fn two_trees_that_differ_in_no_file_fail_the_check_that_tokens_follow_bytes() {
    let base = Prepared::base()
        .in_memory(Revision::Fixed("r1".to_owned()))
        .expect("a prepared tree stands in memory");

    assert_follows_bytes(&base, &base);
}

/// A tree whose tokens differ from one revision to the next for the same bytes fails the check that tokens follow bytes.
///
/// Scenario: the suite's base and head, each behind a tree whose tokens hold its own revision's id, are held to tokens that follow the bytes.
///
/// Expected behavior:
/// - the check panics at the first file that kept its bytes, `README.md`.
#[test]
#[should_panic(expected = "the tokens of `README.md` are equal exactly where its bytes are")]
fn a_tree_whose_tokens_differ_for_the_same_bytes_fails_the_check_that_tokens_follow_bytes() {
    let base = planted(&Prepared::base(), "r1", Fault::TokenOfTheRevision);
    let head = planted(&Prepared::head(), "r2", Fault::TokenOfTheRevision);

    assert_follows_bytes(&base, &head);
}

/// A tree that does not lie passes every check, and the suite's two answers differ by the one guess.
///
/// Scenario: the suite's base, with a link out of the tree, and its head stand in memory with no fault, and are held to every check; the suite's plain answer and its answer by likeness are compared with no move.
///
/// Expected behavior:
/// - the entries stand in the order of their paths, each path once, and are the prepared ones, with the prepared bytes and tokens that are equal exactly where bytes are;
/// - what is no file of the tree is refused: `no/such/file.py`, each folder, and the link;
/// - what changed is the suite's plain answer, which with no move is the plain comparison's, and nothing changed from the head to itself;
/// - of the paths that both trees hold as files, some kept their bytes and some did not, and each carries the same token in both exactly where it kept its bytes;
/// - the suite's answer by likeness, with no move, is its plain answer with no move.
#[test]
fn a_tree_that_does_not_lie_passes_every_check() {
    let with_link = prepared();
    let base = with_link
        .in_memory(Revision::Fixed("r1".to_owned()))
        .expect("a prepared tree stands in memory");
    let head = Prepared::head()
        .in_memory(Revision::Fixed("r2".to_owned()))
        .expect("a prepared tree stands in memory");
    let plain = Prepared::plainly_changed().expect("the suite's paths are paths");
    let by_likeness = Prepared::changed_by_likeness().expect("the suite's paths are paths");

    assert_holds(&base, &with_link);
    assert_refuses(&base, &with_link);
    let without_link = Prepared::base()
        .in_memory(Revision::Fixed("r1".to_owned()))
        .expect("a prepared tree stands in memory");
    assert_tells(&without_link, &head, &plain);
    assert_follows_bytes(&without_link, &head);
    assert_eq!(by_likeness.with_no_move(), plain.with_no_move());
}
