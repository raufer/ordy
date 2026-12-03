The core context: it answers questions about one graph.
Its layers stand from `application` down to `domain`, and what each may depend on is stated in [`crates/map.toml`](../../map.toml).

## Rules

- **What a build tool's keys and files mean is said in the adapter that reads a project's file, and nowhere else in the context: no trait of `ports`, nothing of `domain` and nothing of `application` names a build tool or a file of one,** so that a tool is read otherwise, or another tool is read, in one crate, and each root that a file states is judged in one place, by the graph. Held by nothing yet.

## Map

<!-- begin generated map -->
- [`application/`](application/AGENTS.md): what applies the domain's decisions, talks to ports and spells the answers.
- [`infrastructure/`](infrastructure/AGENTS.md): the driven side: what implements a trait of ports, one adapter for each supplier's crate or thing outside the process, and its only way in.
- [`ports/`](ports/AGENTS.md): the traits that application calls and infrastructure implements, with an in-memory form of each.
- [`domain/`](domain/AGENTS.md): the pure core: no file, no clock, no thread, no environment.
<!-- end generated map -->

## Language

Owns:

- **tree of files**: the files of a codebase at one revision, each named by its path from the top, `Tree`.
- **revision**: which state of the files a tree of files is: a fixed one, which a history holds under an id, or the working tree, `Revision`.
- **working tree**: the files as they stand in a folder, with work that no history holds.
- **tree entry**: one path of a tree of files and what stands there, a file, a link or a nested tree, `Entry`.
- **link**: a symbolic link, named with its target as the link holds it; no adapter reads one through. The reading of a tree through its links, from which a codebase is read, is `read_through`, from a tree's entries alone: it gives a `ReadThrough`, each file that stands as a `Standing`, with the path of the file whose bytes it holds, and each link that is left out at a path as a `LeftOut`, with why (`NotThrough`), or it refuses entries that are no tree's (`NotATree`).
- **nested tree**: another repository's tree of files at a path, as a submodule is: named, and never entered.
- **token**: what stands for a file's bytes, so that a file whose token is known is not read again, `Token`.
- **changed**: said of a path that two trees of files both hold, where what stands there differs, `Changes`.
- **move**: a file of one tree of files that stands at another path of a later one, with how that is known, `Moved`.
- **in-memory form**: the implementation of a trait of `ports` that holds in memory what a test states, `MemoryTree`, `MemoryParser`, `MemoryProjects` and `MemoryCaches`.
- **tree's place**: where a tree of files stands on the machine, its repository's folder and its own, which names its cache, `Place`.
- **stamp**: what the system says of a file without its bytes: its size, the times of its last change of bytes and of record, its device, record and mode, `Stamp`; trusted only once settled, `SETTLED` before the start of the run that kept it, and not after that of the run that asks.
- **cache**: what earlier runs kept of a tree's facts at its place, read by stamp and by content id, `Cache`, given by `Caches`: it changes a run's cost and never its answer.
- **kept**: said of a file's facts that a run gives its cache for the next run, `Kept`, and of what its write did, `Stored`.
- **pack**: the file that holds what a run kept of one tree, sealed whole, in `cache-disk`.
- **parser**: what the engine asks for a file's facts: it reads one file's bytes into them, under one extractor, `Parser`.
- **reader of projects' files**: what the engine asks for what a project's `pyproject.toml` states of its roots: it reads the file's bytes, with the paths of the tree's files and what stands beside the file, into a reading, `Projects`; `ProjectFiles` of `project-files` implements it.
- **beside**: said of a file or a link that stands in a project's own folder with its `pyproject.toml`, by its name, `Beside`: a link is one that is left out there; one read through is what stands there.
- **reading**: what a project's file states of its roots, as the reader of projects' files gives it, `Reading`: the roots that it states (`Roots`), each with the path judged for it (`StatedRoot`), which the graph judges and the reader never does, nothing that is read (`Nothing`), a form that is not read, with which thing makes it one (`NotRead`), or an invalid file, with why (`Invalid`).

Never says: commit, blob or rename, which are git's and stay inside its adapter.
