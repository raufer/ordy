// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine that builds the graph asked: from the working tree at a folder, read by a parser, to the profile of its graph and the answers of the questions.

use std::path::Path;

use compat::{FILES, Given, Options};
use graph::{BuildError, Builder, Direction, Graph, Head, Snapshot};
use ports::{
    Cache, Caches, NotATree, Parser, Projects, Revisions, Tree, TreeError, TreePath, WorkingTrees,
    read_through,
};

use super::asked::Asked;
use super::port::Engine;
use crate::build::{self, AsRead, Here, Linked, NotRead, Said, Threads};
use crate::compatible::{Checked, Unchecked};
use crate::profile::Profile;
use crate::question::{self as questions, Chain, Members, Question, Read, Unanswered, Unasked};

/// Holds what the engine reads the outside through: `trees`, which give the working tree at a folder, `parser`, which reads a file's bytes into its facts, `projects`, which reads a project's file into what it states of its roots, and `caches`, which give what an earlier run kept of a tree; and on how many `threads` a codebase's files are read, which the host gives, one where none is given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outside<W, P, J, C> {
    /// What gives the working tree at a folder.
    pub trees: W,
    /// What reads a file's bytes into its facts.
    pub parser: P,
    /// What reads a project's file into what it states of its roots.
    pub projects: J,
    /// What gives the cache of a tree's place.
    pub caches: C,
    /// How many threads read a codebase's files at once.
    pub threads: Threads,
}

/// Answers each question by building the graph asked from the outside: the working tree at the folder asked of, read through its links, each file read by the parser or taken from what an earlier run of the tree's place kept, which this run keeps in its turn, each project's file read for what it states of its roots, the codebase linked under the roots given, or under those that its projects state or that are inferred from them where none is given, and the frozen graph's profile; or the graph that the last run of the tree's place kept, where the key of what linking reads is the one that it was kept under.
///
/// The host composes it from the adapters it chooses; a face holds it as
/// an [`Engine`] and never names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Building<W, P, J, C> {
    outside: Outside<W, P, J, C>,
}

impl<W, P, J, C> Building<W, P, J, C> {
    /// Returns the engine that reads the outside through `outside`.
    #[must_use]
    pub const fn new(outside: Outside<W, P, J, C>) -> Self {
        Self { outside }
    }
}

/// Returns why the question of the graph under `folder` has no answer, when its tree refused as `refused` says.
fn unanswered(folder: &str, refused: TreeError) -> Unanswered {
    let folder = folder.to_owned();
    match refused {
        TreeError::NoSuchFolder { .. } | TreeError::NotAFolder { .. } => {
            Unanswered::NoSuchFolder { folder }
        }
        TreeError::NoRepository { .. } => Unanswered::NoRepository { folder },
        TreeError::InsideRepository { top, resolved, .. } => Unanswered::InsideRepository {
            folder,
            top,
            resolved,
        },
        TreeError::NoWorkingTree { .. } => Unanswered::BareRepository { folder },
        TreeError::Unreadable { what, why } => Unanswered::Unreadable {
            folder,
            why: format!("{what}: {why}"),
        },
        TreeError::NoSuchRevision { revision } => Unanswered::NoSuchRevision { folder, revision },
        TreeError::Shallow { revision } => Unanswered::ShallowHistory { folder, revision },
        TreeError::MissingObjects { revision, path } => Unanswered::MissingObjects {
            folder,
            revision,
            path: path.map(|path| path.to_string()),
        },
        TreeError::InvalidPath {
            revision,
            path,
            why,
        } => Unanswered::InvalidPath {
            folder,
            revision,
            path,
            why,
        },
        refused @ (TreeError::Outside { .. }
        | TreeError::NoSuchFile { .. }
        | TreeError::NotAFile { .. }
        | TreeError::Beneath { .. }) => Unanswered::Unreadable {
            folder,
            why: refused.to_string(),
        },
    }
}

/// Returns why the question of the graph under `folder` has no answer, when its tree was not read into a codebase as `refused` says: the tree's own refusal, or entries that are no tree's, named with the path that shows it as the tree writes a path.
fn not_read(folder: &str, refused: NotRead) -> Unanswered {
    let (path, twice) = match refused {
        NotRead::Tree(refused) => return unanswered(folder, refused),
        NotRead::NotATree(NotATree::Twice(path)) => (path, true),
        NotRead::NotATree(NotATree::Beneath(path)) => (path, false),
    };
    Unanswered::NotATree {
        folder: folder.to_owned(),
        path: path.to_string(),
        twice,
    }
}

/// Returns why the question of the graph under `folder` has no answer, when what was read makes no graph for the reason `why`.
fn unbuilt(folder: &str, why: &impl ToString) -> Unanswered {
    Unanswered::Unbuilt {
        folder: folder.to_owned(),
        why: why.to_string(),
    }
}

/// Returns the graph of the codebase `read` from the files under `folder`, frozen, linked under the roots `given`, or under those that its projects state or that are inferred from them where none is given, with what the codebase says beside its facts and what linking found.
///
/// # Errors
///
/// [`Unanswered::Unbuilt`], when the codebase has no roots for a fault of
/// the engine's own, a root given that holds no file or a project's folder
/// found twice, neither of which a command line gives, or when what it
/// links makes no graph.
fn frozen(
    folder: &str,
    read: &AsRead,
    given: &[String],
) -> Result<(Snapshot, Said, Linked), Unanswered> {
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    let found = build::roots_found(&files, &read.projects, given)
        .map_err(|unfound| unbuilt(folder, &unfound))?;
    let builder = build::linked(read, &found).map_err(|twice| unbuilt(folder, &twice))?;
    let statements = builder.statements();
    let snapshot = opened(builder).map_err(|refused| unbuilt(folder, &refused))?;
    Ok((snapshot, read.said(), Linked { found, statements }))
}

/// Returns the profile of the codebase `read` from the files at `revision` under `folder`, as [`frozen`] links it, with no graph kept or taken: what the tests ask of a codebase that no tree gives.
///
/// # Errors
///
/// Those of [`frozen`].
#[cfg(test)]
pub(super) fn answered(
    folder: &str,
    read: &AsRead,
    given: &[String],
    revision: ports::Revision,
) -> Result<crate::profile::Profile, Unanswered> {
    let (snapshot, said, linked) = frozen(folder, read, given)?;
    Ok(build::profiled(&snapshot, &said, &linked, revision))
}

/// The key under `[tool]` of a `pyproject.toml` that holds import-linter's options.
const TOOL: &str = "importlinter";

/// Returns the file of import-linter's contracts at the top of `tree`, and its options: `named`, where `--config` named one, or else the first of `setup.cfg`, `.importlinter` and `pyproject.toml` that holds them, as import-linter looks (2.1 of `docs/spec/compat.md`).
///
/// # Errors
///
/// [`Unchecked::NoFile`], where none holds them; [`Unchecked::Unread`],
/// where the first that holds them does not read; and the refusal of the
/// folder, where a file cannot be read.
fn contracts(
    tree: &impl Tree,
    projects: &impl Projects,
    folder: &str,
    named: Option<&str>,
) -> Result<(String, Options), Unchecked> {
    let named = named.map(from_top);
    let looked: Vec<&str> = named
        .as_deref()
        .map_or_else(|| FILES.to_vec(), |named| vec![named]);
    for name in &looked {
        let Ok(path) = TreePath::new(name.as_bytes()) else {
            continue;
        };
        let bytes = match tree.bytes(&path) {
            Ok(bytes) => bytes,
            Err(TreeError::NoSuchFile { .. } | TreeError::NotAFile { .. }) => continue,
            Err(refused) => return Err(unanswered(folder, refused).into()),
        };
        let unread = |why: String| Unchecked::Unread {
            file: (*name).to_owned(),
            why,
        };
        let given = if Path::new(name)
            .extension()
            .is_some_and(|extension| extension == "toml")
        {
            Given::Toml(projects.tool(&bytes, TOOL).map_err(unread)?)
        } else {
            let text =
                String::from_utf8(bytes).map_err(|_| unread("the file is not UTF-8".to_owned()))?;
            Given::Ini(text)
        };
        if let Some(options) = compat::options(&given).map_err(unread)? {
            return Ok(((*name).to_owned(), options));
        }
    }
    Err(Unchecked::NoFile {
        folder: folder.to_owned(),
        file: looked.join(" "),
    })
}

/// Returns the path from the top that `named` gives, as a file is opened
/// by it from the top: its parts `.` and its empty parts dropped. A path
/// from the root of the file system is kept as it is, and names no file
/// of the tree.
fn from_top(named: &str) -> String {
    if named.starts_with('/') {
        return named.to_owned();
    }
    named
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// Returns the graph that `builder` holds, frozen and opened to be asked:
/// the one place where a graph is opened, so that a graph kept between
/// questions changes this alone.
///
/// # Errors
///
/// The [`BuildError`] of a content that makes no graph.
fn opened(builder: Builder) -> Result<Snapshot, BuildError> {
    builder.freeze()
}

impl<W, P, J, C> Building<W, P, J, C>
where
    W: WorkingTrees,
    W::Tree: Sync,
    P: Parser + Sync,
    J: Projects,
    C: Caches,
{
    /// Returns the cache of the facts of `tree`, standing at `place`: that of the fixed revisions of its repository, where a history holds its files, else that of its place.
    fn cache_of(&self, tree: &impl Tree, place: &ports::Place) -> Option<C::Cache> {
        let (caches, extractor) = (&self.outside.caches, self.outside.parser.extractor());
        match tree.files_id() {
            Some(_) => caches.of_revisions(&place.repository, extractor),
            None => caches.at(place, extractor),
        }
    }

    /// Returns the entries that `tree` lists, given the memory of its folders that the last run of its place kept, where the tree is no fixed revision's, and keeping the memory of this listing where a folder was read anew: what the write did changes no answer.
    ///
    /// # Errors
    ///
    /// The tree's refusal.
    fn listed_of(&self, tree: &impl Tree) -> Result<Vec<ports::Entry>, TreeError> {
        let (caches, extractor) = (&self.outside.caches, self.outside.parser.extractor());
        let begun = caches.begun();
        let place = tree.place().filter(|_| tree.files_id().is_none());
        if let Some(memory) = place
            .as_ref()
            .and_then(|place| caches.folders(place, extractor))
        {
            tree.recall(&memory, begun);
        }
        let entries = tree.entries()?;
        if let (Some(place), Some(memory)) = (&place, tree.memory(begun)) {
            let _ = caches.keep_folders(place, extractor, &memory);
        }
        Ok(entries)
    }

    /// Returns the graph of the tree `tree`, the working tree at `folder` or a fixed revision of the repository there, listed with the memory of its folders that the last run of its place kept and keeping its own, linked under the roots `given`, or under those that its projects state or that are inferred from them where none is given, with what its codebase says beside its facts and what linking found: the graph that the last run of the tree's place kept, where the key of what linking reads is the one that it was kept under, or that a run kept of a fixed revision that holds the same files under the same context; else the codebase read, each file by the parser or taken from what an earlier run of the place, or of a fixed revision of its repository, kept, which this run keeps in its turn, linked and frozen, and kept with its key for the next run. The one step that a profile and every question share.
    ///
    /// # Errors
    ///
    /// Those of [`not_read`], when the tree is not read into a codebase,
    /// and [`Unanswered::Unbuilt`], when the codebase has no roots for a
    /// fault of the engine's own, a root given that holds no file or a
    /// project's folder found twice, neither of which a command line
    /// gives, or when what it links makes no graph.
    fn built<T: Tree + Sync>(
        &self,
        folder: &str,
        tree: &T,
        given: &[String],
    ) -> Result<(Snapshot, Said, Linked), Unanswered> {
        let outside = &self.outside;
        let refused = |refused: NotRead| not_read(folder, refused);
        let (place, files) = (tree.place(), tree.files_id());
        let entries = self
            .listed_of(tree)
            .map_err(|error| refused(error.into()))?;
        let through = read_through(&entries).map_err(|error| refused(error.into()))?;
        let listed = build::listed(&through);
        let context = build::context(outside.parser.extractor(), outside.projects.reader(), given);
        let here = place.as_ref().map(|place| Here {
            place,
            files: files.as_deref(),
            context: &context,
            tree,
            entries: &entries,
            listed: &listed,
            threads: outside.threads,
        });
        let taken = here
            .as_ref()
            .map(|here| build::taken(&outside.caches, here));
        // A graph not taken leaves what was read for its key, so that no file is read twice.
        let hashed = match taken {
            Some(Err(hashed)) => hashed,
            None => build::Read::new(),
            Some(Ok(taken)) => {
                let said = listed.said(taken.projects, taken.unread);
                let files: Vec<&str> = said
                    .bytes_of
                    .iter()
                    .map(|(path, _)| path.as_str())
                    .collect();
                let found = build::roots_found(&files, &said.projects, given)
                    .map_err(|unfound| unbuilt(folder, &unfound))?;
                let statements = taken.statements;
                return Ok((taken.snapshot, said, Linked { found, statements }));
            }
        };
        let cache = place.as_ref().and_then(|place| self.cache_of(tree, place));
        let (parser, projects) = (&outside.parser, &outside.projects);
        let read = build::read_listed(
            &listed,
            &through,
            tree,
            parser,
            projects,
            outside.threads,
            (cache.as_ref(), hashed),
        )
        .map_err(refused)?;
        // What the write did, written, unchanged or not written and why, is the run's record's, which no command writes yet: the answer is the same whatever it did. It is written before linking, so that the cache's bytes are let go before linking's peak.
        let _ = cache.map(Cache::write);
        let (snapshot, said, linked) = frozen(folder, &read, given)?;
        if let Some(here) = &here {
            // What the write did changes no answer, as for the cache of the facts.
            let built = (&linked.statements, &snapshot);
            let _ = build::keep(&outside.caches, here, (&read, &said), built);
        }
        Ok((snapshot, said, linked))
    }

    /// Returns the graph that `question` asks of, frozen, and the question
    /// read: its point first, then the working tree of the repository that
    /// holds the folder that `asked` names, then its parts read from the
    /// folder's path from that tree's top, then the graph built.
    fn asked_of(&self, asked: &Asked, question: &Question) -> Result<(Snapshot, Read), Unasked> {
        let folder = asked.folder();
        questions::point(question)?;
        let (tree, home) = self
            .outside
            .trees
            .holding(Path::new(folder))
            .map_err(|refused| unanswered(folder, refused))?;
        let empty = opened(Builder::default()).map_err(|refused| unbuilt(folder, &refused))?;
        let words = Read::of(question, &home, &Graph::of(&empty))?;
        let (snapshot, _, _) = self.built(folder, &tree, asked.roots())?;
        Ok((snapshot, words))
    }

    /// Returns what `reach` or `dependents` answers, as `direction` says.
    fn reached(
        &self,
        asked: &Asked,
        question: &Question,
        direction: Direction,
    ) -> Result<Members, Unasked> {
        let (snapshot, words) = self.asked_of(asked, question)?;
        questions::reached(&Graph::of(&snapshot), &words, direction)
    }
}

impl<W, P, J, C> Engine for Building<W, P, J, C>
where
    W: WorkingTrees + Send + Sync,
    W::Tree: Sync,
    <W::History as Revisions>::Tree: Sync,
    P: Parser + Send + Sync,
    J: Projects + Send + Sync,
    C: Caches + Send + Sync,
{
    fn profile(&self, asked: &Asked) -> Result<Profile, Unanswered> {
        let folder = asked.folder();
        let refused = |refused| unanswered(folder, refused);
        let trees = &self.outside.trees;
        if let Some(name) = asked.revision() {
            let history = trees.history(Path::new(folder)).map_err(refused)?;
            let tree = history.tree(name).map_err(refused)?;
            let (snapshot, said, linked) = self.built(folder, &tree, asked.roots())?;
            return Ok(build::profiled(&snapshot, &said, &linked, tree.revision()));
        }
        let tree = trees.working_tree(Path::new(folder)).map_err(refused)?;
        let (snapshot, said, linked) = self.built(folder, &tree, asked.roots())?;
        Ok(build::profiled(&snapshot, &said, &linked, tree.revision()))
    }

    fn why(&self, asked: &Asked, question: &Question) -> Result<Chain, Unasked> {
        let (snapshot, words) = self.asked_of(asked, question)?;
        questions::why(&Graph::of(&snapshot), &words)
    }

    fn reach(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        self.reached(asked, question, Direction::Reach)
    }

    fn dependents(&self, asked: &Asked, question: &Question) -> Result<Members, Unasked> {
        self.reached(asked, question, Direction::Dependents)
    }

    fn check(&self, asked: &Asked, file: Option<&str>) -> Result<Checked, Unchecked> {
        let folder = asked.folder();
        let tree = self
            .outside
            .trees
            .working_tree(Path::new(folder))
            .map_err(|refused| unanswered(folder, refused))?;
        // The file is read before the graph is built, as import-linter reads it, so that a check with no contracts builds nothing.
        let (file, options) = contracts(&tree, &self.outside.projects, folder, file)?;
        let (snapshot, _, linked) = self.built(folder, &tree, asked.roots())?;
        // The roots, in their order, stand for Python's path, on which grimp finds the root packages.
        let folders: Vec<String> = linked
            .found
            .roots()
            .into_iter()
            .map(|root| root.folder)
            .collect();
        let graph = Graph::<Head>::of(&snapshot);
        let report =
            compat::check(&graph, &folders, &options).map_err(|why| Unchecked::Unread {
                file: file.clone(),
                why,
            })?;
        Ok(Checked { file, report })
    }
}
